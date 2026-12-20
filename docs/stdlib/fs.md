# `std/fs`

File system I/O, including $O(1)$-memory line streaming.

```rust
import std/fs;
```

| Function | Signature | Description |
| --- | --- | --- |
| `fs::read_to_string` | `(string) -> Result[string, string]` | Read entire file |
| `fs::write_string` | `(string, string) -> Result[unit, string]` | Create or overwrite file |
| `fs::append_string` | `(string, string) -> Result[unit, string]` | Append to file |
| `fs::exists` | `(string) -> bool` | Check path existence |
| `fs::remove` | `(string) -> Result[unit, string]` | Delete file |
| `fs::read_lines` | `(string) -> Result[Slice[string], string]` | Read all lines |
| `fs::write_lines` | `(string, Slice[string]) -> Result[unit, string]` | Write lines to file |
| `fs::each_line` | `(string, \|string\| -> unit) -> Result[unit, string]` | Stream file line-by-line ($O(1)$ RAM) |
