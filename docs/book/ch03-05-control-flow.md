# 3.5 Control Flow

Control flow in Aqo is deliberately small and explicit: `if` / `else if` / `else` for branching, `for ... in` for iterating over slices, and `while` for condition-based loops. (We will cover `match` in detail in **[Chapter 6](ch06-02-match.md)**.)

## `if`, `else if`, and `else`

Conditions in `if` statements **do not** require parentheses around them, and **must** evaluate to `bool`:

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

fn main() {
    println(classify(-5));  // invalid
    println(classify(0));   // empty
    println(classify(250)); // valid
}
```

!!! warning "What happens if the condition is not a `bool`?"
    ```rust
    let n = 1;
    if n { // Compile error: condition must be bool, found int
        println("yes");
    }
    ```
    Always write `if n != 0` or `if n > 0`.

## `if` / `else` as an Expression

`if` / `else` can also be used directly as an expression when both branches return the same type:

```rust
let status = if paused { "PAUSED" } else { "LIVE" };
let grade = if score >= 90 { "A" } else if score >= 80 { "B" } else { "C" };
```

## Iterating with `for` (`for item`, `for i, item`, `for k, v`) & `break` / `continue`

Iterate over a `Slice[T]` (optionally with its `0`-based index `i`), or over key-value pairs of a `Map[string, V]`. Use `break` to exit a loop early and `continue` to skip to the next iteration:

```rust
for i, line in lines {
    if i == 0 || str::trim(line) == "" {
        continue;
    }
    if line == "END" {
        break;
    }
    total += 1;
}

for region, amount in totals {
    println("${region} => ${amount}");
}
```

The `for` loop iterates over every element of a `Slice[T]` in order, with automatic bounds checking:

```rust
fn sum_amounts(amounts: Slice[int]) -> int {
    let total = 0;
    for a in amounts {
        total = total + a;
    }
    return total;
}

fn main() {
    let nums = [10, 20, 30, 40];
    println("Sum = ${sum_amounts(nums)}"); // Sum = 100
}
```

When you are transforming or filtering a slice into a new slice, consider using `std/slice` functions (`slice::filter`, `slice::map`, `slice::sum_by`) with `|>` — they often express your intent more concisely than a manual loop. We'll cover those in **[Chapter 8](ch08-01-slices.md)** and **[Chapter 10](ch10-01-closures.md)**.

## Condition Loops with `while`

Use `while` when you want to repeat a block as long as a `bool` condition remains `true`:

```rust
fn main() {
    let n = 3;
    while n > 0 {
        println("Countdown: ${n}");
        n = n - 1;
    }
    println("Liftoff!");
}
```

`while` is especially useful for streaming loops (reading lines from a file or chunks from a network/database cursor until EOF) or retry loops with a bounded attempt counter.

```rust
fn find_first_over(values: Slice[int], limit: int) -> Option[int] {
    let i = 0;
    let len = slice_len(values);
    while i < len {
        let v = values[i];
        if v > limit {
            return Some(v);
        }
        i = i + 1;
    }
    return None;
}
```

---

Previous: **[3.4 Functions](ch03-04-functions.md)** · Next: **[4.1 Immutability & Copy-on-Write](ch04-01-immutability-and-cow.md)**
