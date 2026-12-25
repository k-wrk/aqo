# `std/json`

Lightweight JSON validation, typed field and nested path extraction, array parsing, and serialization — ideal for NDJSON logs, API payloads, and ETL pipelines.

```rust
import std/json;
```

| Function | Signature | Description |
| --- | --- | --- |
| `json::is_valid` | `(string) -> bool` | Check whether a string has valid JSON structure |
| `json::get_string` | `(string, string) -> Option[string]` | Extract a top-level string field by key |
| `json::get_int` | `(string, string) -> Option[int]` | Extract a top-level integer field by key |
| `json::get_float` | `(string, string) -> Option[float]` | Extract a top-level float field by key |
| `json::get_bool` | `(string, string) -> Option[bool]` | Extract a top-level boolean field by key |
| `json::get_path` | `(string, string) -> Option[string]` | Extract nested value by dot/index path (e.g. `"user.address.city"` or `"items.0.id"`) |
| `json::parse_array` | `(string) -> Result[Slice[string], string]` | Parse a JSON array string into a slice of JSON element strings |
| `json::stringify_string` | `(string) -> string` | Escape and quote a string as a JSON string literal |
| `json::stringify_map` | `(Map[string, string]) -> string` | Serialize a string map into a JSON object string |
| `json::stringify_slice` | `(Slice[string]) -> string` | Serialize a string slice into a JSON array string |

## Example

```rust
import std/json;

fn main() -> Result[unit, string] {
    let payload = "{\"user\":{\"name\":\"Ada\",\"address\":{\"city\":\"London\"}},\"active\":true}";
    if json::is_valid(payload) {
        match json::get_path(payload, "user.address.city") {
            Some(city) => println("City: " + city),
            None => println("City not found"),
        }
    }

    let items = json::parse_array("[\"alpha\",\"beta\",\"gamma\"]")?;
    println("Serialized: " + json::stringify_slice(items));
    return Ok(());
}
```
