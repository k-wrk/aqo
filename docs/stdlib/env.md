# `std/env`

Access command-line arguments (`argv`), environment variables, the current working directory, and process exit codes. Essential for configurable CLIs and 12-factor ETL jobs.

```rust
import std/env;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `env::args` | `() -> Slice[string]` | Return command-line arguments (`argv`) |
| `env::var` | `(string) -> Option[string]` | Read an environment variable (`None` if unset) |
| `env::require` | `(string) -> Result[string, string]` | Read a required env var or return `Err` if missing |
| `env::load_dotenv` | `(string) -> Result[unit, string]` | Load `KEY=VALUE` pairs from a `.env` file (without overwriting existing vars) |
| `env::set` | `(string, string) -> unit` | Set an environment variable for the current process and child processes |
| `env::cwd` | `() -> Result[string, string]` | Return the current working directory path |
| `env::exit` | `(int) -> unit` | Terminate the process with exit status code |

---

## Command-Line Arguments (`env::args`)

`env::args()` returns a `Slice[string]` where `args[0]` is the executable path and `args[1..]` are the user-supplied arguments:

```rust
let args = env::args();
if slice_len(args) < 2 {
    eprintln("Usage: app <input-file>");
    env::exit(1);
}
let input = args[1];
```

## Environment Variables (`env::var`)

Returns `Option[string]` so you can explicitly handle missing secrets or supply defaults with `opt::unwrap_or`:

```rust
let mode = opt::unwrap_or(env::var("APP_ENV"), "development");
```

## Working Directory & Exit Codes (`env::cwd`, `env::exit`)

- **`env::cwd()`** returns `Result[string, string]` with the current directory.
- **`env::exit(code)`** exits immediately (`0` = success, non-zero = error).

---

## Putting It Together

```rust
import std/env;

fn main() -> Result[unit, string] {
    let dir = env::cwd()?;
    println("Working directory: ${dir}");

    let mode = opt::unwrap_or(env::var("APP_ENV"), "development");
    println("Mode: ${mode}");

    let args = env::args();
    if slice_len(args) < 2 {
        eprintln("Usage: app <input-file>");
        env::exit(1);
    }
    println("Input: ${args[1]}");
    return Ok(());
}
```
