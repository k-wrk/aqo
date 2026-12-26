# 9.2 Error Handling Patterns for ETL

In a CLI tool, a missing config file should usually stop execution immediately. In a 10-million-row ETL pipeline, however, **one malformed row should not crash the entire batch**.

Aqo's `Result[T, E]` and tagged `union` types make both strategies clean and explicit.

## Strategy 1: Fail Fast with `?`

Use `?` for **fatal setup errors** (missing input path, invalid database credentials, unreadable schema):

```rust
import std/fs;

fn run_job(input_path: string) -> Result[int, string] {
    let content = fs::read_to_string(input_path)?;
    // ... process content ...
    return Ok(0);
}
```

## Strategy 2: Dead-Letter Queue (DLQ) for Row-Level Errors

For row-level parsing and validation, catch `Err(reason)` per row, write the bad row + reason to a **Dead-Letter Queue** (a separate error file or table), and keep processing the rest of the stream:

```rust
struct DlqEntry {
    line_num: int,
    raw: string,
    reason: string,
}

// Inside your row loop:
match parse_row(line) {
    Ok(clean) => {
        valid_rows = slice_push(valid_rows, clean);
    },
    Err(reason) => {
        dlq = slice_push(dlq, DlqEntry {
            line_num: line_num,
            raw: line,
            reason: reason,
        });
    },
}
```

At the end of the job, you can report exact metrics (`valid`, `dlq`) and persist the DLQ for inspection or replay using **[`std/runner`](../stdlib/runner.md)** or **[`std/sqlite`](../stdlib/sqlite.md)**.

---

Previous: **[9.1 `Result[T, E]` & `Option[T]`](ch09-01-result-and-option.md)** · Next: **[10.1 Closures & Lambdas](ch10-01-closures.md)**
