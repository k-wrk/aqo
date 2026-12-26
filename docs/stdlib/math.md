# `std/math`

Numeric utilities for `int` and `float`, including absolute values, bounds clamping, min/max selection, and floating-point rounding.

```rust
import std/math;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `math::abs` | `(int) -> int` | Integer absolute value |
| `math::abs_f` | `(float) -> float` | Float absolute value |
| `math::min` | `(int, int) -> int` | Minimum of two integers |
| `math::max` | `(int, int) -> int` | Maximum of two integers |
| `math::clamp` | `(int, int, int) -> int` | Clamp `x` to `[lo, hi]` |
| `math::floor` | `(float) -> float` | Round down to largest integer float |
| `math::ceil` | `(float) -> float` | Round up to smallest integer float |
| `math::round` | `(float) -> float` | Round to nearest integer float |

---

## Bounds & Clamping (`min`, `max`, `clamp`, `abs`)

Use `math::clamp` to keep scores, percentages, or batch sizes within safe bounds:

```rust
let pct = math::clamp(raw_pct, 0, 100);
let batch_size = math::max(1, math::min(requested, 1000));
```

## Floating-Point Rounding (`floor`, `ceil`, `round`, `abs_f`)

```rust
let pages = math::ceil(105.0 / 20.0); // 6.0
let diff  = math::abs_f(-0.005);      // 0.005
```

---

## Putting It Together

```rust
import std/math;

fn main() {
    let clamped = math::clamp(120, 0, 100);
    let delta = math::abs(-15);
    let rounded = math::round(3.7);

    println("Clamped: ${clamped}");
    println("Delta:   ${delta}");
    println("Rounded: ${rounded}");
}
```
