# Control Flow

All conditions in Aqo strictly require `bool`.

## `if` / `else if` / `else`

```rust
fn classify(amount: int) -> string {
    if amount < 0 {
        return "invalid";
    } else if amount == 0 {
        return "empty";
    } else {
        return "valid";
    }
}
```

## `for item in slice`

Iterates over every element of a `Slice[T]` with bounds checking:

```rust
fn sum_amounts(amounts: Slice[int]) -> int {
    let total = 0;
    for a in amounts {
        total = total + a;
    }
    return total;
}
```

## `while`

```rust
let n = 3;
while n > 0 {
    println("${n}");
    n = n - 1;
}
```

Next: **[Functions](functions.md)**.
