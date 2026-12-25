# `std/pg`

PostgreSQL database execution and querying with JSON row output for ETL sources and sinks.

> **On-demand feature:** `std/pg` is compiled on-demand via the `pg` Cargo feature in `runtime/aqo_rt` only when imported.

```rust
import std/pg;
```

| Function | Signature | Description |
| --- | --- | --- |
| `pg::exec` | `(string, string) -> Result[int, string]` | Execute a SQL statement against `conn_str` and return affected row count |
| `pg::query_json` | `(string, string) -> Result[Slice[string], string]` | Run a `SELECT` query against `conn_str` and return each row as a JSON object string |
| `pg::query_scalar` | `(string, string) -> Result[Option[string], string]` | Run a query against `conn_str` and return the first column of the first row, or `None` |

## Example

```rust
import std/pg;

fn main() -> Result[unit, string] {
    let url = "postgres://user:pass@localhost:5432/analytics";
    let _ = pg::exec(url, "CREATE TABLE IF NOT EXISTS metrics (id INT, val TEXT)")?;

    let rows = pg::query_json(url, "SELECT id, val FROM metrics")?;
    for row in rows {
        println(row);
    }

    let total = pg::query_scalar(url, "SELECT COUNT(*) FROM metrics")?;
    match total {
        Some(n) => println("Total: " + n),
        None => println("Total: 0"),
    }
    return Ok(());
}
```
