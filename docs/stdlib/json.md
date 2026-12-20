# `std/json`

Lightweight JSON field extraction (ideal for NDJSON/logs) and string escaping.

```rust
import std/json;
```

| Function | Signature | Description |
| --- | --- | --- |
| `json::is_valid` | `(string) -> bool` | Check basic JSON structure |
| `json::get_string` | `(string, string) -> Option[string]` | Extract string field by key |
| `json::get_int` | `(string, string) -> Option[int]` | Extract integer field by key |
| `json::get_float` | `(string, string) -> Option[float]` | Extract float field by key |
| `json::get_bool` | `(string, string) -> Option[bool]` | Extract boolean field by key |
| `json::stringify_string` | `(string) -> string` | Escape and quote JSON string |
