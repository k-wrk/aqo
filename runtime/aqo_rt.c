#define _POSIX_C_SOURCE 200809L

#include "aqo_rt.h"

#include <ctype.h>
#include <errno.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/select.h>
#include <sys/stat.h>
#include <sys/time.h>
#include <termios.h>
#include <unistd.h>

static void aqo_panic(const char *msg) {
    fprintf(stderr, "aqo runtime panic: %s\n", msg);
    exit(1);
}

static void *aqo_xmalloc(size_t size) {
    void *p = malloc(size > 0 ? size : 1);
    if (!p) {
        aqo_panic("out of memory");
    }
    return p;
}

/* =========================================================================
 * String (RC + COW)
 * ========================================================================= */

static AqoStrBuf *aqo_strbuf_alloc(size_t cap) {
    AqoStrBuf *b = (AqoStrBuf *)aqo_xmalloc(sizeof(AqoStrBuf) + cap + 1);
    b->rc = 1;
    b->len = 0;
    b->cap = cap;
    b->data[0] = '\0';
    return b;
}

AqoString aqo_str_from_len(const char *s, size_t len) {
    AqoStrBuf *b = aqo_strbuf_alloc(len);
    if (len > 0 && s != NULL) {
        memcpy(b->data, s, len);
    }
    b->len = len;
    b->data[len] = '\0';
    AqoString out = { .buf = b };
    return out;
}


AqoString aqo_str_from_cstr(const char *s) {
    if (!s) {
        return aqo_str_from_len("", 0);
    }
    return aqo_str_from_len(s, strlen(s));
}

AqoString aqo_str_retain(AqoString s) {
    if (s.buf) s.buf->rc++;
    return s;
}

void aqo_str_release(AqoString s) {
    if (s.buf) {
        if (s.buf->rc <= 1) free(s.buf);
        else s.buf->rc--;
    }
}

AqoString aqo_str_concat(AqoString a, AqoString b) {
    size_t la = a.buf ? a.buf->len : 0;
    size_t lb = b.buf ? b.buf->len : 0;
    size_t total = la + lb;
    AqoStrBuf *out = aqo_strbuf_alloc(total);
    if (la > 0) memcpy(out->data, a.buf->data, la);
    if (lb > 0) memcpy(out->data + la, b.buf->data, lb);
    out->len = total;
    out->data[total] = '\0';
    AqoString res = { .buf = out };
    return res;
}

aqo_bool aqo_str_eq(AqoString a, AqoString b) {
    size_t la = a.buf ? a.buf->len : 0;
    size_t lb = b.buf ? b.buf->len : 0;
    if (la != lb) return false;
    if (la == 0) return true;
    return memcmp(a.buf->data, b.buf->data, la) == 0;
}

aqo_int aqo_str_len(AqoString s) {
    return s.buf ? (aqo_int)s.buf->len : 0;
}

const char *aqo_str_cstr(AqoString s) {
    return s.buf ? s.buf->data : "";
}

/* =========================================================================
 * Slice[T] (RC + COW)
 * ========================================================================= */

static AqoSliceBuf *aqo_slicebuf_alloc(size_t elem_size, size_t cap) {
    size_t alloc_cap = cap > 0 ? cap : 4;
    AqoSliceBuf *b = (AqoSliceBuf *)aqo_xmalloc(sizeof(AqoSliceBuf) + elem_size * alloc_cap);
    b->rc = 1;
    b->len = 0;
    b->cap = alloc_cap;
    b->elem_size = elem_size;
    return b;
}

AqoSlice aqo_slice_new(size_t elem_size, size_t initial_cap) {
    AqoSlice s;
    s.elem_size = elem_size;
    s.buf = aqo_slicebuf_alloc(elem_size, initial_cap);
    return s;
}

AqoSlice aqo_slice_retain(AqoSlice s) {
    if (s.buf) s.buf->rc++;
    return s;
}

void aqo_slice_release(AqoSlice s) {
    if (s.buf) {
        if (s.buf->rc <= 1) free(s.buf);
        else s.buf->rc--;
    }
}

aqo_int aqo_slice_len(AqoSlice s) {
    return s.buf ? (aqo_int)s.buf->len : 0;
}

aqo_bool aqo_slice_is_empty(AqoSlice s) {
    return aqo_slice_len(s) == 0;
}

static AqoSliceBuf *aqo_slice_make_unique(AqoSliceBuf *old, size_t elem_size, size_t min_cap) {
    if (!old) return aqo_slicebuf_alloc(elem_size, min_cap);
    if (old->rc == 1 && old->cap >= min_cap) return old;
    size_t new_cap = old->cap > 0 ? old->cap : 4;
    while (new_cap < min_cap) new_cap *= 2;
    AqoSliceBuf *fresh = aqo_slicebuf_alloc(elem_size, new_cap);
    fresh->len = old->len;
    if (old->len > 0) memcpy(fresh->data, old->data, old->len * elem_size);
    if (old->rc <= 1) free(old);
    else old->rc--;
    return fresh;
}

AqoSlice aqo_slice_push(AqoSlice s, const void *elem) {
    size_t cur_len = s.buf ? s.buf->len : 0;
    AqoSliceBuf *b = aqo_slice_make_unique(s.buf, s.elem_size, cur_len + 1);
    memcpy(b->data + b->len * s.elem_size, elem, s.elem_size);
    b->len++;
    AqoSlice out = { .buf = b, .elem_size = s.elem_size };
    return out;
}

AqoSlice aqo_slice_set(AqoSlice s, aqo_int index, const void *elem) {
    if (!s.buf || index < 0 || (size_t)index >= s.buf->len) {
        aqo_panic("slice index out of bounds in set");
    }
    AqoSliceBuf *b = aqo_slice_make_unique(s.buf, s.elem_size, s.buf->len);
    memcpy(b->data + (size_t)index * s.elem_size, elem, s.elem_size);
    AqoSlice out = { .buf = b, .elem_size = s.elem_size };
    return out;
}

const void *aqo_slice_get_ptr(AqoSlice s, aqo_int index) {
    if (!s.buf || index < 0 || (size_t)index >= s.buf->len) {
        aqo_panic("slice index out of bounds in get");
    }
    return (const void *)(s.buf->data + (size_t)index * s.elem_size);
}

AqoSlice aqo_slice_take(AqoSlice s, aqo_int n) {
    if (n <= 0 || !s.buf) return aqo_slice_new(s.elem_size, 0);
    size_t count = (size_t)n < s.buf->len ? (size_t)n : s.buf->len;
    AqoSlice out = aqo_slice_new(s.elem_size, count);
    if (count > 0) {
        memcpy(out.buf->data, s.buf->data, count * s.elem_size);
        out.buf->len = count;
    }
    return out;
}

AqoSlice aqo_slice_skip(AqoSlice s, aqo_int n) {
    if (!s.buf) return aqo_slice_new(s.elem_size, 0);
    size_t skip = n <= 0 ? 0 : ((size_t)n > s.buf->len ? s.buf->len : (size_t)n);
    size_t count = s.buf->len - skip;
    AqoSlice out = aqo_slice_new(s.elem_size, count);
    if (count > 0) {
        memcpy(out.buf->data, s.buf->data + skip * s.elem_size, count * s.elem_size);
        out.buf->len = count;
    }
    return out;
}

AqoSlice aqo_slice_reverse(AqoSlice s) {
    if (!s.buf || s.buf->len == 0) return aqo_slice_new(s.elem_size, 0);
    size_t n = s.buf->len;
    AqoSlice out = aqo_slice_new(s.elem_size, n);
    for (size_t i = 0; i < n; i++) {
        memcpy(out.buf->data + i * s.elem_size, s.buf->data + (n - 1 - i) * s.elem_size, s.elem_size);
    }
    out.buf->len = n;
    return out;
}

AqoSlice aqo_slice_concat(AqoSlice a, AqoSlice b) {
    size_t la = a.buf ? a.buf->len : 0;
    size_t lb = b.buf ? b.buf->len : 0;
    AqoSlice out = aqo_slice_new(a.elem_size, la + lb);
    if (la > 0) memcpy(out.buf->data, a.buf->data, la * a.elem_size);
    if (lb > 0) memcpy(out.buf->data + la * a.elem_size, b.buf->data, lb * a.elem_size);
    out.buf->len = la + lb;
    return out;
}

