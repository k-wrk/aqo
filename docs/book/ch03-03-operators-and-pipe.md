# 3.3 Operators & The Pipe Operator

Aqo provides a standard, familiar set of arithmetic, comparison, and logical operators — plus the **pipe operator (`|>`)**, which is central to writing idiomatic Aqo code.

## Arithmetic Operators

| Operator | Meaning | Supported Types | Example |
| --- | --- | --- | --- |
| `+` | Addition / Concatenation | `int`, `float`, `string` | `2 + 3`, `"a" + "b"` |
| `-` | Subtraction / Negation | `int`, `float` | `10 - 4`, `-x` |
| `*` | Multiplication | `int`, `float` | `6 * 7` |
| `/` | Division | `int`, `float` | `10 / 3` (`3`), `10.0 / 4.0` (`2.5`) |
| `%` | Remainder (modulo) | `int` only | `10 % 3` (`1`) |

```rust
let batches = 105 / 10;     // 10 (integer division truncates toward zero)
let remainder = 105 % 10;   // 5
let ratio = 105.0 / 10.0;   // 10.5
let greeting = "Hi, " + "Ada";
```

## Comparison Operators

All comparison operators return `bool`, and both operands must have the **exact same type**:

| Operator | Meaning |
| --- | --- |
| `==` | Equal |
| `!=` | Not equal |
| `<` | Less than |
| `<=` | Less than or equal |
| `>` | Greater than |
| `>=` | Greater than or equal |

Strings compare by value (content equality), not by pointer address:

```rust
let same = "aqo" == "aqo";   // true
let diff = "aqo" != "rust";  // true
```

## Logical Operators

Logical operators work strictly on `bool` values:

| Operator | Meaning | Short-circuiting? |
| --- | --- | --- |
| `&&` | Logical AND | Yes |
| `||` | Logical OR | Yes |
| `!` | Logical NOT | N/A (unary) |

```rust
let is_valid = amount > 0 && region != "";
let should_skip = !is_valid || is_test_mode;
```

Because `&&` and `||` short-circuit, the right-hand side is only evaluated when needed.

## The Pipe Operator (`|>`)

In data processing code, nested function calls force you to read inside-out:

```rust
// Hard to read: start in the middle and work outward
println(format_summary(sum_amounts(filter_valid_amounts(batch))));
```

The pipe operator `|>` turns this inside-out chain into a clean, top-to-bottom data flow:

```rust
batch
    |> filter_valid_amounts
    |> sum_amounts
    |> format_summary
    |> println;
```

### Desugaring Rules

The pipe operator is pure syntactic sugar with two simple rules:

1. **`x |> f`** desugars to **`f(x)`**
2. **`x |> f(a, b)`** desugars to **`f(x, a, b)`**

That means the piped value is always inserted as the **first argument** of the function on the right.

### Pipe with Extra Arguments

This works seamlessly with standard library functions like `std/str` and `std/slice`:

```rust
import std/str;

fn main() {
    let cleaned = "  Ada, Grace, Linus  "
        |> str::trim()
        |> str::to_lower()
        |> str::replace(" ", "");

    println(cleaned); // ada,grace,linus
}
```

!!! tip "Design your own functions for `|>`"
    By convention in Aqo, always put the primary data subject (the slice, string, struct, or map being transformed) as the **first parameter** of your functions. That way, they compose naturally in any `|>` pipeline.

---

Previous: **[3.2 Data Types](ch03-02-data-types.md)** · Next: **[3.4 Functions](ch03-04-functions.md)**
