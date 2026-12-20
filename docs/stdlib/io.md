# `std/io`

Standard input/output streams.

```rust
import std/io;
```

| Function | Signature | Description |
| --- | --- | --- |
| `io::read_line` | `() -> Option[string]` | Read one line from `stdin` (`None` on EOF) |
| `io::read_stdin` | `() -> Result[string, string]` | Read all of `stdin` |
| `io::write_stdout` | `(string) -> unit` | Write to `stdout` without newline |
| `io::write_stderr` | `(string) -> unit` | Write line to `stderr` |
