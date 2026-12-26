# `std/mysql`

MySQL and MariaDB database execution and querying with JSON row output for ETL pipelines.

!!! note "On-demand feature"
    `std/mysql` is compiled on-demand via the `mysql` Cargo feature in `runtime/aqo_rt` only when imported.

```rust
import std/mysql;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `mysql::exec` | `(string, string) -> Result[int, string]` | Execute SQL against `conn_str` and return affected rows |
| `mysql::query_json` | `(string, string) -> Result[Slice[string], string]` | Run `SELECT` returning each row as a JSON object string |
| `mysql::query_scalar` | `(string, string) -> Result[Option[string], string]` | Return first column of first row, or `None` |

---

## Putting It Together

```rust
import std/mysql;

fn main() -> Result[unit, string] {
    let url = "mysql://user:pass@localhost:3306/shop";
    let _ = mysql::exec(url, "CREATE TABLE IF NOT EXISTS orders (id INT, status VARCHAR(32))")?;

    let rows = mysql::query_json(url, "SELECT id, status FROM orders")?;
    for row in rows {
        println(row);
    }

    let total = mysql::query_scalar(url, "SELECT COUNT(*) FROM orders")?;
    match total {
        Some(n) => println("Total: ${n}"),
        None => println("Total: 0"),
    }
    return Ok(());
}
```
