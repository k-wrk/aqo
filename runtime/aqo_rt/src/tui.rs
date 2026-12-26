use std::io::{self, Write};

fn wrap_ansi(open: &str, s: &str) -> String {
    format!("{open}{s}\x1b[0m")
}

pub fn bold(s: String) -> String {
    wrap_ansi("\x1b[1m", &s)
}

pub fn dim(s: String) -> String {
    wrap_ansi("\x1b[2m", &s)
}

pub fn italic(s: String) -> String {
    wrap_ansi("\x1b[3m", &s)
}

pub fn underline(s: String) -> String {
    wrap_ansi("\x1b[4m", &s)
}

pub fn fg(s: String, color: String) -> String {
    let code = match color.as_str() {
        "black" => "\x1b[30m",
        "red" => "\x1b[31m",
        "green" => "\x1b[32m",
        "yellow" => "\x1b[33m",
        "amber" => "\x1b[38;5;179m",
        "blue" => "\x1b[34m",
        "magenta" => "\x1b[35m",
        "cyan" => "\x1b[36m",
        "white" => "\x1b[37m",
        "gray" => "\x1b[90m",
        _ => "\x1b[39m",
    };
    wrap_ansi(code, &s)
}

pub fn bg(s: String, color: String) -> String {
    let code = match color.as_str() {
        "black" => "\x1b[40m",
        "red" => "\x1b[41m",
        "green" => "\x1b[42m",
        "yellow" => "\x1b[43m",
        "amber" => "\x1b[48;5;179m",
        "blue" => "\x1b[44m",
        "magenta" => "\x1b[45m",
        "cyan" => "\x1b[46m",
        "white" => "\x1b[47m",
        "gray" => "\x1b[100m",
        _ => "\x1b[49m",
    };
    wrap_ansi(code, &s)
}

/// Visible display width ignoring ANSI escape sequences and UTF-8 continuation bytes
fn visible_width(s: &str) -> usize {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut w = 0;
    while i < bytes.len() {
        if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            i += 2;
            while i < bytes.len() && bytes[i] != b'm' {
                i += 1;
            }
            if i < bytes.len() && bytes[i] == b'm' {
                i += 1;
            }
        } else {
            if (bytes[i] & 0xC0) != 0x80 {
                w += 1;
            }
            i += 1;
        }
    }
    w
}

pub fn box_rounded(s: String) -> String {
    let lines: Vec<&str> = s.split('\n').collect();
    let max_w = lines.iter().map(|l| visible_width(l)).max().unwrap_or(0);
    let horiz = "─".repeat(max_w + 2);
    let mut out = format!("╭{horiz}╮\n");
    for l in lines {
        let w = visible_width(l);
        let pad = " ".repeat(max_w - w);
        out.push_str(&format!("│ {l}{pad} │\n"));
    }
    out.push_str(&format!("╰{horiz}╯"));
    out
}

pub fn progress_bar(current: i64, total: i64, width: i64) -> String {
    let width = if width <= 0 { 20 } else { width };
    let total = if total <= 0 { 1 } else { total };
    let current = current.clamp(0, total);
    let filled = ((current * width) / total) as usize;
    let empty = (width as usize).saturating_sub(filled);
    let pct = (current * 100) / total;
    let bar = format!(
        "[{}{}] ",
        fg("█".repeat(filled), "amber".to_string()),
        dim("░".repeat(empty))
    );
    format!("{bar}{pct}% ({current}/{total})")
}