AqoSlice aqo_slice_chunk(AqoSlice s, aqo_int chunk_size) {
    AqoSlice out = aqo_slice_new(sizeof(AqoSlice), 4);
    if (!s.buf || s.buf->len == 0 || chunk_size <= 0) return out;
    size_t cs = (size_t)chunk_size;
    for (size_t i = 0; i < s.buf->len; i += cs) {
        size_t n = (i + cs <= s.buf->len) ? cs : (s.buf->len - i);
        AqoSlice chunk = aqo_slice_new(s.elem_size, n);
        memcpy(chunk.buf->data, s.buf->data + i * s.elem_size, n * s.elem_size);
        chunk.buf->len = n;
        out = aqo_slice_push(out, &chunk);
    }
    return out;
}

/* =========================================================================
 * Prelude I/O & Conversions
 * ========================================================================= */

void aqo_println(AqoString s) {
    printf("%s\n", aqo_str_cstr(s));
}

void aqo_print(AqoString s) {
    printf("%s", aqo_str_cstr(s));
}

void aqo_eprintln(AqoString s) {
    fprintf(stderr, "%s\n", aqo_str_cstr(s));
}

AqoString aqo_int_to_string(aqo_int v) {
    char buf[32];
    int n = snprintf(buf, sizeof(buf), "%lld", (long long)v);
    if (n < 0) n = 0;
    return aqo_str_from_len(buf, (size_t)n);
}

AqoString aqo_float_to_string(aqo_float v) {
    char buf[64];
    int n = snprintf(buf, sizeof(buf), "%g", v);
    if (n < 0) n = 0;
    return aqo_str_from_len(buf, (size_t)n);
}

AqoString aqo_bool_to_string(aqo_bool v) {
    return aqo_str_from_cstr(v ? "true" : "false");
}

/* =========================================================================
 * std/str
 * ========================================================================= */

AqoString aqo_str_trim(AqoString s) {
    const char *p = aqo_str_cstr(s);
    size_t len = (size_t)aqo_str_len(s);
    size_t start = 0;
    while (start < len && isspace((unsigned char)p[start])) start++;
    size_t end = len;
    while (end > start && isspace((unsigned char)p[end - 1])) end--;
    return aqo_str_from_len(p + start, end - start);
}

AqoSlice aqo_str_split(AqoString s, AqoString sep) {
    AqoSlice out = aqo_slice_new(sizeof(AqoString), 4);
    const char *str = aqo_str_cstr(s);
    size_t slen = (size_t)aqo_str_len(s);
    const char *d = aqo_str_cstr(sep);
    size_t dlen = (size_t)aqo_str_len(sep);

    if (dlen == 0) {
        out = aqo_slice_push(out, &s);
        return out;
    }

    size_t start = 0;
    for (size_t i = 0; i + dlen <= slen; ) {
        if (memcmp(str + i, d, dlen) == 0) {
            AqoString part = aqo_str_from_len(str + start, i - start);
            out = aqo_slice_push(out, &part);
            i += dlen;
            start = i;
        } else {
            i++;
        }
    }
    AqoString tail = aqo_str_from_len(str + start, slen - start);
    out = aqo_slice_push(out, &tail);
    return out;
}

AqoString aqo_str_join(AqoSlice parts, AqoString sep) {
    aqo_int n = aqo_slice_len(parts);
    if (n == 0) return aqo_str_from_cstr("");
    AqoString acc = *(const AqoString *)aqo_slice_get_ptr(parts, 0);
    for (aqo_int i = 1; i < n; i++) {
        AqoString p = *(const AqoString *)aqo_slice_get_ptr(parts, i);
        acc = aqo_str_concat(aqo_str_concat(acc, sep), p);
    }
    return acc;
}

aqo_bool aqo_str_contains(AqoString s, AqoString sub) {
    return strstr(aqo_str_cstr(s), aqo_str_cstr(sub)) != NULL;
}

aqo_bool aqo_str_starts_with(AqoString s, AqoString prefix) {
    size_t sl = (size_t)aqo_str_len(s);
    size_t pl = (size_t)aqo_str_len(prefix);
    if (pl > sl) return false;
    return memcmp(aqo_str_cstr(s), aqo_str_cstr(prefix), pl) == 0;
}

aqo_bool aqo_str_ends_with(AqoString s, AqoString suffix) {
    size_t sl = (size_t)aqo_str_len(s);
    size_t sufl = (size_t)aqo_str_len(suffix);
    if (sufl > sl) return false;
    return memcmp(aqo_str_cstr(s) + (sl - sufl), aqo_str_cstr(suffix), sufl) == 0;
}

AqoString aqo_str_replace(AqoString s, AqoString from, AqoString to) {
    if (aqo_str_len(from) == 0) return s;
    AqoSlice parts = aqo_str_split(s, from);
    return aqo_str_join(parts, to);
}

AqoString aqo_str_to_lower(AqoString s) {
    size_t len = (size_t)aqo_str_len(s);
    const char *p = aqo_str_cstr(s);
    AqoStrBuf *b = aqo_strbuf_alloc(len);
    for (size_t i = 0; i < len; i++) b->data[i] = (char)tolower((unsigned char)p[i]);
    b->len = len;
    b->data[len] = '\0';
    AqoString out = { .buf = b };
    return out;
}


AqoString aqo_str_to_upper(AqoString s) {
    size_t len = (size_t)aqo_str_len(s);
    const char *p = aqo_str_cstr(s);
    AqoStrBuf *b = aqo_strbuf_alloc(len);
    for (size_t i = 0; i < len; i++) b->data[i] = (char)toupper((unsigned char)p[i]);
    b->len = len;
    b->data[len] = '\0';
    AqoString out = { .buf = b };
    return out;
}


AqoString aqo_str_slice(AqoString s, aqo_int start, aqo_int len) {
    aqo_int total = aqo_str_len(s);
    if (start < 0) start = 0;
    if (start >= total || len <= 0) return aqo_str_from_cstr("");
    aqo_int avail = total - start;
    aqo_int take = len < avail ? len : avail;
    return aqo_str_from_len(aqo_str_cstr(s) + start, (size_t)take);
}

AqoString aqo_str_pad_left(AqoString s, aqo_int width, AqoString ch) {
    aqo_int len = aqo_str_len(s);
    if (len >= width) return s;
    char pad_ch = aqo_str_len(ch) > 0 ? aqo_str_cstr(ch)[0] : ' ';
    size_t diff = (size_t)(width - len);
    AqoStrBuf *b = aqo_strbuf_alloc((size_t)width);
    memset(b->data, pad_ch, diff);
    memcpy(b->data + diff, aqo_str_cstr(s), (size_t)len);
    b->len = (size_t)width;
    b->data[width] = '\0';
    AqoString out = { .buf = b };
    return out;
}


AqoString aqo_str_pad_right(AqoString s, aqo_int width, AqoString ch) {
    aqo_int len = aqo_str_len(s);
    if (len >= width) return s;
    char pad_ch = aqo_str_len(ch) > 0 ? aqo_str_cstr(ch)[0] : ' ';
    size_t diff = (size_t)(width - len);
    AqoStrBuf *b = aqo_strbuf_alloc((size_t)width);
    memcpy(b->data, aqo_str_cstr(s), (size_t)len);
    memset(b->data + len, pad_ch, diff);
    b->len = (size_t)width;
    b->data[width] = '\0';
    AqoString out = { .buf = b };
    return out;
}

/* =========================================================================
 * std/tui (Charm/Lipgloss & Bubble Tea inspired)
 * ========================================================================= */

static AqoString aqo_tui_wrap_ansi(const char *open, AqoString s) {
    return aqo_str_concat(
        aqo_str_concat(aqo_str_from_cstr(open), s),
        aqo_str_from_cstr("\x1b[0m")
    );
}

AqoString aqo_tui_bold(AqoString s)      { return aqo_tui_wrap_ansi("\x1b[1m", s); }
AqoString aqo_tui_dim(AqoString s)       { return aqo_tui_wrap_ansi("\x1b[2m", s); }
AqoString aqo_tui_italic(AqoString s)    { return aqo_tui_wrap_ansi("\x1b[3m", s); }
AqoString aqo_tui_underline(AqoString s) { return aqo_tui_wrap_ansi("\x1b[4m", s); }

