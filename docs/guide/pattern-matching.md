# Pattern Matching & Unions

Instead of `null` pointers or exceptions, Aqo models states explicitly with **Tagged Unions (`union`)** and **exhaustive `match`**.

## Declaring a `union`

Variants can be unit, tuple, or struct variants:

```rust
union RowStatus {
    Valid(int),
    Skipped,
    Invalid { id: int, reason: string },
}
```

## Exhaustive `match`

The compiler verifies at compile time that every variant is handled (unless a wildcard `_` is present):

```rust
fn describe(status: RowStatus) -> string {
    return match status {
        RowStatus::Valid(amt) => "valid: ${amt}",
        RowStatus::Skipped => "skipped",
        RowStatus::Invalid { id, reason } => "invalid #${id}: ${reason}",
    };
}
```

Missing a variant produces a compile error:

```text
error: non-exhaustive match on union 'RowStatus': missing variant(s): Invalid
```

## `Option[T]`, `Result[T, E]`, and the `?` Operator

`Option[T]` (`Some(v)` / `None`) and `Result[T, E]` (`Ok(v)` / `Err(e)`) are built into the prelude. Use `?` to propagate errors cleanly without repetitive `match` blocks:

```rust
import std/str;
import std/csv;
import std/fs;

fn load_total(path: string) -> Result[int, string] {
    let text = fs::read_to_string(path)?;  // returns Err immediately on failure
    let cols = csv::parse_line(text, ",");
    let amount = str::parse_int(cols[2])?; // returns Err immediately on failure
    return Ok(amount * 2);
}
```

Next: **[Control Flow](control-flow.md)**.
