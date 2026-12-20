# C FFI (`extern fn`)

Aqo can call C library functions directly using `extern fn` declarations.

```rust
extern fn abs(x: int) -> int;
extern fn atoi(s: string) -> int;

fn main() {
    println("abs(-42) = ${abs(-42)}");
    println("atoi(\"2026\") = ${atoi(\"2026\")}");
}
```

- `string` arguments are automatically marshaled to `const char *`.
- `string` return values are automatically wrapped as Aqo `string`.

## Linking External Libraries (`-l`)

Pass `-l <lib>` to `aqo build` to link system C libraries (e.g. SQLite, DuckDB, zlib):

```bash
aqo build app.aq -o app -l sqlite3
```

Next: explore the **[Standard Library](../stdlib/prelude.md)**.
