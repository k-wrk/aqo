# `std/fs`

File system I/O for reading, writing, listing, globbing, and $O(1)$-memory line streaming across local files and directories. All fallible operations return `Result[T, string]` so they work cleanly with `?`.

```rust
import std/fs;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `fs::read_to_string` | `(string) -> Result[string, string]` | Read entire file contents as UTF-8 |
| `fs::write_string` | `(string, string) -> Result[unit, string]` | Create or overwrite file with string |
| `fs::append_string` | `(string, string) -> Result[unit, string]` | Append string to end of file |
| `fs::exists` | `(string) -> bool` | Check if file or directory exists |
| `fs::remove` | `(string) -> Result[unit, string]` | Delete a file |
| `fs::mkdir` | `(string, recursive: bool = false) -> Result[unit, string]` | Create a directory (`recursive: true` = `mkdir -p`) |
| `fs::copy` | `(string, string) -> Result[unit, string]` | Copy a file from `src` to `dst` |
| `fs::rename` | `(string, string) -> Result[unit, string]` | Rename or atomically move a file |
| `fs::chmod` | `(string, string) -> Result[unit, string]` | Set Unix octal permissions (e.g. `"600"`, `"755"`) |
| `fs::read_lines` | `(string) -> Result[Slice[string], string]` | Read all lines into a slice |
| `fs::write_lines` | `(string, Slice[string]) -> Result[unit, string]` | Write a slice of lines to a file |
| `fs::each_line` | `(string, \|string\| -> unit) -> Result[unit, string]` | Stream file line-by-line ($O(1)$ memory) |
| `fs::glob` | `(string) -> Result[Slice[string], string]` | Match file paths via glob pattern |
| `fs::list_dir` | `(string) -> Result[Slice[string], string]` | List entries in a directory |

---

## Whole-File Reading & Writing

Use `read_to_string`, `write_string`, and `append_string` for small-to-medium files (configs, JSON payloads, reports):

```rust
let body = fs::read_to_string("config.json")?;
let _ = fs::write_string("out/report.txt", "Done\n")?;
let _ = fs::append_string("out/audit.log", "2026-12-26 OK\n")?;
```

## Line-Based I/O & $O(1)$ Streaming

- **`fs::read_lines(path)`** loads all lines into memory as `Slice[string]`.
- **`fs::write_lines(path, lines)`** writes a `Slice[string]` with newlines.
- **`fs::each_line(path, |line| { ... })`** streams one line at a time using $O(1)$ memory — **always prefer `each_line` for multi-gigabyte CSV or NDJSON files**.

```rust
let _ = fs::each_line("huge.ndjson", |line| {
    println(line);
})?;
```

## Directory Discovery & Cleanup (`glob`, `list_dir`, `exists`, `remove`)

```rust
let csv_files = fs::glob("data/2026-*.csv")?;
if fs::exists("tmp.txt") {
    let _ = fs::remove("tmp.txt")?;
}
```

---

## Putting It Together

```rust
import std/fs;

fn main() -> Result[unit, string] {
    let files = fs::glob("data/*.csv")?;
    for file in files {
        println("Processing: ${file}");
        let _ = fs::each_line(file, |line| {
            println("  ${line}");
        })?;
    }

    let entries = fs::list_dir("data")?;
    let _ = fs::write_lines("manifest.txt", entries)?;
    if fs::exists("manifest.txt") {
        println("Wrote manifest.txt");
    }
    return Ok(());
}
```
