# `std/process`

Run external commands and capture `stdout`.

```rust
import std/process;
```

| Function | Signature | Description |
| --- | --- | --- |
| `process::run` | `(string) -> Result[string, string]` | Run shell command and return `stdout` or error |
