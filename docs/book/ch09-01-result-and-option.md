# 9.1 `Result[T, E]` & `Option[T]`

Aqo has **no exceptions** (`try`/`catch`) and **no `null`**. Every fallible operation makes its failure mode part of its return type so errors can never be silently ignored.

## `Option[T]` for Optional Values

Use `Option[T]` when the absence of a value is normal and expected (e.g., looking up a key in a map, finding the first matching item in a slice):

```rust
fn first_even(xs: Slice[int]) -> Option[int] {
    for x in xs {
        if x % 2 == 0 {
            return Some(x);
        }
    }
    return None;
}
```

Handle it with `match`:

```rust
match first_even([1, 3, 4, 7]) {
    Some(n) => println("Found even: ${n}"),
    None => println("No even numbers"),
}
```

## `Result[T, E]` for Recoverable Errors

Use `Result[T, E]` when an operation can fail with a reason (e.g., reading a file, parsing an integer, querying a database):

- `Ok(value)` — succeeded with `value: T`
- `Err(error)` — failed with `error: E` (commonly `string`)

```rust
fn divide(a: int, b: int) -> Result[int, string] {
    if b == 0 {
        return Err("division by zero");
    }
    return Ok(a / b);
}
```

## Propagating Errors with `?`

Matching every intermediate `Result` by hand can get verbose. Inside any function that returns `Result[T, E]`, append **`?`** to a `Result` expression to unwrap `Ok(v)` or return `Err(e)` immediately:

```rust
import std/str;
import std/csv;
import std/fs;

fn load_total(path: string) -> Result[int, string] {
    let text = fs::read_to_string(path)?;   // returns Err immediately if file missing
    let cols = csv::parse_line(text, ",");
    let amount = str::parse_int(cols[2])?;  // returns Err immediately if not an int
    return Ok(amount * 2);
}
```

!!! warning "Where can `?` be used?"
    You can only use `?` inside a function whose return type is `Result[_, E]` with a compatible error type `E`. In `fn main()` (which returns `unit`), handle the `Result` with `match` and print to `eprintln`.

---

Previous: **[8.3 Maps (`Map[string, V]`)](ch08-03-maps.md)** · Next: **[9.2 Error Handling Patterns for ETL](ch09-02-error-patterns.md)**
