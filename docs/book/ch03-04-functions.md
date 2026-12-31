# 3.4 Functions

Aqo has no classes, inheritance, or virtual method dispatch. Instead, you organize programs into **explicit, standalone functions** that take data in and return new data out.

## Defining a Function

Functions are declared with `fn`, followed by the function name, a parenthesized parameter list with explicit types, an optional return type (`-> Type`), and a body block:

```rust
fn add(a: int, b: int) -> int {
    return a + b;
}

fn log_banner(title: string) {
    println("=== ${title} ===");
}
```

### Explicit Signatures

Every parameter **must** have a type annotation. This serves two purposes:

1. The compiler can check every call site independently without fragile whole-program inference.
2. Any reader immediately knows the exact contract of a function just by reading its first line.

### Explicit `return`

Whenever a function declares a return type (`-> T`), every execution path **must** end with an explicit `return` statement:

```rust
fn max_int(a: int, b: int) -> int {
    if a >= b {
        return a;
    }
    return b;
}
```

You can also use early `return` statements to keep validation logic flat and readable:

```rust
fn validate_port(port: int) -> bool {
    if port < 1 {
        return false;
    }
    if port > 65535 {
        return false;
    }
    return true;
}
```

## Default Parameters & Named Arguments

Parameters can declare default values, and callers can pass arguments by name (checked at compile time with zero runtime overhead):

```rust
fn connect(host: string, port: int = 5432, tls: bool = true) -> string {
    let scheme = if tls { "https" } else { "http" };
    return "${scheme}://${host}:${port}";
}

fn main() {
    println(connect("db.local"));                                  // https://db.local:5432
    println(connect("db.local", tls: false));                      // http://db.local:5432
    println(connect(port: 3306, host: "mysql.local", tls: false)); // http://mysql.local:3306
}
```

## Returning Multiple Values with Tuples

Functions can return lightweight tuples `(A, B)` and callers can destructure them directly in `let`:

```rust
fn split_pair(n: int) -> (int, int) {
    return (n, n * 2);
}

let (a, b) = split_pair(21); // a == 21, b == 42
```

## Declaration Order

Functions in Aqo can be declared in **any order**. You can put `fn main()` at the top of your file or at the bottom — the compiler resolves all top-level functions before type-checking bodies:

```rust
fn main() {
    println("${double(21)}");
}

fn double(x: int) -> int {
    return x * 2;
}
```

## Recursion

Functions may call themselves recursively. Just remember to define a clear base case:

```rust
fn factorial(n: int) -> int {
    if n <= 1 {
        return 1;
    }
    return n * factorial(n - 1);
}

fn main() {
    println("5! = ${factorial(5)}"); // 5! = 120
}
```

## Writing Pipe-Friendly Functions

As we saw in the previous section, placing the main data parameter first makes your functions composable with `|>`:

```rust
fn apply_tax(amount: float, rate: float) -> float {
    return amount * (1.0 + rate);
}

fn round_cents(amount: float) -> float {
    let cents = float_to_int(amount * 100.0);
    return int_to_float(cents) / 100.0;
}

fn main() {
    let final_price = 100.0
        |> apply_tax(0.085)
        |> round_cents;

    println("Final: ${final_price}");
}
```

---

Previous: **[3.3 Operators & Pipe](ch03-03-operators-and-pipe.md)** · Next: **[3.5 Control Flow](ch03-05-control-flow.md)**
