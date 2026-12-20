# Basic Types

In this chapter we explore Aqo's primitive types, local variable declarations with `let`, string interpolation, and why Aqo avoids implicit coercions.

## Primitive Types

| Type | Description | Examples |
| --- | --- | --- |
| `int` | 64-bit signed integer | `0`, `42`, `-10`, `1_000_000` |
| `float` | 64-bit IEEE 754 floating-point | `3.14`, `-0.5`, `100.0` |
| `bool` | Boolean value | `true`, `false` |
| `string` | Immutable UTF-8 text (RC + COW) | `"hello"`, `"line 1\nline 2"` |
| `unit` / `void` | Absence of a value | default return type of functions without `->` |

## Integers (`int`) and Floats (`float`)

Integers are always 64-bit signed (`int`). Underscores `_` may be used as visual separators:

```rust
let rows_processed = 1_500_000;
let delta = -250;
let tax_rate = 0.085;
```

Aqo **does not** implicitly coerce between `int` and `float`. Mixing them in arithmetic is a compile-time error.

## Booleans (`bool`)

A `bool` is strictly `true` or `false`. Aqo has **no truthiness**: `0`, `""`, or `[]` are never treated as `false` in `if` or `while`.

## Strings & Interpolation

Strings support standard escape sequences (`\n`, `\r`, `\t`, `\"`, `\\`, `\0`) and **interpolation (`"${expr}"`)** for `int`, `float`, `bool`, and `string`:

```rust
let region = "south";
let total = 450;
let msg = "Region ${region}: total = ${total}";
println(msg); // Region south: total = 450
```

## Local Variables with `let`

`let` infers types locally. Explicit annotations are required only when the right-hand side has no type information:

```rust
let count = 10;                       // inferred: int
let ids: Slice[int] = [];             // empty slice requires annotation
let missing: Option[string] = None;   // None requires annotation
let totals: Map[string, int] = map::new();
```

Next: **[Operators & Pipe](basic-operators.md)**.
