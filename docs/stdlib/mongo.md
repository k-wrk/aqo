# `std/mongo`

MongoDB document querying and insertion using JSON strings.

> **On-demand feature:** `std/mongo` is compiled on-demand via the `mongo` Cargo feature in `runtime/aqo_rt` only when imported.

```rust
import std/mongo;
```

| Function | Signature | Description |
| --- | --- | --- |
| `mongo::find_json` | `(string, string, string, string) -> Result[Slice[string], string]` | Query documents in `(uri, db, collection, filter_json)` and return each document as a JSON string |
| `mongo::insert_json` | `(string, string, string, string) -> Result[string, string]` | Insert a JSON document into `(uri, db, collection, doc_json)` and return the inserted ID |

## Example

```rust
import std/mongo;

fn main() -> Result[unit, string] {
    let uri = "mongodb://localhost:27017";
    let id = mongo::insert_json(uri, "etl", "events", "{\"kind\":\"signup\",\"ok\":true}")?;
    println("Inserted ID: " + id);

    let docs = mongo::find_json(uri, "etl", "events", "{\"kind\":\"signup\"}")?;
    for doc in docs {
        println(doc);
    }
    return Ok(());
}
```