AqoString aqo_tui_fg(AqoString s, AqoString color) {
    const char *c = aqo_str_cstr(color);
    const char *code = "\x1b[39m";
    if      (strcmp(c, "black") == 0)   code = "\x1b[30m";
    else if (strcmp(c, "red") == 0)     code = "\x1b[31m";
    else if (strcmp(c, "green") == 0)   code = "\x1b[32m";
    else if (strcmp(c, "yellow") == 0)  code = "\x1b[33m";
    else if (strcmp(c, "amber") == 0)   code = "\x1b[38;5;179m";
    else if (strcmp(c, "blue") == 0)    code = "\x1b[34m";
    else if (strcmp(c, "magenta") == 0) code = "\x1b[35m";
    else if (strcmp(c, "cyan") == 0)    code = "\x1b[36m";
    else if (strcmp(c, "white") == 0)   code = "\x1b[37m";
    else if (strcmp(c, "gray") == 0)    code = "\x1b[90m";
    return aqo_tui_wrap_ansi(code, s);
}

AqoString aqo_tui_bg(AqoString s, AqoString color) {
    const char *c = aqo_str_cstr(color);
    const char *code = "\x1b[49m";
    if      (strcmp(c, "black") == 0)   code = "\x1b[40m";
    else if (strcmp(c, "red") == 0)     code = "\x1b[41m";
    else if (strcmp(c, "green") == 0)   code = "\x1b[42m";
    else if (strcmp(c, "yellow") == 0)  code = "\x1b[43m";
    else if (strcmp(c, "amber") == 0)   code = "\x1b[48;5;179m";
    else if (strcmp(c, "blue") == 0)    code = "\x1b[44m";
    else if (strcmp(c, "magenta") == 0) code = "\x1b[45m";
    else if (strcmp(c, "cyan") == 0)    code = "\x1b[46m";
    else if (strcmp(c, "white") == 0)   code = "\x1b[47m";
    else if (strcmp(c, "gray") == 0)    code = "\x1b[100m";
    return aqo_tui_wrap_ansi(code, s);
}

/* Visible display width ignoring ANSI escape sequences and UTF-8 continuation bytes */
static size_t aqo_tui_visible_width(AqoString s) {
    const unsigned char *p = (const unsigned char *)aqo_str_cstr(s);
    size_t w = 0;
    while (*p) {
        if (*p == 0x1b && *(p + 1) == '[') {
            p += 2;
            while (*p && *p != 'm') p++;
            if (*p == 'm') p++;
        } else {
            if ((*p & 0xC0) != 0x80) w++;
            p++;
        }
    }
    return w;
}

static AqoString aqo_tui_repeat(const char *unit, size_t count) {
    size_t ulen = strlen(unit);
    AqoStrBuf *b = aqo_strbuf_alloc(ulen * count);
    for (size_t i = 0; i < count; i++) {
        memcpy(b->data + i * ulen, unit, ulen);
    }
    b->len = ulen * count;
    b->data[b->len] = '\0';
    AqoString out = { .buf = b };
    return out;
}

AqoString aqo_tui_box_rounded(AqoString s) {
    AqoSlice lines = aqo_str_split(s, aqo_str_from_cstr("\n"));
    aqo_int n = aqo_slice_len(lines);
    size_t max_w = 0;
    for (aqo_int i = 0; i < n; i++) {
        AqoString l = *(const AqoString *)aqo_slice_get_ptr(lines, i);
        size_t w = aqo_tui_visible_width(l);
        if (w > max_w) max_w = w;
    }
    AqoString horiz = aqo_tui_repeat("─", max_w + 2);
    AqoString out = aqo_str_concat(aqo_str_concat(aqo_str_from_cstr("╭"), horiz), aqo_str_from_cstr("╮\n"));
    for (aqo_int i = 0; i < n; i++) {
        AqoString l = *(const AqoString *)aqo_slice_get_ptr(lines, i);
        size_t w = aqo_tui_visible_width(l);
        AqoString pad = aqo_tui_repeat(" ", max_w - w);
        out = aqo_str_concat(out, aqo_str_from_cstr("│ "));
        out = aqo_str_concat(out, l);
        out = aqo_str_concat(out, pad);
        out = aqo_str_concat(out, aqo_str_from_cstr(" │\n"));
    }
    out = aqo_str_concat(out, aqo_str_concat(aqo_str_concat(aqo_str_from_cstr("╰"), horiz), aqo_str_from_cstr("╯")));
    return out;
}

AqoString aqo_tui_progress_bar(aqo_int current, aqo_int total, aqo_int width) {
    if (width <= 0) width = 20;
    if (total <= 0) total = 1;
    if (current < 0) current = 0;
    if (current > total) current = total;
    size_t filled = (size_t)((current * width) / total);
    size_t empty = (size_t)width - filled;
    aqo_int pct = (current * 100) / total;
    AqoString bar = aqo_str_concat(
        aqo_str_from_cstr("["),
        aqo_str_concat(
            aqo_tui_fg(aqo_tui_repeat("█", filled), aqo_str_from_cstr("amber")),
            aqo_str_concat(
                aqo_tui_dim(aqo_tui_repeat("░", empty)),
                aqo_str_from_cstr("] ")
            )
        )
    );
    AqoString info = aqo_str_concat(
        aqo_int_to_string(pct),
        aqo_str_concat(
            aqo_str_from_cstr("% ("),
            aqo_str_concat(
                aqo_int_to_string(current),
                aqo_str_concat(
                    aqo_str_from_cstr("/"),
                    aqo_str_concat(aqo_int_to_string(total), aqo_str_from_cstr(")"))
                )
            )
        )
    );
    return aqo_str_concat(bar, info);
}

AqoString aqo_tui_table(AqoSlice headers, AqoSlice rows) {
    aqo_int ncols = aqo_slice_len(headers);
    if (ncols == 0) return aqo_str_from_cstr("");
    size_t *widths = (size_t *)aqo_xmalloc(sizeof(size_t) * (size_t)ncols);
    for (aqo_int c = 0; c < ncols; c++) {
        AqoString h = *(const AqoString *)aqo_slice_get_ptr(headers, c);
        widths[c] = aqo_tui_visible_width(h);
    }
    aqo_int nrows = aqo_slice_len(rows);
    for (aqo_int r = 0; r < nrows; r++) {
        AqoSlice row = *(const AqoSlice *)aqo_slice_get_ptr(rows, r);
        aqo_int rc = aqo_slice_len(row);
        for (aqo_int c = 0; c < ncols && c < rc; c++) {
            AqoString cell = *(const AqoString *)aqo_slice_get_ptr(row, c);
            size_t w = aqo_tui_visible_width(cell);
            if (w > widths[c]) widths[c] = w;
        }
    }

    AqoString top = aqo_str_from_cstr("╭");
    AqoString mid = aqo_str_from_cstr("├");
    AqoString bot = aqo_str_from_cstr("╰");
    for (aqo_int c = 0; c < ncols; c++) {
        AqoString seg = aqo_tui_repeat("─", widths[c] + 2);
        top = aqo_str_concat(top, seg);
        mid = aqo_str_concat(mid, seg);
        bot = aqo_str_concat(bot, seg);
        top = aqo_str_concat(top, aqo_str_from_cstr(c + 1 < ncols ? "┬" : "╮\n"));
        mid = aqo_str_concat(mid, aqo_str_from_cstr(c + 1 < ncols ? "┼" : "┤\n"));
        bot = aqo_str_concat(bot, aqo_str_from_cstr(c + 1 < ncols ? "┴" : "╯"));
    }

    AqoString out = top;
    out = aqo_str_concat(out, aqo_str_from_cstr("│"));
    for (aqo_int c = 0; c < ncols; c++) {
        AqoString h = *(const AqoString *)aqo_slice_get_ptr(headers, c);
        size_t w = aqo_tui_visible_width(h);
        out = aqo_str_concat(out, aqo_str_from_cstr(" "));
        out = aqo_str_concat(out, aqo_tui_bold(h));
        out = aqo_str_concat(out, aqo_tui_repeat(" ", widths[c] - w + 1));
        out = aqo_str_concat(out, aqo_str_from_cstr("│"));
    }
    out = aqo_str_concat(out, aqo_str_from_cstr("\n"));
    out = aqo_str_concat(out, mid);

    for (aqo_int r = 0; r < nrows; r++) {
        AqoSlice row = *(const AqoSlice *)aqo_slice_get_ptr(rows, r);
        aqo_int rc = aqo_slice_len(row);
        out = aqo_str_concat(out, aqo_str_from_cstr("│"));
        for (aqo_int c = 0; c < ncols; c++) {
            AqoString cell = c < rc ? *(const AqoString *)aqo_slice_get_ptr(row, c) : aqo_str_from_cstr("");
            size_t w = aqo_tui_visible_width(cell);
            out = aqo_str_concat(out, aqo_str_from_cstr(" "));
            out = aqo_str_concat(out, cell);
            out = aqo_str_concat(out, aqo_tui_repeat(" ", widths[c] - w + 1));
            out = aqo_str_concat(out, aqo_str_from_cstr("│"));
        }
        out = aqo_str_concat(out, aqo_str_from_cstr("\n"));
    }
    out = aqo_str_concat(out, bot);
    free(widths);
    return out;
}

