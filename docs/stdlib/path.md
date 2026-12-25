# `std/path`

Cross-platform file path manipulation helpers for joining segments and inspecting directory, file name, and extension components.

```rust
import std/path;
```

| Function | Signature | Description |
| --- | --- | --- |
| `path::join` | `(string, string) -> string` | Join two path segments with the platform separator |
| `path::basename` | `(string) -> string` | Extract the file name component (e.g. `"data.csv"`) |
| `path::dirname` | `(string) -> string` | Extract the parent directory path |
| `path::extension` | `(string) -> string` | Extract the file extension without the leading dot (e.g. `"csv"`) |

## Example

```rust
import std/path;

fn main() {
    let full = path::join("reports/2026", "sales.csv");
    println("Path: " + full);
    println("Dir:  " + path::dirname(full));
    println("File: " + path::basename(full));
    println("Ext:  " + path::extension(full));
}
```