pub fn table(headers: Vec<String>, rows: Vec<Vec<String>>) -> String {
    let ncols = headers.len();
    if ncols == 0 {
        return String::new();
    }
    let mut widths: Vec<usize> = headers.iter().map(|h| visible_width(h)).collect();
    for row in &rows {
        for (c, cell) in row.iter().enumerate().take(ncols) {
            let w = visible_width(cell);
            if w > widths[c] {
                widths[c] = w;
            }
        }
    }

    let mut top = String::from("╭");
    let mut mid = String::from("├");
    let mut bot = String::from("╰");
    for (c, &w) in widths.iter().enumerate() {
        let seg = "─".repeat(w + 2);
        top.push_str(&seg);
        mid.push_str(&seg);
        bot.push_str(&seg);
        top.push_str(if c + 1 < ncols { "┬" } else { "╮\n" });
        mid.push_str(if c + 1 < ncols { "┼" } else { "┤\n" });
        bot.push_str(if c + 1 < ncols { "┴" } else { "╯" });
    }

    let mut out = top;
    out.push('│');
    for (c, h) in headers.iter().enumerate() {
        let w = visible_width(h);
        out.push(' ');
        out.push_str(&bold(h.clone()));
        out.push_str(&" ".repeat(widths[c] - w + 1));
        out.push('│');
    }
    out.push('\n');
    out.push_str(&mid);

    for row in &rows {
        out.push('│');
        for c in 0..ncols {
            let cell = row.get(c).map(|s| s.as_str()).unwrap_or("");
            let w = visible_width(cell);
            out.push(' ');
            out.push_str(cell);
            out.push_str(&" ".repeat(widths[c] - w + 1));
            out.push('│');
        }
        out.push('\n');
    }
    out.push_str(&bot);
    out
}

pub fn enter_alt_screen() {
    print!("\x1b[?1049h\x1b[2J\x1b[H");
    let _ = io::stdout().flush();
}

pub fn leave_alt_screen() {
    print!("\x1b[?1049l");
    let _ = io::stdout().flush();
}

pub fn clear() {
    print!("\x1b[2J\x1b[H");
    let _ = io::stdout().flush();
}

pub fn hide_cursor() {
    print!("\x1b[?25l");
    let _ = io::stdout().flush();
}

pub fn show_cursor() {
    print!("\x1b[?25h");
    let _ = io::stdout().flush();
}

#[cfg(unix)]
fn decode_key_byte(ch: u8) -> String {
    if ch == 27 {
        let mut seq = [0u8; 2];
        unsafe {
            if libc::read(libc::STDIN_FILENO, seq.as_mut_ptr() as *mut libc::c_void, 1) == 1
                && seq[0] == b'['
                && libc::read(
                    libc::STDIN_FILENO,
                    seq.as_mut_ptr().add(1) as *mut libc::c_void,
                    1,
                ) == 1
            {
                return match seq[1] {
                    b'A' => "up".to_string(),
                    b'B' => "down".to_string(),
                    b'C' => "right".to_string(),
                    b'D' => "left".to_string(),
                    _ => "esc".to_string(),
                };
            }
        }
        "esc".to_string()
    } else if ch == b'\r' || ch == b'\n' {
        "enter".to_string()
    } else if ch == 127 || ch == 8 {
        "backspace".to_string()
    } else {
        (ch as char).to_string()
    }
}

#[cfg(unix)]
pub fn read_key() -> String {
    unsafe {
        let mut oldt: libc::termios = std::mem::zeroed();
        if libc::tcgetattr(libc::STDIN_FILENO, &mut oldt) != 0 {
            return String::new();
        }
        let mut raw = oldt;
        raw.c_lflag &= !(libc::ECHO | libc::ICANON);
        raw.c_cc[libc::VMIN] = 1;
        raw.c_cc[libc::VTIME] = 0;
        libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &raw);

        let mut ch: u8 = 0;
        let n = libc::read(libc::STDIN_FILENO, &mut ch as *mut u8 as *mut libc::c_void, 1);
        let res = if n == 1 {
            decode_key_byte(ch)
        } else {
            String::new()
        };
        libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &oldt);
        res
    }
}

#[cfg(not(unix))]
pub fn read_key() -> String {
    String::new()
}