void aqo_tui_enter_alt_screen(void) { printf("\x1b[?1049h\x1b[2J\x1b[H"); fflush(stdout); }
void aqo_tui_leave_alt_screen(void) { printf("\x1b[?1049l"); fflush(stdout); }
void aqo_tui_clear(void)            { printf("\x1b[2J\x1b[H"); fflush(stdout); }
void aqo_tui_hide_cursor(void)      { printf("\x1b[?25l"); fflush(stdout); }
void aqo_tui_show_cursor(void)      { printf("\x1b[?25h"); fflush(stdout); }

AqoString aqo_tui_read_key(void) {
    struct termios oldt, raw;
    if (tcgetattr(STDIN_FILENO, &oldt) != 0) {
        return aqo_str_from_cstr("");
    }
    raw = oldt;
    raw.c_lflag &= (tcflag_t)~(ECHO | ICANON);
    raw.c_cc[VMIN] = 1;
    raw.c_cc[VTIME] = 0;
    tcsetattr(STDIN_FILENO, TCSANOW, &raw);

    char ch = 0;
    ssize_t n = read(STDIN_FILENO, &ch, 1);
    AqoString res = aqo_str_from_cstr("");
    if (n == 1) {
        if (ch == 27) {
            char seq[2] = {0, 0};
            if (read(STDIN_FILENO, &seq[0], 1) == 1 && seq[0] == '[' && read(STDIN_FILENO, &seq[1], 1) == 1) {
                if      (seq[1] == 'A') res = aqo_str_from_cstr("up");
                else if (seq[1] == 'B') res = aqo_str_from_cstr("down");
                else if (seq[1] == 'C') res = aqo_str_from_cstr("right");
                else if (seq[1] == 'D') res = aqo_str_from_cstr("left");
                else                    res = aqo_str_from_cstr("esc");
            } else {
                res = aqo_str_from_cstr("esc");
            }
        } else if (ch == '\r' || ch == '\n') {
            res = aqo_str_from_cstr("enter");
        } else if (ch == 127 || ch == 8) {
            res = aqo_str_from_cstr("backspace");
        } else {
            res = aqo_str_from_len(&ch, 1);
        }
    }
    tcsetattr(STDIN_FILENO, TCSANOW, &oldt);
    return res;
}

AqoString aqo_tui_read_key_timeout(aqo_int timeout_ms) {
    struct termios oldt, raw;
    if (tcgetattr(STDIN_FILENO, &oldt) != 0) {
        return aqo_str_from_cstr("tick");
    }
    raw = oldt;
    raw.c_lflag &= (tcflag_t)~(ECHO | ICANON);
    raw.c_cc[VMIN] = 0;
    raw.c_cc[VTIME] = 0;
    tcsetattr(STDIN_FILENO, TCSANOW, &raw);

    fd_set rfds;
    FD_ZERO(&rfds);
    FD_SET(STDIN_FILENO, &rfds);
    struct timeval tv;
    tv.tv_sec = timeout_ms / 1000;
    tv.tv_usec = (int)((timeout_ms % 1000) * 1000);

    AqoString res = aqo_str_from_cstr("tick");
    if (select(STDIN_FILENO + 1, &rfds, NULL, NULL, &tv) > 0) {
        char ch = 0;
        if (read(STDIN_FILENO, &ch, 1) == 1) {
            if (ch == 27) {
                char seq[2] = {0, 0};
                if (read(STDIN_FILENO, &seq[0], 1) == 1 && seq[0] == '[' && read(STDIN_FILENO, &seq[1], 1) == 1) {
                    if      (seq[1] == 'A') res = aqo_str_from_cstr("up");
                    else if (seq[1] == 'B') res = aqo_str_from_cstr("down");
                    else if (seq[1] == 'C') res = aqo_str_from_cstr("right");
                    else if (seq[1] == 'D') res = aqo_str_from_cstr("left");
                    else                    res = aqo_str_from_cstr("esc");
                } else {
                    res = aqo_str_from_cstr("esc");
                }
            } else if (ch == '\r' || ch == '\n') {
                res = aqo_str_from_cstr("enter");
            } else if (ch == 127 || ch == 8) {
                res = aqo_str_from_cstr("backspace");
            } else {
                res = aqo_str_from_len(&ch, 1);
            }
        }
    }
    tcsetattr(STDIN_FILENO, TCSANOW, &oldt);
    return res;
}

void aqo_tui_render(AqoString frame) {
    printf("\x1b[H%s\x1b[J", aqo_str_cstr(frame));
    fflush(stdout);
}

aqo_int aqo_tui_term_width(void) {
    struct winsize ws;
    if (ioctl(STDOUT_FILENO, TIOCGWINSZ, &ws) == 0 && ws.ws_col > 0) {
        return (aqo_int)ws.ws_col;
    }
    return 80;
}

aqo_int aqo_tui_term_height(void) {
    struct winsize ws;
    if (ioctl(STDOUT_FILENO, TIOCGWINSZ, &ws) == 0 && ws.ws_row > 0) {
        return (aqo_int)ws.ws_row;
    }
    return 24;
}

static bool aqo_parse_hex_rgb(const char *hex, int *r, int *g, int *b) {
    if (!hex) return false;
    if (*hex == '#') hex++;
    if (strlen(hex) != 6) return false;
    unsigned int rv = 0, gv = 0, bv = 0;
    if (sscanf(hex, "%02x%02x%02x", &rv, &gv, &bv) != 3) return false;
    *r = (int)rv; *g = (int)gv; *b = (int)bv;
    return true;
}

AqoString aqo_tui_fg_hex(AqoString s, AqoString hex) {
    int r = 255, g = 255, b = 255;
    if (!aqo_parse_hex_rgb(aqo_str_cstr(hex), &r, &g, &b)) return s;
    char open[32];
    snprintf(open, sizeof(open), "\x1b[38;2;%d;%d;%dm", r, g, b);
    return aqo_tui_wrap_ansi(open, s);
}

AqoString aqo_tui_bg_hex(AqoString s, AqoString hex) {
    int r = 0, g = 0, b = 0;
    if (!aqo_parse_hex_rgb(aqo_str_cstr(hex), &r, &g, &b)) return s;
    char open[32];
    snprintf(open, sizeof(open), "\x1b[48;2;%d;%d;%dm", r, g, b);
    return aqo_tui_wrap_ansi(open, s);
}

