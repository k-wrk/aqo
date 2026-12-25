# `std/time`

Millisecond-resolution Unix timestamps and elapsed-time helpers for benchmarking and pipeline duration measurement.

```rust
import std/time;
```

| Function | Signature | Description |
| --- | --- | --- |
| `time::now_unix_ms` | `() -> int` | Current Unix timestamp in milliseconds |
| `time::elapsed_ms` | `(int) -> int` | Milliseconds elapsed since `start_ms` |

## Example

```rust
import std/time;
import std/slice;

fn main() {
    let start_ms = time::now_unix_ms();

    let total = [10, 20, 30, 40]
        |> slice::map(|n| n * 2)
        |> slice::sum_by(|n| n);

    let elapsed = time::elapsed_ms(start_ms);
    println("Total: " + int_to_string(total));
    println("Completed in " + int_to_string(elapsed) + "ms");
}
```
