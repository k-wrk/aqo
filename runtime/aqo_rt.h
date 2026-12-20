#ifndef AQO_RT_H
#define AQO_RT_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

/* =========================================================================
 * Aqo Minimal C99 Runtime & Standard Library Primitives
 * ========================================================================= */

typedef int64_t  aqo_int;
typedef double   aqo_float;
typedef bool     aqo_bool;

/* --- String (RC + COW) --- */

typedef struct {
    size_t rc;
    size_t len;
    size_t cap;
    char   data[];
} AqoStrBuf;

typedef struct {
    AqoStrBuf *buf;
} AqoString;

AqoString   aqo_str_from_cstr(const char *s);
AqoString   aqo_str_from_len(const char *s, size_t len);
AqoString   aqo_str_retain(AqoString s);
void        aqo_str_release(AqoString s);
AqoString   aqo_str_concat(AqoString a, AqoString b);
aqo_bool    aqo_str_eq(AqoString a, AqoString b);
aqo_int     aqo_str_len(AqoString s);
const char *aqo_str_cstr(AqoString s);

/* --- Slice[T] (RC + COW) --- */

typedef struct {
    size_t rc;
    size_t len;
    size_t cap;
    size_t elem_size;
    unsigned char data[];
} AqoSliceBuf;

typedef struct {
    AqoSliceBuf *buf;
    size_t       elem_size;
} AqoSlice;

AqoSlice    aqo_slice_new(size_t elem_size, size_t initial_cap);
AqoSlice    aqo_slice_retain(AqoSlice s);
void        aqo_slice_release(AqoSlice s);
aqo_int     aqo_slice_len(AqoSlice s);
aqo_bool    aqo_slice_is_empty(AqoSlice s);
AqoSlice    aqo_slice_push(AqoSlice s, const void *elem);
AqoSlice    aqo_slice_set(AqoSlice s, aqo_int index, const void *elem);
const void *aqo_slice_get_ptr(AqoSlice s, aqo_int index);
AqoSlice    aqo_slice_take(AqoSlice s, aqo_int n);
AqoSlice    aqo_slice_skip(AqoSlice s, aqo_int n);
AqoSlice    aqo_slice_reverse(AqoSlice s);
AqoSlice    aqo_slice_concat(AqoSlice a, AqoSlice b);
AqoSlice    aqo_slice_chunk(AqoSlice s, aqo_int chunk_size);

/* --- Prelude I/O & Conversions --- */

void      aqo_println(AqoString s);
void      aqo_print(AqoString s);
void      aqo_eprintln(AqoString s);
AqoString aqo_int_to_string(aqo_int v);
AqoString aqo_float_to_string(aqo_float v);
AqoString aqo_bool_to_string(aqo_bool v);

/* --- std/str --- */

AqoString aqo_str_trim(AqoString s);
AqoSlice  aqo_str_split(AqoString s, AqoString sep);
AqoString aqo_str_join(AqoSlice parts, AqoString sep);
aqo_bool  aqo_str_contains(AqoString s, AqoString sub);
aqo_bool  aqo_str_starts_with(AqoString s, AqoString prefix);
aqo_bool  aqo_str_ends_with(AqoString s, AqoString suffix);
AqoString aqo_str_replace(AqoString s, AqoString from, AqoString to);
AqoString aqo_str_to_lower(AqoString s);
AqoString aqo_str_to_upper(AqoString s);
AqoString aqo_str_slice(AqoString s, aqo_int start, aqo_int len);
AqoString aqo_str_pad_left(AqoString s, aqo_int width, AqoString ch);
AqoString aqo_str_pad_right(AqoString s, aqo_int width, AqoString ch);
aqo_bool  aqo_str_parse_int(AqoString s, aqo_int *out, AqoString *err_out);
aqo_bool  aqo_str_parse_float(AqoString s, aqo_float *out, AqoString *err_out);

/* --- std/fs --- */

aqo_bool aqo_fs_read_to_string(AqoString path, AqoString *out, AqoString *err_out);
aqo_bool aqo_fs_write_string(AqoString path, AqoString content, AqoString *err_out);
aqo_bool aqo_fs_append_string(AqoString path, AqoString content, AqoString *err_out);
aqo_bool aqo_fs_exists(AqoString path);
aqo_bool aqo_fs_remove(AqoString path, AqoString *err_out);
aqo_bool aqo_fs_read_lines(AqoString path, AqoSlice *out, AqoString *err_out);
aqo_bool aqo_fs_write_lines(AqoString path, AqoSlice lines, AqoString *err_out);

/* --- std/io --- */

aqo_bool aqo_io_read_line(AqoString *out);
aqo_bool aqo_io_read_stdin(AqoString *out, AqoString *err_out);

/* --- std/env --- */

void     aqo_env_init(int argc, char **argv);
AqoSlice aqo_env_args(void);
aqo_bool aqo_env_var(AqoString name, AqoString *out);
aqo_bool aqo_env_cwd(AqoString *out, AqoString *err_out);
void     aqo_env_exit(aqo_int code);

