# 11.1 Writing Automated Tests

Aqo includes first-class `test` blocks built directly into the language and compiler — no external test framework or runner configuration is required.

## Anatomy of a `test` Block

Write a `test` block anywhere at the top level of your `.aq` file, right next to the functions it verifies:

```rust
fn add(a: int, b: int) -> int {
    return a + b;
}

test "add sums two integers" {
    assert_eq(add(2, 3), 5);
    assert_eq(add(-1, 1), 0);
}

test "boolean assertions" {
    assert(10 > 5);
    assert("aqo" != "python");
}
```

## Assertions

Two built-in assertion helpers are always available from the Prelude:

- **`assert(condition: bool)`** — fails the test if `condition` is `false`.
- **`assert_eq(actual, expected)`** — fails the test if `actual != expected`, printing both values on failure.

## Running Tests

Run all `test` blocks in a file with `aqo test`:

```bash
aqo test my_pipeline.aq
```

If you are working inside the Aqo repository with `just`, you can run all compiler and `.aq` test suites with:

```bash
just test
```

## Zero Production Overhead

When you build your program normally with `aqo build` or `aqo run`, all `test` blocks are **stripped out** by the compiler. They never bloat your release binary or execute in production.

## Testing Pure ETL Functions

Because Aqo encourages the **Functional Core, Imperative Shell** pattern, you can test validation, parsing, and aggregation functions directly with in-memory structs and slices:

```rust
test "rejects negative amounts" {
    let row = RawRow { id: 1, customer: "Ana", amount: -10 };
    let ok = match validate_row(row) {
        RowStatus::Invalid { id, reason } => id == 1,
        _ => false,
    };
    assert(ok);
}
```

---

Previous: **[10.2 Functional Pipe Architecture](ch10-02-pipe-architecture.md)** · Next: **[12. Building a Production ETL CLI](ch12-00-cli-project.md)**
