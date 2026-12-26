# 10.1 Closures & Lambdas

Aqo supports concise **lambda expressions (closures)** written with vertical bars `|params| expr`. They shine when passing short predicates, mappers, or reducers to `std/slice` functions.

## Basic Syntax

```rust
|x| x > 0
|o| o.region == "south"
|acc, o| acc + o.amount
```

## Using Closures with `std/slice`

Instead of writing boilerplate `for` loops to filter, transform, and fold data, pass closures directly into `std/slice` combinators:

```rust
import std/slice;

struct Order {
    id: int,
    amount: int,
}

fn apply_bonus(o: Order, bonus: int) -> Order {
    return Order { amount: o.amount + bonus, ..o };
}

fn main() {
    let orders = [
        Order { id: 1, amount: 100 },
        Order { id: 2, amount: -5  },
        Order { id: 3, amount: 250 },
    ];

    let total = orders
        |> slice::filter(|o| o.amount > 0)
        |> slice::map(|o| apply_bonus(o, 10))
        |> slice::fold(0, |acc, o| acc + o.amount);

    println("Total with bonus: ${total}"); // 370
}
```

## When to Use a Named Function vs. a Closure

- **Use a closure (`|x| ...`)** for short, one-line predicates and field projections (`|o| o.amount > 0`, `|s| s.amount`).
- **Use a named `fn`** whenever the logic spans multiple lines, needs a `match`, or deserves its own `test` block.

---

Previous: **[9.2 Error Handling Patterns for ETL](ch09-02-error-patterns.md)** · Next: **[10.2 Functional Pipe Architecture](ch10-02-pipe-architecture.md)**
