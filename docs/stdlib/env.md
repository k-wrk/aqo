# `std/env`

Access command-line arguments, environment variables, the current working directory, and process exit codes.

```rust
import std/env;
```

| Function | Signature | Description |
| --- | --- | --- |
| `env::args` | `() -> Slice[string]` | Return command-line arguments (`argv`) |
| `env::var` | `(string) -> Option[string]` | Read an environment variable, or `None` if unset |
| `env::cwd` | `() -> Result[string, string]` | Return the current working directory path |
| `env::exit` | `(int) -> unit` | Terminate the process with the given exit status code |

## Example

```rust
import std/env;

fn main() -> Result[unit, string] {
    let dir = env::cwd()?;
    println("Working directory: " + dir);

    let mode = match env::var("APP_ENV") {
        Some(v) => v,
        None => "development",
    };
    println("Mode: " + mode);

    let args = env::args();
    if args.len() < 2 {
        println("Usage: app <input-file>");
        env::exit(1);
    }
    println("Input: " + args[1]);
    return Ok(());
}
```
