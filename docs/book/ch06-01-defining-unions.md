# 6.1 Defining Tagged Unions

While `struct` groups fields that **all exist at the same time** (an *AND* type), a **tagged `union`** represents a value that can be **one of several possible variants** (an *OR* type — also known as an enum or sum type in Rust, Gleam, and ML languages).

Tagged unions are the foundation of Aqo's safety: they replace `null`, magic error codes, and ad-hoc string status flags.

## Declaring a `union`

A `union` can contain three kinds of variants:

1. **Unit variants** — carry no data (`Skipped`).
2. **Tuple variants** — carry positional data (`Valid(int)`).
3. **Struct variants** — carry named fields (`Invalid { id: int, reason: string }`).

```rust
union RowStatus {
    Valid(int),
    Skipped,
    Invalid { id: int, reason: string },
}
```

## Constructing Union Values

Prefix the variant name with `UnionName::`:

```rust
fn main() {
    let a = RowStatus::Valid(450);
    let b = RowStatus::Skipped;
    let c = RowStatus::Invalid { id: 3, reason: "negative amount" };
}
```

All three variables (`a`, `b`, `c`) have the exact same type: `RowStatus`. That means you can store them together in a `Slice[RowStatus]` or return any of them from a function returning `-> RowStatus`.

## Built-in Unions: `Option[T]` and `Result[T, E]`

Two generic unions are so universally useful that they are built directly into the Aqo Prelude:

### `Option[T]` — Replacing `null`
Aqo does **not** have `null` or `nil`. When a value might be absent, use `Option[T]`:

- `Some(value)` — a value of type `T` is present.
- `None` — no value is present.

```rust
fn find_discount(tier: string) -> Option[int] {
    if tier == "gold" {
        return Some(20);
    }
    if tier == "silver" {
        return Some(10);
    }
    return None;
}
```

Because `Option[int]` is a different type from `int`, the compiler forces you to handle the `None` case before you can use the integer — eliminating null-dereference crashes at compile time.

### `Result[T, E]` — Explicit Errors
When an operation can fail, it returns `Result[T, E]`:

- `Ok(value)` — operation succeeded with `T`.
- `Err(error)` — operation failed with `E`.

We will dive deep into `Result[T, E]` and the `?` operator in **[Chapter 9](ch09-01-result-and-option.md)**.

---

Previous: **[5.2 Struct Patterns for ETL](ch05-02-struct-patterns.md)** · Next: **[6.2 Exhaustive Pattern Matching with `match`](ch06-02-match.md)**
