# `std/env`

CLI arguments, environment variables, working directory, and process exit.

```rust
import std/env;
```

| Function | Signature | Description |
| --- | --- | --- |
| `env::args` | `() -> Slice[string]` | Command-line arguments (`argv`) |
| `env::var` | `(string) -> Option[string]` | Read environment variable |
| `env::cwd` | `() -> Result[string, string]` | Current working directory |
| `env::exit` | `(int) -> unit` | Exit process with status code |
