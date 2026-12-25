# `std/sqlite`

Embedded SQLite database queries and parameterized execution via `sqlite3`, with JSON row output for lightweight ETL state, lookups, and sinks.

```rust
import std/sqlite;
```

| Function | Signature | Description |
| --- | --- | --- |
| `sqlite::exec` | `(string, string) -> Result[int, string]` | Execute a SQL statement against `db_path` and return affected row count |
| `sqlite::exec_params` | `(string, string, Slice[string]) -> Result[int, string]` | Execute a parameterized SQL statement (`?` placeholders) safely against `db_path` |
| `sqlite::query_json` | `(string, string, Slice[string]) -> Result[Slice[string], string]` | Run a parameterized `SELECT` query and return each row as a JSON object string |
| `sqlite::query_scalar` | `(string, string, Slice[string]) -> Result[Option[string], string]` | Run a parameterized query and return the first column of the first row, or `None` |

## Example

```rust
import std/sqlite;
import std/json;

fn main() -> Result[unit, string] {
    let db = "etl.db";
    let _ = sqlite::exec(db, "CREATE TABLE IF NOT EXISTS users (id TEXT, email TEXT)")?;
    let _ = sqlite::exec_params(db, "INSERT INTO users (id, email) VALUES (?, ?)", ["u1", "ada@example.com"])?;

    let rows = sqlite::query_json(db, "SELECT id, email FROM users WHERE id = ?", ["u1"])?;
    for row in rows {
        println(row);
    }

    let count = sqlite::query_scalar(db, "SELECT COUNT(*) FROM users", [])?;
    match count {
        Some(n) => println("Total: " + n),
        None => println("Total: 0"),
    }
    return Ok(());
}
```
