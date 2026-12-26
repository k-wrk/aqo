# 13.1 C FFI (`extern fn`)

When you need to call an existing C library — such as SQLite, DuckDB, zlib, or a custom native library — Aqo lets you declare external C functions directly using `extern fn`.

## Declaring and Calling `extern fn`

An `extern fn` declaration specifies the C symbol name, parameter types, and return type, ending with a semicolon `;`:

```rust
extern fn abs(x: int) -> int;
extern fn atoi(s: string) -> int;

fn main() {
    println("abs(-42) = ${abs(-42)}");
    println("atoi(\"2026\") = ${atoi(\"2026\")}");
}
```

## Automatic String Marshaling

Aqo automatically bridges `string` values across the C ABI boundary:

- **`string` parameters** are marshaled to null-terminated `const char *`.
- **`string` return values** are wrapped back into safe Aqo `string` values.

Numeric types (`int`, `float`, `bool`) map directly to their native 64-bit / C ABI equivalents.

## Linking External Libraries (`-l`)

Functions from the standard C library (`libc`, like `abs` and `atoi`) are linked automatically. For third-party or system libraries, pass `-l <library>` to `aqo build`:

```bash
aqo build app.aq -o app -l sqlite3
aqo build app.aq -o app -l z -l duckdb
```

!!! warning "Safety at the FFI boundary"
    The Aqo compiler cannot verify the implementation of a C function declared with `extern fn`. Always double-check that your parameter types and return type match the C header signature exactly, and wrap raw `extern fn` calls inside a small Aqo helper function that validates inputs and returns `Result[T, E]`.

---

Previous: **[12. Building a Production ETL CLI](ch12-00-cli-project.md)** · Next: **[14.1 Interactive Terminal UIs (`std/tui`)](ch14-01-tui-basics.md)**
