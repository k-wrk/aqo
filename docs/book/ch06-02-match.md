# 6.2 Exhaustive Pattern Matching with `match`

To inspect a `union` value and extract its inner payload, Aqo provides the `match` expression.

## Basic `match` Expression

`match` compares a value against a series of patterns (arms) and executes the first arm that matches. Because `match` is an **expression**, it evaluates to a value that you can `return` or bind to a `let` variable:

```rust
union RowStatus {
    Valid(int),
    Skipped,
    Invalid { id: int, reason: string },
}

fn describe(status: RowStatus) -> string {
    return match status {
        RowStatus::Valid(amt) => "valid: ${amt}",
        RowStatus::Skipped => "skipped",
        RowStatus::Invalid { id, reason } => "invalid #${id}: ${reason}",
    };
}
```

Notice how each arm destructures its payload cleanly:

- `RowStatus::Valid(amt)` binds the inner `int` to `amt`.
- `RowStatus::Invalid { id, reason }` binds the named fields to `id` and `reason`.

## Multi-Statement Arms

When an arm needs multiple statements (such as logging or updating a local accumulator), wrap the arm body in `{ ... }`:

```rust
match status {
    RowStatus::Valid(amt) => {
        total = total + amt;
        println("added ${amt}");
    },
    RowStatus::Skipped => {
        println("skipped row");
    },
    RowStatus::Invalid { id, reason } => {
        eprintln("error on #${id}: ${reason}");
    },
}
```

## Compiler-Checked Exhaustiveness

The Aqo compiler **enforces exhaustiveness** on every `match` over a `union`. If you forget to handle a variant, compilation fails with a clear error:

```text
error: non-exhaustive match on union 'RowStatus': missing variant(s): Invalid
```

This is a superpower during refactoring: whenever you add a new variant to a `union` (for example, `RowStatus::Duplicate(int)`), the compiler immediately gives you a checklist of every `match` in your program that needs to be updated.

## Wildcard Pattern (`_`)

When you only care about one or two variants and want a default fallback for all others, use the wildcard `_` as the last arm:

```rust
fn is_valid(status: RowStatus) -> bool {
    return match status {
        RowStatus::Valid(_) => true,
        _ => false,
    };
}
```

!!! tip "Prefer explicit arms over `_` when modeling domain states"
    Using `_` is convenient for simple predicates like `is_valid`, but listing every variant explicitly lets the compiler catch missing cases whenever your domain model evolves.

## Matching `Option[T]` and `Result[T, E]`

```rust
fn format_discount(opt: Option[int]) -> string {
    return match opt {
        Some(pct) => "${pct}% off",
        None => "no discount",
    };
}
```

---

Previous: **[6.1 Defining Tagged Unions](ch06-01-defining-unions.md)** · Next: **[7.1 Modules & Imports](ch07-01-modules-and-imports.md)**
