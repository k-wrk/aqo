# 3.2 Data Types

Every value in Aqo has a single, known type at compile time. Aqo keeps its primitive type system intentionally small and predictable so you never have to guess about integer widths or hidden conversions.

## Primitive Types Overview

| Type | Representation | Examples |
| --- | --- | --- |
| `int` | 64-bit signed integer | `0`, `42`, `-10`, `1_000_000` |
| `float` | 64-bit IEEE 754 floating-point | `3.14`, `-0.5`, `100.0` |
| `bool` | Boolean (`true` or `false`) | `true`, `false` |
| `string` | Immutable UTF-8 text (RC + COW) | `"hello"`, `"line 1\nline 2"` |
| `unit` / `void` | Absence of a value | default return type of functions without `->` |

## Integers (`int`)

All integers in Aqo are **64-bit signed** (`int`). You can use underscores `_` as visual separators in large numbers to make them easier to read:

```rust
let rows_processed = 1_500_000;
let delta = -250;
let zero = 0;
```

## Floating-Point Numbers (`float`)

Floating-point numbers are always **64-bit IEEE 754** (`float`):

```rust
let tax_rate = 0.085;
let temperature = -12.4;
let exact_hundred = 100.0;
```

### No Implicit Numeric Coercion

Aqo **never** implicitly converts between `int` and `float`. Mixing them in arithmetic or comparisons is a compile-time error:

```rust
let price = 100;       // int
let rate = 0.15;       // float
// let tax = price * rate; // Compile error!
```

Convert explicitly using prelude helpers like `int_to_float` or `float_to_int`:

```rust
let price = 100;
let rate = 0.15;
let tax = int_to_float(price) * rate; // 15.0
```

!!! tip "Why no implicit coercion?"
    In financial and ETL pipelines, silent precision loss or unexpected float promotion causes subtle bugs that are painful to track down. Explicit conversions make every numeric boundary visible in code review.

## Booleans (`bool`)

A `bool` has only two possible values: `true` and `false`.

Aqo has **no truthiness**: `0`, `""`, and `[]` are **never** treated as `false` in `if` or `while` conditions. Always write explicit comparisons:

```rust
let count = 0;

// if count { ... }       // Compile error: condition must be bool
if count > 0 {
    println("Has items");
}
```

## Strings (`string`) & Interpolation

Strings in Aqo are immutable UTF-8 sequences backed by Reference Counting and Copy-on-Write.

### Escape Sequences

Standard escape sequences are supported inside string literals:

| Escape | Meaning |
| --- | --- |
| `\n` | Newline |
| `\r` | Carriage return |
| `\t` | Tab |
| `\"` | Double quote |
| `\\` | Backslash |
| `\0` | Null byte |

### String Interpolation (`${expr}`)

You can embed `int`, `float`, `bool`, and `string` expressions directly inside double-quoted strings using `${...}`:

```rust
let region = "south";
let total = 450;
let ok = true;
let msg = "Region ${region}: total = ${total}, valid = ${ok}";
println(msg); // Region south: total = 450, valid = true
```

Interpolation is often cleaner and easier to read than chaining `+` concatenations with `int_to_string(...)`.

## The `unit` Type

Functions that perform side effects (like printing or writing a file) and don't return a meaningful value omit the `-> ReturnType` annotation; their return type is `unit`.

```rust
fn log_info(msg: string) {
    println("[INFO] ${msg}");
}
```

---

Previous: **[3.1 Variables & Type Inference](ch03-01-variables.md)** · Next: **[3.3 Operators & Pipe](ch03-03-operators-and-pipe.md)**