#[cfg(unix)]
pub fn read_key_timeout(timeout_ms: i64) -> String {
    unsafe {
        let mut oldt: libc::termios = std::mem::zeroed();
        if libc::tcgetattr(libc::STDIN_FILENO, &mut oldt) != 0 {
            return "tick".to_string();
        }
        let mut raw = oldt;
        raw.c_lflag &= !(libc::ECHO | libc::ICANON);
        raw.c_cc[libc::VMIN] = 0;
        raw.c_cc[libc::VTIME] = 0;
        libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &raw);

        let mut rfds: libc::fd_set = std::mem::zeroed();
        libc::FD_ZERO(&mut rfds);
        libc::FD_SET(libc::STDIN_FILENO, &mut rfds);

        let ms = timeout_ms.max(0);
        let mut tv = libc::timeval {
            tv_sec: (ms / 1000) as libc::time_t,
            tv_usec: ((ms % 1000) * 1000) as libc::suseconds_t,
        };

        let mut res = "tick".to_string();
        if libc::select(
            libc::STDIN_FILENO + 1,
            &mut rfds,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut tv,
        ) > 0
        {
            let mut ch: u8 = 0;
            if libc::read(libc::STDIN_FILENO, &mut ch as *mut u8 as *mut libc::c_void, 1) == 1 {
                res = decode_key_byte(ch);
            }
        }
        libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &oldt);
        res
    }
}

#[cfg(not(unix))]
pub fn read_key_timeout(_timeout_ms: i64) -> String {
    "tick".to_string()
}

pub fn render(frame: String) {
    print!("\x1b[H{frame}\x1b[J");
    let _ = io::stdout().flush();
}

#[cfg(unix)]
pub fn term_width() -> i64 {
    unsafe {
        let mut ws: libc::winsize = std::mem::zeroed();
        if libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut ws) == 0 && ws.ws_col > 0 {
            return ws.ws_col as i64;
        }
    }
    80
}

#[cfg(not(unix))]
pub fn term_width() -> i64 {
    80
}

#[cfg(unix)]
pub fn term_height() -> i64 {
    unsafe {
        let mut ws: libc::winsize = std::mem::zeroed();
        if libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut ws) == 0 && ws.ws_row > 0 {
            return ws.ws_row as i64;
        }
    }
    24
}

#[cfg(not(unix))]
pub fn term_height() -> i64 {
    24
}

fn parse_hex_rgb(hex: &str) -> Option<(u8, u8, u8)> {
    let h = hex.strip_prefix('#').unwrap_or(hex);
    if h.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    Some((r, g, b))
}

pub fn fg_hex(s: String, hex: String) -> String {
    if let Some((r, g, b)) = parse_hex_rgb(&hex) {
        wrap_ansi(&format!("\x1b[38;2;{r};{g};{b}m"), &s)
    } else {
        s
    }
}

pub fn bg_hex(s: String, hex: String) -> String {
    if let Some((r, g, b)) = parse_hex_rgb(&hex) {
        wrap_ansi(&format!("\x1b[48;2;{r};{g};{b}m"), &s)
    } else {
        s
    }
}

pub fn panel(title: String, body: String, width: i64) -> String {
    let lines: Vec<&str> = body.split('\n').collect();
    let mut inner_w: usize = if width > 4 { (width - 4) as usize } else { 16 };
    let title_w = visible_width(&title);
    if title_w + 2 > inner_w {
        inner_w = title_w + 2;
    }
    for l in &lines {
        let w = visible_width(l);
        if w > inner_w {
            inner_w = w;
        }
    }

    let right_dashes = if inner_w + 2 > title_w + 3 {
        inner_w + 2 - title_w - 3
    } else {
        1
    };

    let mut out = format!(
        "╭─ {} {}╮\n",
        bold(fg(title, "amber".to_string())),
        "─".repeat(right_dashes)
    );
    for l in lines {
        let w = visible_width(l);
        let pad_n = inner_w.saturating_sub(w);
        out.push_str(&format!("│ {l}{} │\n", " ".repeat(pad_n)));
    }
    out.push_str(&format!("╰{}╯", "─".repeat(inner_w + 2)));
    out
}

