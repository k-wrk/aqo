# `std/parquet`

Read Apache Parquet columnar files and extract records as JSON object strings for analytical ETL pipelines.

!!! note "On-demand feature"
    `std/parquet` is compiled on-demand via the `parquet` Cargo feature in `runtime/aqo_rt` only when imported.

```rust
import std/parquet;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `parquet::read_json` | `(string) -> Result[Slice[string], string]` | Read all rows from a Parquet file as JSON object strings |

---

## Reading Parquet with `std/json`

Each returned element is a JSON object string keyed by column name, ready to be queried with `json::get_string`, `json::get_int`, or `json::get_float`:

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