AqoString aqo_tui_panel(AqoString title, AqoString body, aqo_int width) {
    AqoSlice lines = aqo_str_split(body, aqo_str_from_cstr("\n"));
    aqo_int n = aqo_slice_len(lines);
    size_t inner_w = width > 4 ? (size_t)(width - 4) : 16;
    size_t title_w = aqo_tui_visible_width(title);
    if (title_w + 2 > inner_w) inner_w = title_w + 2;
    for (aqo_int i = 0; i < n; i++) {
        AqoString l = *(const AqoString *)aqo_slice_get_ptr(lines, i);
        size_t w = aqo_tui_visible_width(l);
        if (w > inner_w) inner_w = w;
    }

    size_t right_dashes = (inner_w + 2 > title_w + 3) ? (inner_w + 2 - title_w - 3) : 1;
    AqoString top = aqo_str_concat(
        aqo_str_from_cstr("╭─ "),
        aqo_str_concat(
            aqo_tui_bold(aqo_tui_fg(title, aqo_str_from_cstr("amber"))),
            aqo_str_concat(
                aqo_str_from_cstr(" "),
                aqo_str_concat(aqo_tui_repeat("─", right_dashes), aqo_str_from_cstr("╮\n"))
            )
        )
    );
    AqoString out = top;
    for (aqo_int i = 0; i < n; i++) {
        AqoString l = *(const AqoString *)aqo_slice_get_ptr(lines, i);
        size_t w = aqo_tui_visible_width(l);
        size_t pad_n = inner_w > w ? (inner_w - w) : 0;
        out = aqo_str_concat(out, aqo_str_from_cstr("│ "));
        out = aqo_str_concat(out, l);
        out = aqo_str_concat(out, aqo_tui_repeat(" ", pad_n));
        out = aqo_str_concat(out, aqo_str_from_cstr(" │\n"));
    }
    out = aqo_str_concat(
        out,
        aqo_str_concat(
            aqo_str_from_cstr("╰"),
            aqo_str_concat(aqo_tui_repeat("─", inner_w + 2), aqo_str_from_cstr("╯"))
        )
    );
    return out;
}

AqoString aqo_tui_hstack(AqoString left, AqoString right, aqo_int gap) {
    AqoSlice llines = aqo_str_split(left, aqo_str_from_cstr("\n"));
    AqoSlice rlines = aqo_str_split(right, aqo_str_from_cstr("\n"));
    aqo_int ln = aqo_slice_len(llines);
    aqo_int rn = aqo_slice_len(rlines);
    aqo_int max_n = ln > rn ? ln : rn;

    size_t max_lw = 0;
    for (aqo_int i = 0; i < ln; i++) {
        AqoString l = *(const AqoString *)aqo_slice_get_ptr(llines, i);
        size_t w = aqo_tui_visible_width(l);
        if (w > max_lw) max_lw = w;
    }

    AqoString gap_str = aqo_tui_repeat(" ", gap > 0 ? (size_t)gap : 0);
    AqoString out = aqo_str_from_cstr("");
    for (aqo_int i = 0; i < max_n; i++) {
        if (i > 0) out = aqo_str_concat(out, aqo_str_from_cstr("\n"));
        AqoString l = i < ln ? *(const AqoString *)aqo_slice_get_ptr(llines, i) : aqo_str_from_cstr("");
        AqoString r = i < rn ? *(const AqoString *)aqo_slice_get_ptr(rlines, i) : aqo_str_from_cstr("");
        size_t lw = aqo_tui_visible_width(l);
        out = aqo_str_concat(out, l);
        out = aqo_str_concat(out, aqo_tui_repeat(" ", max_lw > lw ? (max_lw - lw) : 0));
        out = aqo_str_concat(out, gap_str);
        out = aqo_str_concat(out, r);
    }
    return out;
}

AqoString aqo_tui_vstack(AqoString top, AqoString bottom, aqo_int gap) {
    AqoString sep = aqo_tui_repeat("\n", gap >= 0 ? (size_t)(gap + 1) : 1);
    return aqo_str_concat(aqo_str_concat(top, sep), bottom);
}

AqoString aqo_tui_spinner(aqo_int tick) {
    static const char *frames[10] = { "⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏" };
    aqo_int idx = tick >= 0 ? (tick % 10) : 0;
    return aqo_tui_fg(aqo_str_from_cstr(frames[idx]), aqo_str_from_cstr("amber"));
}

AqoString aqo_tui_badge(AqoString text, AqoString color) {
    AqoString padded = aqo_str_concat(aqo_str_from_cstr(" "), aqo_str_concat(text, aqo_str_from_cstr(" ")));
    return aqo_tui_bold(aqo_tui_fg(aqo_tui_bg(padded, color), aqo_str_from_cstr("black")));
}

AqoString aqo_tui_list(AqoSlice items, aqo_int selected) {
    aqo_int n = aqo_slice_len(items);
    AqoString out = aqo_str_from_cstr("");
    for (aqo_int i = 0; i < n; i++) {
        if (i > 0) out = aqo_str_concat(out, aqo_str_from_cstr("\n"));
        AqoString item = *(const AqoString *)aqo_slice_get_ptr(items, i);
        if (i == selected) {
            AqoString line = aqo_str_concat(aqo_str_from_cstr("▸ "), item);
            out = aqo_str_concat(out, aqo_tui_bold(aqo_tui_fg(line, aqo_str_from_cstr("amber"))));
        } else {
            out = aqo_str_concat(out, aqo_str_concat(aqo_str_from_cstr("  "), item));
        }
    }
    return out;
}

/* Glamour-inspired Markdown renderer for terminal */
AqoString aqo_tui_markdown(AqoString md) {
    AqoSlice lines = aqo_str_split(md, aqo_str_from_cstr("\n"));
    aqo_int n = aqo_slice_len(lines);
    AqoString out = aqo_str_from_cstr("");
    bool in_code = false;
    for (aqo_int i = 0; i < n; i++) {
        if (i > 0) out = aqo_str_concat(out, aqo_str_from_cstr("\n"));
        AqoString line = *(const AqoString *)aqo_slice_get_ptr(lines, i);
        if (aqo_str_starts_with(line, aqo_str_from_cstr("```"))) {
            in_code = !in_code;
            out = aqo_str_concat(out, aqo_tui_dim(aqo_str_from_cstr("────────────────────────────────")));
        } else if (in_code) {
            out = aqo_str_concat(out, aqo_tui_fg(aqo_str_concat(aqo_str_from_cstr("  "), line), aqo_str_from_cstr("cyan")));
        } else if (aqo_str_starts_with(line, aqo_str_from_cstr("# "))) {
            AqoString h = aqo_str_slice(line, 2, aqo_str_len(line));
            out = aqo_str_concat(out, aqo_tui_bold(aqo_tui_underline(aqo_tui_fg(h, aqo_str_from_cstr("amber")))));
        } else if (aqo_str_starts_with(line, aqo_str_from_cstr("## "))) {
            AqoString h = aqo_str_slice(line, 3, aqo_str_len(line));
            out = aqo_str_concat(out, aqo_tui_bold(aqo_tui_fg(h, aqo_str_from_cstr("yellow"))));
        } else if (aqo_str_starts_with(line, aqo_str_from_cstr("> "))) {
            AqoString q = aqo_str_slice(line, 2, aqo_str_len(line));
            out = aqo_str_concat(out, aqo_str_concat(aqo_tui_fg(aqo_str_from_cstr("▎ "), aqo_str_from_cstr("amber")), aqo_tui_italic(q)));
        } else if (aqo_str_starts_with(line, aqo_str_from_cstr("- "))) {
            AqoString b = aqo_str_slice(line, 2, aqo_str_len(line));
            out = aqo_str_concat(out, aqo_str_concat(aqo_tui_fg(aqo_str_from_cstr("• "), aqo_str_from_cstr("amber")), b));
        } else {
            out = aqo_str_concat(out, line);
        }
    }
    return out;
}

/* Huh-inspired interactive CLI prompts */
aqo_bool aqo_tui_confirm(AqoString prompt) {
    printf("%s %s ", aqo_str_cstr(aqo_tui_bold(prompt)), aqo_str_cstr(aqo_tui_dim(aqo_str_from_cstr("[y/N]"))));
    fflush(stdout);
    AqoString ans = aqo_str_from_cstr("");
    if (!aqo_io_read_line(&ans)) return false;
    AqoString low = aqo_str_to_lower(aqo_str_trim(ans));
    return aqo_str_eq(low, aqo_str_from_cstr("y")) || aqo_str_eq(low, aqo_str_from_cstr("yes")) || aqo_str_eq(low, aqo_str_from_cstr("s"));
}