pub fn hstack(left: String, right: String, gap: i64) -> String {
    let llines: Vec<&str> = left.split('\n').collect();
    let rlines: Vec<&str> = right.split('\n').collect();
    let max_n = llines.len().max(rlines.len());
    let max_lw = llines.iter().map(|l| visible_width(l)).max().unwrap_or(0);
    let gap_str = " ".repeat(if gap > 0 { gap as usize } else { 0 });

    let mut out = String::new();
    for i in 0..max_n {
        if i > 0 {
            out.push('\n');
        }
        let l = llines.get(i).copied().unwrap_or("");
        let r = rlines.get(i).copied().unwrap_or("");
        let lw = visible_width(l);
        out.push_str(l);
        out.push_str(&" ".repeat(max_lw.saturating_sub(lw)));
        out.push_str(&gap_str);
        out.push_str(r);
    }
    out
}

pub fn vstack(top: String, bottom: String, gap: i64) -> String {
    let sep = "\n".repeat(if gap >= 0 { (gap + 1) as usize } else { 1 });
    format!("{top}{sep}{bottom}")
}

pub fn spinner(tick: i64) -> String {
    const FRAMES: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
    let idx = if tick >= 0 { (tick % 10) as usize } else { 0 };
    fg(FRAMES[idx].to_string(), "amber".to_string())
}

pub fn badge(text: String, color: String) -> String {
    let padded = format!(" {text} ");
    bold(fg(bg(padded, color), "black".to_string()))
}

pub fn list(items: Vec<String>, selected: i64) -> String {
    let mut out = String::new();
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        if i as i64 == selected {
            out.push_str(&bold(fg(format!("▸ {item}"), "amber".to_string())));
        } else {
            out.push_str(&format!("  {item}"));
        }
    }
    out
}

pub fn markdown(md: String) -> String {
    let mut out = String::new();
    let mut in_code = false;
    for (i, line) in md.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        if line.starts_with("```") {
            in_code = !in_code;
            out.push_str(&dim("────────────────────────────────".to_string()));
        } else if in_code {
            out.push_str(&fg(format!("  {line}"), "cyan".to_string()));
        } else if let Some(h) = line.strip_prefix("# ") {
            out.push_str(&bold(underline(fg(h.to_string(), "amber".to_string()))));
        } else if let Some(h) = line.strip_prefix("## ") {
            out.push_str(&bold(fg(h.to_string(), "yellow".to_string())));
        } else if let Some(q) = line.strip_prefix("> ") {
            out.push_str(&format!(
                "{}{}",
                fg("▎ ".to_string(), "amber".to_string()),
                italic(q.to_string())
            ));
        } else if let Some(b) = line.strip_prefix("- ") {
            out.push_str(&format!(
                "{}{b}",
                fg("• ".to_string(), "amber".to_string())
            ));
        } else {
            out.push_str(line);
        }
    }
    out
}

pub fn confirm(prompt: String) -> bool {
    print!("{} {} ", bold(prompt), dim("[y/N]".to_string()));
    let _ = io::stdout().flush();
    let Some(ans) = crate::io::read_line() else {
        return false;
    };
    let low = ans.trim().to_ascii_lowercase();
    low == "y" || low == "yes" || low == "s"
}

pub fn input(prompt: String, placeholder: String) -> String {
    print!("{} {} ", bold(prompt), dim(placeholder.clone()));
    let _ = io::stdout().flush();
    let Some(ans) = crate::io::read_line() else {
        return placeholder;
    };
    let trimmed = ans.trim().to_string();
    if trimmed.is_empty() {
        placeholder
    } else {
        trimmed
    }
}

pub fn select(prompt: String, options: Vec<String>) -> i64 {
    let n = options.len() as i64;
    if n == 0 {
        return 0;
    }
    let mut sel: i64 = 0;
    let total_lines = n + 1;
    let mut first = true;
    hide_cursor();
    loop {
        if !first {
            print!("\x1b[{}A", total_lines);
        }
        first = false;
        let view = vstack(bold(prompt.clone()), list(options.clone(), sel), 0);
        for line in view.lines() {
            println!("\x1b[2K\r{}", line);
        }
        let _ = io::stdout().flush();
        let k = read_key();
        if k == "up" && sel > 0 {
            sel -= 1;
        } else if k == "down" && sel + 1 < n {
            sel += 1;
        } else if k == "enter" || k == "q" || k == "esc" {
            break;
        }
    }
    show_cursor();
    sel
}
