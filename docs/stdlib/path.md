# `std/path`

Cross-platform file path manipulation helpers for safely joining path segments and extracting directory, file name, and extension components.

```rust
import std/path;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `path::join` | `(string, string) -> string` | Join two path segments with the platform separator |
| `path::basename` | `(string) -> string` | Extract the file name component (e.g. `"data.csv"`) |
| `path::dirname` | `(string) -> string` | Extract the parent directory path |
| `path::extension` | `(string) -> string` | Extract extension without leading dot (e.g. `"csv"`) |

---

## Joining & Inspecting Paths

Avoid manual `"/"` concatenation — use `path::join` so trailing slashes and OS separators are handled cleanly:

```rust
let out = path::join("reports/2026", "sales.csv"); // "reports/2026/sales.csv"
```

Dispatch ETL parsers by file extension using `path::extension`:

```rust
let ext = path::extension(file_path);
if ext == "csv" {
    println("Using CSV parser");
} else if ext == "json" {
    println("Using JSON parser");
}
```

---

## Putting It Together

```rust
import std/path;

fn main() {
    let full = path::join("reports/2026", "sales.csv");
    println("Path: ${full}");
    println("Dir:  ${path::dirname(full)}");
    println("File: ${path::basename(full)}");
    println("Ext:  ${path::extension(full)}");
}
```