AqoString aqo_tui_input(AqoString prompt, AqoString placeholder) {
    printf("%s %s ", aqo_str_cstr(aqo_tui_bold(prompt)), aqo_str_cstr(aqo_tui_dim(placeholder)));
    fflush(stdout);
    AqoString ans = aqo_str_from_cstr("");
    if (!aqo_io_read_line(&ans)) return placeholder;
    AqoString trimmed = aqo_str_trim(ans);
    return aqo_str_len(trimmed) > 0 ? trimmed : placeholder;
}

aqo_int aqo_tui_select(AqoString prompt, AqoSlice options) {
    aqo_int n = aqo_slice_len(options);
    if (n == 0) return 0;
    aqo_int sel = 0;
    aqo_tui_hide_cursor();
    while (1) {
        AqoString view = aqo_tui_vstack(aqo_tui_bold(prompt), aqo_tui_list(options, sel), 0);
        aqo_tui_render(view);
        AqoString k = aqo_tui_read_key();
        if (aqo_str_eq(k, aqo_str_from_cstr("up")) && sel > 0) sel--;
        else if (aqo_str_eq(k, aqo_str_from_cstr("down")) && sel + 1 < n) sel++;
        else if (aqo_str_eq(k, aqo_str_from_cstr("enter"))) break;
        else if (aqo_str_eq(k, aqo_str_from_cstr("q")) || aqo_str_eq(k, aqo_str_from_cstr("esc"))) break;
    }
    aqo_tui_show_cursor();
    return sel;
}

aqo_bool aqo_str_parse_int(AqoString s, aqo_int *out, AqoString *err_out) {
    AqoString trimmed = aqo_str_trim(s);
    const char *p = aqo_str_cstr(trimmed);
    if (*p == '\0') {
        *err_out = aqo_str_from_cstr("empty integer string");
        return false;
    }
    char *end = NULL;
    errno = 0;
    long long v = strtoll(p, &end, 10);
    if (errno != 0 || end == p || *end != '\0') {
        *err_out = aqo_str_concat(aqo_str_from_cstr("invalid int: "), trimmed);
        return false;
    }
    *out = (aqo_int)v;
    return true;
}

aqo_bool aqo_str_parse_float(AqoString s, aqo_float *out, AqoString *err_out) {
    AqoString trimmed = aqo_str_trim(s);
    const char *p = aqo_str_cstr(trimmed);
    if (*p == '\0') {
        *err_out = aqo_str_from_cstr("empty float string");
        return false;
    }
    char *end = NULL;
    errno = 0;
    double v = strtod(p, &end);
    if (errno != 0 || end == p || *end != '\0') {
        *err_out = aqo_str_concat(aqo_str_from_cstr("invalid float: "), trimmed);
        return false;
    }
    *out = (aqo_float)v;
    return true;
}

/* =========================================================================
 * std/fs
 * ========================================================================= */

aqo_bool aqo_fs_read_to_string(AqoString path, AqoString *out, AqoString *err_out) {
    FILE *f = fopen(aqo_str_cstr(path), "rb");
    if (!f) {
        *err_out = aqo_str_from_cstr(strerror(errno));
        return false;
    }
    if (fseek(f, 0, SEEK_END) != 0) {
        fclose(f);
        *err_out = aqo_str_from_cstr("fseek failed");
        return false;
    }
    long sz = ftell(f);
    if (sz < 0) sz = 0;
    rewind(f);
    AqoStrBuf *b = aqo_strbuf_alloc((size_t)sz);
    size_t n = fread(b->data, 1, (size_t)sz, f);
    fclose(f);
    b->len = n;
    b->data[n] = '\0';
    out->buf = b;
    return true;
}

aqo_bool aqo_fs_write_string(AqoString path, AqoString content, AqoString *err_out) {
    FILE *f = fopen(aqo_str_cstr(path), "wb");
    if (!f) {
        *err_out = aqo_str_from_cstr(strerror(errno));
        return false;
    }
    size_t len = (size_t)aqo_str_len(content);
    if (len > 0 && fwrite(aqo_str_cstr(content), 1, len, f) != len) {
        fclose(f);
        *err_out = aqo_str_from_cstr("write failed");
        return false;
    }
    fclose(f);
    return true;
}

aqo_bool aqo_fs_append_string(AqoString path, AqoString content, AqoString *err_out) {
    FILE *f = fopen(aqo_str_cstr(path), "ab");
    if (!f) {
        *err_out = aqo_str_from_cstr(strerror(errno));
        return false;
    }
    size_t len = (size_t)aqo_str_len(content);
    if (len > 0 && fwrite(aqo_str_cstr(content), 1, len, f) != len) {
        fclose(f);
        *err_out = aqo_str_from_cstr("append failed");
        return false;
    }
    fclose(f);
    return true;
}

aqo_bool aqo_fs_exists(AqoString path) {
    struct stat st;
    return stat(aqo_str_cstr(path), &st) == 0;
}

aqo_bool aqo_fs_remove(AqoString path, AqoString *err_out) {
    if (remove(aqo_str_cstr(path)) != 0) {
        *err_out = aqo_str_from_cstr(strerror(errno));
        return false;
    }
    return true;
}

aqo_bool aqo_fs_read_lines(AqoString path, AqoSlice *out, AqoString *err_out) {
    FILE *f = fopen(aqo_str_cstr(path), "rb");
    if (!f) {
        *err_out = aqo_str_from_cstr(strerror(errno));
        return false;
    }
    AqoSlice lines = aqo_slice_new(sizeof(AqoString), 16);
    char buf[4096];
    while (fgets(buf, sizeof(buf), f)) {
        size_t len = strlen(buf);
        while (len > 0 && (buf[len - 1] == '\n' || buf[len - 1] == '\r')) len--;
        AqoString line = aqo_str_from_len(buf, len);
        lines = aqo_slice_push(lines, &line);
    }
    fclose(f);
    *out = lines;
    return true;
}

aqo_bool aqo_fs_write_lines(AqoString path, AqoSlice lines, AqoString *err_out) {
    FILE *f = fopen(aqo_str_cstr(path), "wb");
    if (!f) {
        *err_out = aqo_str_from_cstr(strerror(errno));
        return false;
    }
    aqo_int n = aqo_slice_len(lines);
    for (aqo_int i = 0; i < n; i++) {
        AqoString line = *(const AqoString *)aqo_slice_get_ptr(lines, i);
        size_t len = (size_t)aqo_str_len(line);
        if (len > 0 && fwrite(aqo_str_cstr(line), 1, len, f) != len) {
            fclose(f);
            *err_out = aqo_str_from_cstr("write failed");
            return false;
        }
        fputc('\n', f);
    }
    fclose(f);
    return true;
}

/* =========================================================================
 * std/io
 * ========================================================================= */

aqo_bool aqo_io_read_line(AqoString *out) {
    char buf[4096];
    if (!fgets(buf, sizeof(buf), stdin)) return false;
    size_t len = strlen(buf);
    while (len > 0 && (buf[len - 1] == '\n' || buf[len - 1] == '\r')) len--;
    *out = aqo_str_from_len(buf, len);
    return true;
}

aqo_bool aqo_io_read_stdin(AqoString *out, AqoString *err_out) {
    size_t cap = 4096, len = 0;
    char *buf = (char *)aqo_xmalloc(cap);
    size_t n;
    while ((n = fread(buf + len, 1, cap - len, stdin)) > 0) {
        len += n;
        if (len == cap) {
            cap *= 2;
            buf = (char *)realloc(buf, cap);
            if (!buf) {
                *err_out = aqo_str_from_cstr("out of memory");
                return false;
            }
        }
    }
    *out = aqo_str_from_len(buf, len);
    free(buf);
    return true;
}

/* =========================================================================
 * std/env
 * ========================================================================= */

static int aqo_g_argc = 0;
static char **aqo_g_argv = NULL;

void aqo_env_init(int argc, char **argv) {
    aqo_g_argc = argc;
    aqo_g_argv = argv;
}

AqoSlice aqo_env_args(void) {
    AqoSlice s = aqo_slice_new(sizeof(AqoString), (size_t)(aqo_g_argc > 0 ? aqo_g_argc : 1));
    for (int i = 0; i < aqo_g_argc; i++) {
        AqoString arg = aqo_str_from_cstr(aqo_g_argv[i]);
        s = aqo_slice_push(s, &arg);
    }
    return s;
}

