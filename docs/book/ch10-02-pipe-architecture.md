# 10.2 Functional Pipe Architecture

Putting immutability, `struct`, `union`, closures, and `|>` together gives you Aqo's signature style: **Functional Core, Imperative Shell**.

## Functional Core, Imperative Shell

Structure your programs in two clean layers:

1. **Functional Core** — Pure functions that take data (`Slice[RawRow]`, `string`, `Order`) and return transformed data (`Slice[CleanRow]`, `Map[string, int]`, `Result[Report, string]`). No file I/O, no database calls, no network.
2. **Imperative Shell** — Thin orchestration in `main()` that reads CLI arguments, extracts raw data from files/DBs, passes it through the pure pipeline, and writes the result to stdout, files, or a database.

```rust
// Pure core: 100% deterministic and trivial to unit test
fn compute_report(rows: Slice[RawRow]) -> string {
    return rows
        |> filter_valid_amounts
        |> sum_amounts
        |> format_summary;
}

// Imperative shell: handles I/O at the boundary
fn main() {
    let batch = load_rows();
    batch |> compute_report |> println;
}
```

Because the core is pure, you can test every edge case in milliseconds with `aqo test` without mocking filesystems or databases.

---

Previous: **[10.1 Closures & Lambdas](ch10-01-closures.md)** · Next: **[11.1 Writing Automated Tests](ch11-01-writing-tests.md)**
