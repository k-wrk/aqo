# `std/parquet`

Read Apache Parquet files and stream records as JSON object strings for analytical ETL pipelines.

> **On-demand feature:** `std/parquet` is compiled on-demand via the `parquet` Cargo feature in `runtime/aqo_rt` only when imported.

```rust
import std/parquet;
```

| Function | Signature | Description |
| --- | --- | --- |
| `parquet::read_json` | `(string) -> Result[Slice[string], string]` | Read all rows from the Parquet file at `path` as JSON object strings |

## Example

```rust
import std/parquet;
import std/json;

fn main() -> Result[unit, string] {
    let rows = parquet::read_json("events.parquet")?;
    for row in rows {
        let event = opt::unwrap_or(json::get_string(row, "event_type"), "");
        println(event);
    }
    return Ok(());
}
```