aqo_bool aqo_env_var(AqoString name, AqoString *out) {
    const char *v = getenv(aqo_str_cstr(name));
    if (!v) return false;
    *out = aqo_str_from_cstr(v);
    return true;
}

aqo_bool aqo_env_cwd(AqoString *out, AqoString *err_out) {
    char buf[4096];
    if (!getcwd(buf, sizeof(buf))) {
        *err_out = aqo_str_from_cstr(strerror(errno));
        return false;
    }
    *out = aqo_str_from_cstr(buf);
    return true;
}

void aqo_env_exit(aqo_int code) {
    exit((int)code);
}

/* =========================================================================
 * std/path
 * ========================================================================= */

AqoString aqo_path_join(AqoString a, AqoString b) {
    if (aqo_str_len(a) == 0) return b;
    if (aqo_str_len(b) == 0) return a;
    if (aqo_str_ends_with(a, aqo_str_from_cstr("/"))) {
        return aqo_str_concat(a, b);
    }
    return aqo_str_concat(aqo_str_concat(a, aqo_str_from_cstr("/")), b);
}

AqoString aqo_path_basename(AqoString p) {
    const char *s = aqo_str_cstr(p);
    const char *slash = strrchr(s, '/');
    return slash ? aqo_str_from_cstr(slash + 1) : p;
}

AqoString aqo_path_dirname(AqoString p) {
    const char *s = aqo_str_cstr(p);
    const char *slash = strrchr(s, '/');
    if (!slash) return aqo_str_from_cstr(".");
    if (slash == s) return aqo_str_from_cstr("/");
    return aqo_str_from_len(s, (size_t)(slash - s));
}

AqoString aqo_path_extension(AqoString p) {
    AqoString base = aqo_path_basename(p);
    const char *s = aqo_str_cstr(base);
    const char *dot = strrchr(s, '.');
    if (!dot || dot == s) return aqo_str_from_cstr("");
    return aqo_str_from_cstr(dot + 1);
}

/* =========================================================================
 * std/csv
 * ========================================================================= */

AqoSlice aqo_csv_parse_line(AqoString line, AqoString sep) {
    AqoSlice out = aqo_slice_new(sizeof(AqoString), 4);
    const char *s = aqo_str_cstr(line);
    size_t len = (size_t)aqo_str_len(line);
    char delim = aqo_str_len(sep) > 0 ? aqo_str_cstr(sep)[0] : ',';

    char *buf = (char *)aqo_xmalloc(len + 1);
    size_t bi = 0;
    bool in_quotes = false;

    for (size_t i = 0; i < len; i++) {
        char c = s[i];
        if (in_quotes) {
            if (c == '"') {
                if (i + 1 < len && s[i + 1] == '"') {
                    buf[bi++] = '"';
                    i++;
                } else {
                    in_quotes = false;
                }
            } else {
                buf[bi++] = c;
            }
        } else {
            if (c == '"') {
                in_quotes = true;
            } else if (c == delim) {
                AqoString field = aqo_str_from_len(buf, bi);
                out = aqo_slice_push(out, &field);
                bi = 0;
            } else if (c != '\r') {
                buf[bi++] = c;
            }
        }
    }
    AqoString last = aqo_str_from_len(buf, bi);
    out = aqo_slice_push(out, &last);
    free(buf);
    return out;
}

AqoString aqo_csv_format_row(AqoSlice cols, AqoString sep) {
    aqo_int n = aqo_slice_len(cols);
    if (n == 0) return aqo_str_from_cstr("");
    AqoString acc = aqo_str_from_cstr("");
    for (aqo_int i = 0; i < n; i++) {
        if (i > 0) acc = aqo_str_concat(acc, sep);
        AqoString col = *(const AqoString *)aqo_slice_get_ptr(cols, i);
        if (aqo_str_contains(col, sep) || aqo_str_contains(col, aqo_str_from_cstr("\""))) {
            AqoString esc = aqo_str_replace(col, aqo_str_from_cstr("\""), aqo_str_from_cstr("\"\""));
            acc = aqo_str_concat(acc, aqo_str_concat(aqo_str_from_cstr("\""), aqo_str_concat(esc, aqo_str_from_cstr("\""))));
        } else {
            acc = aqo_str_concat(acc, col);
        }
    }
    return acc;
}

/* =========================================================================
 * std/time
 * ========================================================================= */

aqo_int aqo_time_now_unix_ms(void) {
    struct timeval tv;
    gettimeofday(&tv, NULL);
    return (aqo_int)tv.tv_sec * 1000LL + (aqo_int)(tv.tv_usec / 1000);
}

aqo_int aqo_time_elapsed_ms(aqo_int start_ms) {
    return aqo_time_now_unix_ms() - start_ms;
}

/* =========================================================================
 * std/math
 * ========================================================================= */

aqo_int aqo_math_abs(aqo_int x) { return x < 0 ? -x : x; }
aqo_float aqo_math_abs_f(aqo_float x) { return fabs(x); }
aqo_int aqo_math_min(aqo_int a, aqo_int b) { return a < b ? a : b; }
aqo_int aqo_math_max(aqo_int a, aqo_int b) { return a > b ? a : b; }
aqo_int aqo_math_clamp(aqo_int x, aqo_int lo, aqo_int hi) {
    if (x < lo) return lo;
    if (x > hi) return hi;
    return x;
}
aqo_float aqo_math_floor(aqo_float x) { return floor(x); }
aqo_float aqo_math_ceil(aqo_float x) { return ceil(x); }
aqo_float aqo_math_round(aqo_float x) { return round(x); }

/* =========================================================================
 * std/process
 * ========================================================================= */

aqo_bool aqo_process_run(AqoString cmd, AqoString *out, AqoString *err_out) {
    FILE *fp = popen(aqo_str_cstr(cmd), "r");
    if (!fp) {
        *err_out = aqo_str_from_cstr(strerror(errno));
        return false;
    }
    size_t cap = 4096, len = 0;
    char *buf = (char *)aqo_xmalloc(cap);
    size_t n;
    while ((n = fread(buf + len, 1, cap - len, fp)) > 0) {
        len += n;
        if (len == cap) {
            cap *= 2;
            buf = (char *)realloc(buf, cap);
            if (!buf) {
                pclose(fp);
                *err_out = aqo_str_from_cstr("out of memory");
                return false;
            }
        }
    }
    int status = pclose(fp);
    if (status != 0) {
        free(buf);
        *err_out = aqo_str_from_cstr("command exited with non-zero status");
        return false;
    }
    *out = aqo_str_from_len(buf, len);
    free(buf);
    return true;
}

/* =========================================================================
 * Map[string, V] (RC + COW)
 * ========================================================================= */

static AqoMapBuf *aqo_mapbuf_alloc(size_t val_size, size_t cap) {
    size_t c = cap > 0 ? cap : 8;
    AqoMapBuf *b = (AqoMapBuf *)aqo_xmalloc(sizeof(AqoMapBuf));
    b->rc = 1;
    b->len = 0;
    b->cap = c;
    b->val_size = val_size;
    b->keys = (AqoString *)aqo_xmalloc(sizeof(AqoString) * c);
    b->vals = (unsigned char *)aqo_xmalloc(val_size * c);
    return b;
}

static AqoMapBuf *aqo_map_make_unique(AqoMapBuf *old, size_t val_size, size_t min_cap) {
    if (!old) return aqo_mapbuf_alloc(val_size, min_cap);
    if (old->rc == 1 && old->cap >= min_cap) return old;
    size_t new_cap = old->cap > 0 ? old->cap : 8;
    while (new_cap < min_cap) new_cap *= 2;
    AqoMapBuf *fresh = aqo_mapbuf_alloc(val_size, new_cap);
    fresh->len = old->len;
    if (old->len > 0) {
        memcpy(fresh->keys, old->keys, sizeof(AqoString) * old->len);
        memcpy(fresh->vals, old->vals, val_size * old->len);
    }
    if (old->rc <= 1) {
        free(old->keys);
        free(old->vals);
        free(old);
    } else {
        old->rc--;
    }
    return fresh;
}

