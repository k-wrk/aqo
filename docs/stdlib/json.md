# `std/json`

Full JSON serialization and deserialization for Aqo `struct` and tagged `union` types (`encode`, `encode_pretty`, `decode`), plus lightweight dynamic queries (`get_path`, `get_array`, `keys`, `merge`) for NDJSON logs, REST APIs, and ETL pipelines.

```rust
import std/json;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `json::encode` | `(T) -> string` | Serialize any `struct`, `union`, `Slice`, `Map`, or primitive to compact JSON |
| `json::encode_pretty` | `(T) -> string` | Serialize any value to pretty-printed JSON |
| `json::decode` | `(string) -> Result[T, string]` | Deserialize JSON directly into a typed `struct` or `union` (annotate target type) |
| `json::is_valid` | `(string) -> bool` | Check whether a string has valid JSON structure |
| `json::get_string` | `(string, string) -> Option[string]` | Extract a top-level string field by key |
| `json::get_int` | `(string, string) -> Option[int]` | Extract a top-level integer field by key |
| `json::get_float` | `(string, string) -> Option[float]` | Extract a top-level float field by key |
| `json::get_bool` | `(string, string) -> Option[bool]` | Extract a top-level boolean field by key |
| `json::get_path` | `(string, string) -> Option[string]` | Extract nested value by dot/index path (`"user.address.city"`, `"items.0.id"`) |
| `json::get_array` | `(string, string) -> Option[Slice[string]]` | Extract a top-level JSON array field as a slice of JSON strings |
| `json::keys` | `(string) -> Result[Slice[string], string]` | List all top-level keys of a JSON object |
| `json::merge` | `(string, string) -> Result[string, string]` | Merge two JSON objects (second overrides matching keys in first) |
| `json::parse_array` | `(string) -> Result[Slice[string], string]` | Parse a JSON array string into a slice of element strings |
| `json::stream_ndjson` | `(string, \|string\| -> unit) -> Result[unit, string]` | Stream non-empty JSON lines from an NDJSON file with $O(1)$ memory |
| `json::stringify_string` | `(string) -> string` | Escape and quote a string as a JSON string literal |
| `json::stringify_map` | `(Map[string, string]) -> string` | Serialize a string map into a JSON object string |
| `json::stringify_slice` | `(Slice[string]) -> string` | Serialize a string slice into a JSON array string |

---

## Typed `struct` & `union` Serialization (`encode`, `encode_pretty`, `decode`)

Every Aqo `struct` and tagged `union` supports zero-boilerplate JSON encoding and decoding:

```rust
import std/json;

struct User {
    id: int,
    name: string,
    active: bool,
}

fn main() -> Result[unit, string] {
    let u = User { id: 1, name: "Ada", active: true };
    let compact = json::encode(u);
    let pretty  = json::encode_pretty(u);

    let decoded: Result[User, string] = json::decode(compact);
    let user = decoded?;
    println("Decoded: ${user.name}");
    return Ok(());
}
```

## Dynamic Inspection & Merging (`keys`, `get_array`, `merge`, `get_path`)

When working with semi-structured webhooks, API responses, or NDJSON logs where you don't want to model the entire schema as a `struct`, `std/json` provides lightweight dynamic extractors and combinators.

### Validating & Reading Primitive Fields (`is_valid`, `get_*`)

All `json::get_*` helpers return `Option[T]` (`None` if the key is missing or has a different JSON type), making them safe to pair with `opt::unwrap_or`:

```rust
let line = "{\"id\":42,\"region\":\"south\",\"tax\":0.085,\"active\":true}";

if json::is_valid(line) {
    let id     = opt::unwrap_or(json::get_int(line, "id"), 0);
    let region = opt::unwrap_or(json::get_string(line, "region"), "unknown");
    let tax    = opt::unwrap_or(json::get_float(line, "tax"), 0.0);
    let active = opt::unwrap_or(json::get_bool(line, "active"), false);
    println("${region} #${id} (tax=${tax}, active=${active})");
}
```

### Nested Path Queries (`json::get_path`)

Use dot-separated paths — including numeric array indices — to reach nested values in a single call:

```rust
let payload = "{\"user\":{\"name\":\"Ada\",\"address\":{\"city\":\"London\"}},\"items\":[{\"sku\":\"A1\"}]}";

let city = opt::unwrap_or(json::get_path(payload, "user.address.city"), "unknown");
let sku  = opt::unwrap_or(json::get_path(payload, "items.0.sku"), "");
println("City: ${city}, first SKU: ${sku}");
```

### Working with Arrays (`get_array`, `parse_array`)

- **`json::get_array(json, key)`** extracts a top-level array field as `Option[Slice[string]]`, where each element is its raw JSON representation.
- **`json::parse_array(json)`** parses a standalone JSON array string into `Result[Slice[string], string]`.

```rust
let event = "{\"tags\":[\"etl\",\"cli\",\"native\"]}";
let tags = opt::unwrap_or(json::get_array(event, "tags"), []);
for t in tags {
    println("Tag: ${t}");
}

let items = json::parse_array("[10, 20, 30]")?;
```

### Inspecting Keys (`json::keys`)

Discover what fields exist in an unknown JSON object — great for schema auditing or detecting unexpected webhook fields:

```rust
let ks = json::keys("{\"id\":1,\"region\":\"south\",\"extra\":true}")?;
for k in ks {
    println("Key: ${k}");
}
```

### Enriching Objects (`json::merge`)

`json::merge(base, patch)` merges two JSON objects into a new JSON string. Matching keys in `patch` override those in `base`:

```rust
let raw      = "{\"id\":42,\"status\":\"pending\"}";
let metadata = "{\"status\":\"verified\",\"source\":\"webhook\"}";
let enriched = json::merge(raw, metadata)?;
// {"id":42,"source":"webhook","status":"verified"}
```

## Putting It Together

```rust
import std/json;

fn main() -> Result[unit, string] {
    let base = "{\"id\":101,\"user\":{\"city\":\"London\"},\"tags\":[\"etl\",\"v2\"]}";
    let patch = "{\"processed\":true}";

    let enriched = json::merge(base, patch)?;
    let ks = json::keys(enriched)?;
    let city = opt::unwrap_or(json::get_path(enriched, "user.city"), "unknown");
    let tags = opt::unwrap_or(json::get_array(enriched, "tags"), []);

    println("Keys: ${slice_len(ks)}, City: ${city}, Tags: ${slice_len(tags)}");
    return Ok(());
}
```
