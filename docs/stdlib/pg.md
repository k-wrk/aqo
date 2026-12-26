# `std/pg`

PostgreSQL database execution and querying with JSON row output for production ETL sources and sinks.

!!! note "On-demand feature"
    `std/pg` is compiled on-demand via the `pg` Cargo feature in `runtime/aqo_rt` only when imported.

```rust
import std/pg;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `pg::exec` | `(string, string) -> Result[int, string]` | Execute SQL against `conn_str` and return affected rows |
| `pg::query_json` | `(string, string) -> Result[Slice[string], string]` | Run `SELECT` returning each row as a JSON object string |
| `pg::query_scalar` | `(string, string) -> Result[Option[string], string]` | Return first column of first row, or `None` |

---

## Connection Strings & Secrets

Keep credentials out of source code by reading `DATABASE_URL` from `std/env` (auto-loaded from `.env` by `aqo run`):

```rust
let url = opt::unwrap_or(env::var("DATABASE_URL"), "postgres://localhost:5432/analytics");
```

---

## Putting It Together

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
        Some(n) => println("Total: ${n}"),
        None => println("Total: 0"),
    }
    return Ok(());
}
```
