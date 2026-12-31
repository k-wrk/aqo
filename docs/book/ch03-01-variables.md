# 3.1 Variables & Type Inference

In this chapter, we cover the building blocks that appear in almost every Aqo program: variables, primitive types, operators, functions, and control flow.

Let's start with **variables**.

## Declaring Variables with `let`

Local variables are declared with the `let` keyword:

```rust
fn main() {
    let region = "south";
    let count = 42;
    let rate = 0.085;
    let active = true;

    println("${region}: ${count} items (active=${active}, rate=${rate})");
}
```

Notice that you didn't have to write `: string` or `: int` above. Aqo uses **local type inference** for `let` bindings whenever the right-hand side makes the type unambiguous.

## When Explicit Type Annotations Are Required

Aqo never guesses types when there is not enough information on the right-hand side. You **must** provide a type annotation in cases like:

- **Empty slices** (`[]`)
- **`None`** (for `Option[T]`)
- **Empty maps** (`map::new()`)

```rust
import std/map;

fn main() {
    let ids: Slice[int] = [];
    let missing: Option[string] = None;
    let totals: Map[string, int] = map::new();
}
```

You can also add an explicit type annotation to *any* `let` binding for documentation or clarity:

```rust
let max_retries: int = 3;
let threshold: float = 0.95;
```

## Reassignment vs. Immutable Values

In Aqo, local variable bindings can be reassigned with `=` as long as the new value has the **exact same type**:

```rust
fn main() {
    let total = 0;
    total = total + 10;
    total = total + 25;
    println("Total: ${total}"); // Total: 35
}
```

However, **values themselves** (like `string`, `Slice[T]`, and `Map[string, V]`) are **immutable by default**. Calling `slice_push(xs, 4)` does not mutate `xs` in place — it returns a new slice, which you can rebind if you want:

```rust
let xs = [1, 2, 3];
let ys = slice_push(xs, 4);
// xs is still [1, 2, 3]
// ys is [1, 2, 3, 4]
```

We will explore why Aqo separates variable rebinding from value immutability — and how Copy-on-Write keeps this fast — in **[Chapter 4](ch04-01-immutability-and-cow.md)**.

!!! warning "What happens if you assign a different type?"
    Aqo is statically typed. Reassigning a variable to a value of a different type is a compile-time error:
    ```rust
    let count = 10;
    count = "ten"; // Compile error: expected int, found string
    ```

## Discarding Values with `let _`

When a function returns a value (such as a `Result` you intentionally ignore for cleanup), bind it to the wildcard `_`:

```rust
let _ = fs::remove("/tmp/old.tmp");
```

## Naming Conventions

By convention across Aqo and its standard library:

- Variables and functions use `snake_case` (`row_count`, `parse_csv_line`).
- Structs, unions, and union variants use `PascalCase` (`RawRow`, `RowStatus::Valid`).

---

Previous: **[Chapter 2: Programming a Sales ETL Pipeline](ch02-00-etl-project.md)** · Next: **[3.2 Data Types](ch03-02-data-types.md)**
