# `std/sqlite`

Embedded SQLite database queries and parameterized execution via bundled `rusqlite`, with JSON row output for lightweight ETL state, lookups, deduplication tables, and local sinks.

```rust
import std/sqlite;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `sqlite::exec` | `(string, string) -> Result[int, string]` | Execute SQL against `db_path` and return affected rows |
| `sqlite::exec_params` | `(string, string, Slice[string]) -> Result[int, string]` | Execute parameterized SQL (`?` placeholders) safely |
| `sqlite::query_json` | `(string, string, Slice[string]) -> Result[Slice[string], string]` | Run parameterized `SELECT` returning JSON object strings |
| `sqlite::query_scalar` | `(string, string, Slice[string]) -> Result[Option[string], string]` | Return first column of first row, or `None` |

---

## Safe Parameterized Writes (`exec_params`)

Always prefer `sqlite::exec_params` over string interpolation when inserting external data to prevent SQL injection and quote-escaping bugs:

```rust
let _ = sqlite::exec_params(
    "etl.db",
    "INSERT INTO users (id, email) VALUES (?, ?)",
    ["u1", "ada@example.com"],
)?;
```

## Querying Rows & Scalars (`query_json`, `query_scalar`)

- **`sqlite::query_json`** returns each row as a JSON string ready for `std/json`.
- **`sqlite::query_scalar`** is ideal for `COUNT(*)`, `SUM(...)`, or single-cell lookups.

---

## Putting It Together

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
        Some(n) => println("Total: ${n}"),
        None => println("Total: 0"),
    }
    return Ok(());
}
```
