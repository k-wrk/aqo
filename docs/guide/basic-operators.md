# Operators & Pipe

## Arithmetic, Comparison & Logical Operators

- **Arithmetic (`int`, `float`):** `+`, `-`, `*`, `/`, and `%` (`int` only).
- **Strings:** `+` concatenates; `==` and `!=` compare content.
- **Comparison:** `==`, `!=`, `<`, `<=`, `>`, `>=` (both sides must share the same type).
- **Logical (`bool`):** `&&`, `||` (short-circuiting), `!`.

## The Pipe Operator (`|>`)

In ETL pipelines, nested calls read inside-out. The pipe operator `|>` lets data flow top-to-bottom:

```rust
batch
    |> filter_valid_amounts
    |> sum_amounts
    |> format_summary
    |> println;
```

### Desugaring Rules

- `x |> f` desugars to `f(x)`
- `x |> f(a, b)` desugars to `f(x, a, b)`

By convention, Aqo functions take the primary data subject as their **first parameter** so they compose naturally with `|>`.

Next: **[Pattern Matching & Unions](pattern-matching.md)**.