/* --- std/path --- */

AqoString aqo_path_join(AqoString a, AqoString b);
AqoString aqo_path_basename(AqoString p);
AqoString aqo_path_dirname(AqoString p);
AqoString aqo_path_extension(AqoString p);

/* --- std/csv --- */

AqoSlice  aqo_csv_parse_line(AqoString line, AqoString sep);
AqoString aqo_csv_format_row(AqoSlice cols, AqoString sep);

/* --- std/time --- */

aqo_int aqo_time_now_unix_ms(void);
aqo_int aqo_time_elapsed_ms(aqo_int start_ms);

/* --- std/math --- */

aqo_int   aqo_math_abs(aqo_int x);
aqo_float aqo_math_abs_f(aqo_float x);
aqo_int   aqo_math_min(aqo_int a, aqo_int b);
aqo_int   aqo_math_max(aqo_int a, aqo_int b);
aqo_int   aqo_math_clamp(aqo_int x, aqo_int lo, aqo_int hi);
aqo_float aqo_math_floor(aqo_float x);
aqo_float aqo_math_ceil(aqo_float x);
aqo_float aqo_math_round(aqo_float x);

/* --- std/process --- */

aqo_bool aqo_process_run(AqoString cmd, AqoString *out, AqoString *err_out);

/* --- Map[string, V] (RC + COW) --- */

typedef struct {
    size_t rc;
    size_t len;
    size_t cap;
    size_t val_size;
    AqoString *keys;
    unsigned char *vals;
} AqoMapBuf;

typedef struct {
    AqoMapBuf *buf;
    size_t     val_size;
} AqoMap;

AqoMap      aqo_map_new(size_t val_size);
aqo_int     aqo_map_len(AqoMap m);
aqo_bool    aqo_map_has(AqoMap m, AqoString key);
const void *aqo_map_get_ptr(AqoMap m, AqoString key);
AqoMap      aqo_map_set(AqoMap m, AqoString key, const void *val);
AqoMap      aqo_map_remove(AqoMap m, AqoString key);
AqoSlice    aqo_map_keys(AqoMap m);
AqoSlice    aqo_map_values(AqoMap m);
AqoMap      aqo_map_merge(AqoMap a, AqoMap b);

/* --- Assertions (aqo test) --- */

void aqo_assert(aqo_bool cond, const char *msg);

/* --- std/json --- */

aqo_bool  aqo_json_is_valid(AqoString s);
aqo_bool  aqo_json_get_string(AqoString json, AqoString key, AqoString *out);
aqo_bool  aqo_json_get_int(AqoString json, AqoString key, aqo_int *out);
aqo_bool  aqo_json_get_float(AqoString json, AqoString key, aqo_float *out);
aqo_bool  aqo_json_get_bool(AqoString json, AqoString key, aqo_bool *out);
AqoString aqo_json_stringify_string(AqoString s);

/* --- std/tui (Charm/Lipgloss & Bubble Tea inspired) --- */

AqoString aqo_tui_bold(AqoString s);
AqoString aqo_tui_dim(AqoString s);
AqoString aqo_tui_italic(AqoString s);
AqoString aqo_tui_underline(AqoString s);
AqoString aqo_tui_fg(AqoString s, AqoString color);
AqoString aqo_tui_bg(AqoString s, AqoString color);
AqoString aqo_tui_box_rounded(AqoString s);
AqoString aqo_tui_progress_bar(aqo_int current, aqo_int total, aqo_int width);
AqoString aqo_tui_table(AqoSlice headers, AqoSlice rows);
void      aqo_tui_enter_alt_screen(void);
void      aqo_tui_leave_alt_screen(void);
void      aqo_tui_clear(void);
void      aqo_tui_hide_cursor(void);
void      aqo_tui_show_cursor(void);
AqoString aqo_tui_read_key(void);
AqoString aqo_tui_read_key_timeout(aqo_int timeout_ms);
void      aqo_tui_render(AqoString frame);
aqo_int   aqo_tui_term_width(void);
aqo_int   aqo_tui_term_height(void);
AqoString aqo_tui_fg_hex(AqoString s, AqoString hex);
AqoString aqo_tui_bg_hex(AqoString s, AqoString hex);
AqoString aqo_tui_panel(AqoString title, AqoString body, aqo_int width);
AqoString aqo_tui_hstack(AqoString left, AqoString right, aqo_int gap);
AqoString aqo_tui_vstack(AqoString top, AqoString bottom, aqo_int gap);
AqoString aqo_tui_spinner(aqo_int tick);
AqoString aqo_tui_badge(AqoString text, AqoString color);
AqoString aqo_tui_list(AqoSlice items, aqo_int selected);
AqoString aqo_tui_markdown(AqoString md);
aqo_bool  aqo_tui_confirm(AqoString prompt);
AqoString aqo_tui_input(AqoString prompt, AqoString placeholder);
aqo_int   aqo_tui_select(AqoString prompt, AqoSlice options);

#endif /* AQO_RT_H */