AqoMap aqo_map_new(size_t val_size) {
    AqoMap m;
    m.val_size = val_size;
    m.buf = aqo_mapbuf_alloc(val_size, 8);
    return m;
}

aqo_int aqo_map_len(AqoMap m) {
    return m.buf ? (aqo_int)m.buf->len : 0;
}

const void *aqo_map_get_ptr(AqoMap m, AqoString key) {
    if (!m.buf) return NULL;
    for (size_t i = 0; i < m.buf->len; i++) {
        if (aqo_str_eq(m.buf->keys[i], key)) {
            return (const void *)(m.buf->vals + i * m.val_size);
        }
    }
    return NULL;
}

aqo_bool aqo_map_has(AqoMap m, AqoString key) {
    return aqo_map_get_ptr(m, key) != NULL;
}

AqoMap aqo_map_set(AqoMap m, AqoString key, const void *val) {
    size_t cur_len = m.buf ? m.buf->len : 0;
    AqoMapBuf *b = aqo_map_make_unique(m.buf, m.val_size, cur_len + 1);
    for (size_t i = 0; i < b->len; i++) {
        if (aqo_str_eq(b->keys[i], key)) {
            memcpy(b->vals + i * m.val_size, val, m.val_size);
            AqoMap out = { .buf = b, .val_size = m.val_size };
            return out;
        }
    }
    b->keys[b->len] = key;
    memcpy(b->vals + b->len * m.val_size, val, m.val_size);
    b->len++;
    AqoMap out = { .buf = b, .val_size = m.val_size };
    return out;
}

AqoMap aqo_map_remove(AqoMap m, AqoString key) {
    if (!m.buf || m.buf->len == 0) return m;
    AqoMapBuf *b = aqo_map_make_unique(m.buf, m.val_size, m.buf->len);
    for (size_t i = 0; i < b->len; i++) {
        if (aqo_str_eq(b->keys[i], key)) {
            if (i + 1 < b->len) {
                b->keys[i] = b->keys[b->len - 1];
                memcpy(b->vals + i * m.val_size, b->vals + (b->len - 1) * m.val_size, m.val_size);
            }
            b->len--;
            break;
        }
    }
    AqoMap out = { .buf = b, .val_size = m.val_size };
    return out;
}

AqoSlice aqo_map_keys(AqoMap m) {
    size_t n = m.buf ? m.buf->len : 0;
    AqoSlice s = aqo_slice_new(sizeof(AqoString), n > 0 ? n : 1);
    for (size_t i = 0; i < n; i++) {
        s = aqo_slice_push(s, &m.buf->keys[i]);
    }
    return s;
}

AqoSlice aqo_map_values(AqoMap m) {
    size_t n = m.buf ? m.buf->len : 0;
    AqoSlice s = aqo_slice_new(m.val_size, n > 0 ? n : 1);
    for (size_t i = 0; i < n; i++) {
        s = aqo_slice_push(s, m.buf->vals + i * m.val_size);
    }
    return s;
}

AqoMap aqo_map_merge(AqoMap a, AqoMap b) {
    AqoMap out = aqo_map_new(a.val_size);
    size_t na = a.buf ? a.buf->len : 0;
    for (size_t i = 0; i < na; i++) {
        out = aqo_map_set(out, a.buf->keys[i], a.buf->vals + i * a.val_size);
    }
    size_t nb = b.buf ? b.buf->len : 0;
    for (size_t i = 0; i < nb; i++) {
        out = aqo_map_set(out, b.buf->keys[i], b.buf->vals + i * b.val_size);
    }
    return out;
}

/* =========================================================================
 * Assertions (aqo test)
 * ========================================================================= */

void aqo_assert(aqo_bool cond, const char *msg) {
    if (!cond) {
        fprintf(stderr, "assertion failed: %s\n", msg ? msg : "condition was false");
        exit(1);
    }
}

/* =========================================================================
 * std/json (Lightweight JSON object extractor & escaper)
 * ========================================================================= */

static const char *aqo_json_find_value(const char *json, const char *key) {
    size_t klen = strlen(key);
    const char *p = json;
    while (*p) {
        if (*p == '"') {
            p++;
            const char *kstart = p;
            while (*p && *p != '"') {
                if (*p == '\\' && *(p + 1)) p += 2;
                else p++;
            }
            size_t len = (size_t)(p - kstart);
            if (*p == '"') p++;
            while (*p && isspace((unsigned char)*p)) p++;
            if (*p == ':') {
                p++;
                while (*p && isspace((unsigned char)*p)) p++;
                if (len == klen && memcmp(kstart, key, klen) == 0) {
                    return p;
                }
            }
        } else {
            p++;
        }
    }
    return NULL;
}

aqo_bool aqo_json_is_valid(AqoString s) {
    AqoString t = aqo_str_trim(s);
    const char *p = aqo_str_cstr(t);
    size_t len = (size_t)aqo_str_len(t);
    if (len == 0) return false;
    return (p[0] == '{' && p[len - 1] == '}')
        || (p[0] == '[' && p[len - 1] == ']')
        || (p[0] == '"' && p[len - 1] == '"');
}

aqo_bool aqo_json_get_string(AqoString json, AqoString key, AqoString *out) {
    const char *v = aqo_json_find_value(aqo_str_cstr(json), aqo_str_cstr(key));
    if (!v || *v != '"') return false;
    v++;
    char *buf = (char *)aqo_xmalloc(strlen(v) + 1);
    size_t bi = 0;
    while (*v && *v != '"') {
        if (*v == '\\' && *(v + 1)) {
            v++;
            switch (*v) {
                case 'n': buf[bi++] = '\n'; break;
                case 'r': buf[bi++] = '\r'; break;
                case 't': buf[bi++] = '\t'; break;
                case '"': buf[bi++] = '"'; break;
                case '\\': buf[bi++] = '\\'; break;
                default: buf[bi++] = *v; break;
            }
            v++;
        } else {
            buf[bi++] = *v++;
        }
    }
    *out = aqo_str_from_len(buf, bi);
    free(buf);
    return *v == '"';
}

aqo_bool aqo_json_get_int(AqoString json, AqoString key, aqo_int *out) {
    const char *v = aqo_json_find_value(aqo_str_cstr(json), aqo_str_cstr(key));
    if (!v) return false;
    char *end = NULL;
    errno = 0;
    long long n = strtoll(v, &end, 10);
    if (errno != 0 || end == v) return false;
    *out = (aqo_int)n;
    return true;
}

aqo_bool aqo_json_get_float(AqoString json, AqoString key, aqo_float *out) {
    const char *v = aqo_json_find_value(aqo_str_cstr(json), aqo_str_cstr(key));
    if (!v) return false;
    char *end = NULL;
    errno = 0;
    double n = strtod(v, &end);
    if (errno != 0 || end == v) return false;
    *out = (aqo_float)n;
    return true;
}

aqo_bool aqo_json_get_bool(AqoString json, AqoString key, aqo_bool *out) {
    const char *v = aqo_json_find_value(aqo_str_cstr(json), aqo_str_cstr(key));
    if (!v) return false;
    if (strncmp(v, "true", 4) == 0) { *out = true; return true; }
    if (strncmp(v, "false", 5) == 0) { *out = false; return true; }
    return false;
}

AqoString aqo_json_stringify_string(AqoString s) {
    const char *p = aqo_str_cstr(s);
    size_t len = (size_t)aqo_str_len(s);
    char *buf = (char *)aqo_xmalloc(len * 2 + 3);
    size_t bi = 0;
    buf[bi++] = '"';
    for (size_t i = 0; i < len; i++) {
        switch (p[i]) {
            case '"':  buf[bi++] = '\\'; buf[bi++] = '"'; break;
            case '\\': buf[bi++] = '\\'; buf[bi++] = '\\'; break;
            case '\n': buf[bi++] = '\\'; buf[bi++] = 'n'; break;
            case '\r': buf[bi++] = '\\'; buf[bi++] = 'r'; break;
            case '\t': buf[bi++] = '\\'; buf[bi++] = 't'; break;
            default:   buf[bi++] = p[i]; break;
        }
    }
    buf[bi++] = '"';
    AqoString out = aqo_str_from_len(buf, bi);
    free(buf);
    return out;
}
