# `std/process`

Execute external shell commands and capture their `stdout` as a `Result[string, string]`. Useful for integrating system utilities (`git`, `rsync`, `gzip`, `psql`) into Aqo workflows.

```rust
import std/process;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `process::run` | `(cmd: string, dir: string = "") -> Result[string, string]` | Run shell command (optionally in `dir`) and return `stdout` |
| `process::stream` | `(cmd: string, dir: string = "") -> Result[unit, string]` | Run shell command streaming `stdout`/`stderr` live to the terminal |
| `process::which` | `(string) -> bool` | Check whether a binary exists in `PATH` (like `command -v`) |

---

## Running Commands Safely

`process::run(cmd)` returns `Ok(stdout)` when the command exits with status `0`, and `Err(message)` when execution fails or exits non-zero. Always trim trailing newlines with `str::trim`:

```rust
let sha = process::run("git rev-parse --short HEAD")? |> str::trim();
println("Commit: ${sha}");
```

!!! warning "Avoid passing untrusted input to `process::run`"
    Because `process::run` invokes a shell, never interpolate untrusted user or CSV data directly into the command string.

---

## Putting It Together

```rust
import std/process;
import std/str;

fn main() {
    match process::run("uname -s") {
        Ok(out) => {
            let os = str::trim(out);
            println("Running on: ${os}");
        },
        Err(err) => eprintln("Command failed: ${err}"),
    }
}
```
