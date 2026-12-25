# `std/io`

Standard input, output, and error stream primitives for building interactive CLI tools and Unix-style pipes.

```rust
import std/io;
```

| Function | Signature | Description |
| --- | --- | --- |
| `io::read_line` | `() -> Option[string]` | Read one line from `stdin` (`None` on EOF) |
| `io::read_stdin` | `() -> Result[string, string]` | Read all remaining bytes from `stdin` as a string |
| `io::write_stdout` | `(string) -> unit` | Write a string to `stdout` without a trailing newline |
| `io::write_stderr` | `(string) -> unit` | Write a line to `stderr` for diagnostics or errors |

## Example

```rust
import std/io;
import std/str;

fn main() {
    io::write_stdout("Enter your name: ");
    match io::read_line() {
        Some(raw) => {
            let name = raw |> str::trim();
            println("Hello, " + name + "!");
        },
        None => io::write_stderr("error: unexpected EOF on stdin"),
    }
}
```
