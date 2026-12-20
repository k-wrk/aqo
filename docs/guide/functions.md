# Functions

Aqo has no classes, inheritance, or virtual methods. Logic is organized into **explicit functions** that take data and return new data.

## Explicit Signatures & Explicit `return`

Every function explicitly declares parameter types, return type (defaults to `unit` if omitted), and **always uses an explicit `return`** when returning a value:

```rust
fn add(a: int, b: int) -> int {
    return a + b;
}

fn log_banner(title: string) {
    println("=== ${title} ===");
}
```

## Declaration Order & Recursion

Functions can be declared in any order and may call each other recursively:

```rust
fn factorial(n: int) -> int {
    if n <= 1 {
        return 1;
    }
    return n * factorial(n - 1);
}
```

Next: **[Structs, Slices & Maps](structs-and-slices.md)**.
