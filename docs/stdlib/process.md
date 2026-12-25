# `std/process`

Run external shell commands and capture their `stdout` as a `Result[string, string]` for integrating CLI tools into Aqo scripts and pipelines.

```rust
import std/process;
```

| Function | Signature | Description |
| --- | --- | --- |
| `process::run` | `(string) -> Result[string, string]` | Run shell command and return `stdout` or error |

## Example

```rust
import std/process;
import std/str;

fn main() {
    match process::run("uname -s") {
        Ok(out) => {
            let os = str::trim(out);
            println("Running on: " + os);
        }
        Err(err) => eprintln("Command failed: " + err),
    }
}
```
