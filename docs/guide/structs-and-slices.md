# Structs, Slices & Maps

## Structs & Functional Update (`..base`)

Structs are **immutable by default**. To create a modified copy without repeating every field, use `..base`:

```rust
struct RawRow {
    id: int,
    customer: string,
    amount: int,
}

fn apply_discount(row: RawRow, discount: int) -> RawRow {
    return RawRow { amount: row.amount - discount, ..row };
}
```

## `Slice[T]` with Copy-on-Write & Lambdas

`Slice[T]` uses reference counting (`rc`) with Copy-on-Write: when `rc == 1`, `slice::push` and `slice::set` mutate in-place; when `rc > 1`, the buffer is cloned to preserve immutability.

`std/slice` also supports short lambdas (`|x| expr`) for declarative pipelines:

```rust
import std/slice;

let total = orders
    |> slice::filter(|o| o.amount > 0)
    |> slice::map(|o| apply_bonus(o, 10))
    |> slice::fold(0, |acc, o| acc + o.amount);
```

## `Map[string, V]` (COW Dictionary)

For `GROUP BY`, key counts, and in-memory lookups, use `Map[string, V]`:

```rust
import std/map;

let totals: Map[string, int] = map::new();
totals = map::set(totals, "south", 300);
let val = map::get_or(totals, "south", 0);
```

Next: **[Modules & Tooling](modules-and-tooling.md)**.
