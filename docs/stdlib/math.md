# `std/math`

Basic numeric utilities for `int` and `float`, including bounds clamping, min/max selection, and floating-point rounding.

```rust
import std/math;
```

| Function | Signature | Description |
| --- | --- | --- |
| `math::abs` | `(int) -> int` | Integer absolute value |
| `math::abs_f` | `(float) -> float` | Float absolute value |
| `math::min` | `(int, int) -> int` | Minimum of two integers |
| `math::max` | `(int, int) -> int` | Maximum of two integers |
| `math::clamp` | `(int, int, int) -> int` | Clamp `x` to `[lo, hi]` |
| `math::floor` | `(float) -> float` | Floor |
| `math::ceil` | `(float) -> float` | Ceiling |
| `math::round` | `(float) -> float` | Round to nearest integer |

## Example

```rust
import std/math;

fn main() {
    let clamped = math::clamp(120, 0, 100);
    let delta = math::abs(-15);
    let rounded = math::round(3.7);

    println("Clamped: " + int_to_string(clamped));
    println("Delta: " + int_to_string(delta));
    println("Rounded: " + float_to_string(rounded));
}
```
