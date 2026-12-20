# `std/path`

File path utilities.

```rust
import std/path;
```

| Function | Signature | Description |
| --- | --- | --- |
| `path::join` | `(string, string) -> string` | Join two path segments |
| `path::basename` | `(string) -> string` | File name (e.g. `"data.csv"`) |
| `path::dirname` | `(string) -> string` | Parent directory |
| `path::extension` | `(string) -> string` | Extension without dot (e.g. `"csv"`) |
