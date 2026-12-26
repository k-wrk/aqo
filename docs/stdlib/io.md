# `std/io`

Standard input, output, and error stream primitives for building interactive CLI tools and Unix-style pipes (`cat data.csv | my_aqo_cli`).

```rust
import std/io;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `io::read_line` | `() -> Option[string]` | Read one line from `stdin` (`None` on EOF) |
| `io::read_stdin` | `() -> Result[string, string]` | Read all remaining bytes from `stdin` |
| `io::write_stdout` | `(string) -> unit` | Write string to `stdout` without newline |
| `io::write_stderr` | `(string) -> unit` | Write line to `stderr` for diagnostics |

---

## Reading from `stdin` (`read_line`, `read_stdin`)

- Use **`io::read_line()`** for interactive prompts or streaming line-by-line from a Unix pipe (returns `None` when EOF is reached).
- Use **`io::read_stdin()`** when you want the entire piped payload at once (for example, a JSON document piped from `curl`).

```rust
// Read all piped input
let payload = io::read_stdin()?;
```

## Writing to `stdout` and `stderr`

Keep primary data output on `stdout` (`io::write_stdout` or `println`) and send progress messages, warnings, and errors to `stderr` (`io::write_stderr` or `eprintln`) so your CLI composes cleanly with shell pipes.

---

## Putting It Together

```rust
import std/io;
import std/str;

fn main() {
    io::write_stdout("Enter your name: ");
    match io::read_line() {
        Some(raw) => {
            let name = raw |> str::trim();
            println("Hello, ${name}!");
        },
        None => io::write_stderr("error: unexpected EOF on stdin"),
    }
}
```
