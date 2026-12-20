# `std/time`

Millisecond timestamps and pipeline duration measurement.

```rust
import std/time;
```

| Function | Signature | Description |
| --- | --- | --- |
| `time::now_unix_ms` | `() -> int` | Current Unix timestamp in milliseconds |
| `time::elapsed_ms` | `(int) -> int` | Milliseconds elapsed since `start_ms` |
