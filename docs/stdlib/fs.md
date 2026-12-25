# `std/fs`

File system I/O for reading, writing, listing, globbing, and $O(1)$-memory line streaming across local files and directories.

```rust
import std/fs;
```

| Function | Signature | Description |
| --- | --- | --- |
| `fs::read_to_string` | `(string) -> Result[string, string]` | Read entire file contents as a UTF-8 string |
| `fs::write_string` | `(string, string) -> Result[unit, string]` | Create or overwrite a file with a string |
| `fs::append_string` | `(string, string) -> Result[unit, string]` | Append a string to the end of a file |
| `fs::exists` | `(string) -> bool` | Check whether a file or directory path exists |
| `fs::remove` | `(string) -> Result[unit, string]` | Delete a file at the given path |
| `fs::read_lines` | `(string) -> Result[Slice[string], string]` | Read all lines of a file into a slice |
| `fs::write_lines` | `(string, Slice[string]) -> Result[unit, string]` | Write a slice of lines to a file |
| `fs::each_line` | `(string, \|string\| -> unit) -> Result[unit, string]` | Stream a file line-by-line with $O(1)$ memory |
| `fs::glob` | `(string) -> Result[Slice[string], string]` | Match file paths using a glob pattern (e.g. `"data/*.csv"`) |
| `fs::list_dir` | `(string) -> Result[Slice[string], string]` | List entries in a directory |

## Example

```rust
import std/fs;

fn main() -> Result[unit, string] {
    let files = fs::glob("data/*.csv")?;
    for file in files {
        println("Processing: " + file);
        let _ = fs::each_line(file, |line| {
            println("  " + line);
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
