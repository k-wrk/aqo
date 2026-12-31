# `std/time`

Millisecond-resolution Unix timestamps and elapsed-time helpers for benchmarking, SLA tracking, and ETL stage duration measurement.

```rust
import std/time;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `time::now_unix_ms` | `() -> int` | Current Unix timestamp in milliseconds |
| `time::elapsed_ms` | `(int) -> int` | Milliseconds elapsed since `start_ms` |
| `time::now_iso` | `() -> string` | Current UTC timestamp in ISO-8601 (`YYYY-MM-DDTHH:MM:SSZ`) |
| `time::parse_iso` | `(string) -> Result[int, string]` | Parse ISO-8601 date/timestamp to Unix milliseconds |
| `time::format_unix` | `(int, string) -> string` | Format Unix ms using `%Y`, `%m`, `%d`, `%H`, `%M`, `%S` |
| `time::sleep_ms` | `(int) -> unit` | Pause the current thread for `ms` milliseconds |

---

## Measuring Stage Latency

Capture `time::now_unix_ms()` before a pipeline stage and call `time::elapsed_ms(start_ms)` afterward:

```rust
let start = time::now_unix_ms();
// ... run ETL stage ...
let ms = time::elapsed_ms(start);
println("Stage finished in ${ms}ms");
```

---

## Putting It Together

```rust
import std/time;
import std/slice;

fn main() {
    let start_ms = time::now_unix_ms();

    let total = [10, 20, 30, 40]
        |> slice::map(|n| n * 2)
        |> slice::sum_by(|n| n);

    let elapsed = time::elapsed_ms(start_ms);
    println("Total: ${total}");
    println("Completed in ${elapsed}ms");
}
```
