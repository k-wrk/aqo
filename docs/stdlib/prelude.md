# Prelude

The **Prelude** is automatically imported into every Aqo file. It provides Aqo's built-in generic types, printing helpers, primitive-to-string conversions, test assertions, and `Option`/`Result` utilities without requiring an `import` statement.

## Built-in Types

- **`Option[T]`** (`Some(v)` / `None`) — Represents an optional value, replacing `null`.
- **`Result[T, E]`** (`Ok(v)` / `Err(e)`) — Represents a recoverable success or failure.
- **`Slice[T]`** — Dynamically sized, Copy-on-Write array.
- **`Map[string, V]`** — Copy-on-Write string-keyed dictionary.

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `println` | `(string) -> unit` | Print line to `stdout` |
| `print` | `(string) -> unit` | Print to `stdout` without newline |
| `eprintln` | `(string) -> unit` | Print line to `stderr` |
| `int_to_string` | `(int) -> string` | Convert `int` to `string` |
| `float_to_string` | `(float) -> string` | Convert `float` to `string` |
| `bool_to_string` | `(bool) -> string` | Convert `bool` to `"true"` / `"false"` |
| `assert` | `(bool) -> unit` | Fail test if condition is `false` |
| `assert_eq` | `(T, T) -> unit` | Fail test if `a != b` |
| `option::unwrap_or` | `(Option[T], T) -> T` | Unwrap `Some` or return default |
| `option::is_some` | `(Option[T]) -> bool` | `true` if `Some` |
| `option::map` | `(Option[T], \|T\| -> U) -> Option[U]` | Transform `Some` value, preserving `None` |
| `result::unwrap_or` | `(Result[T, E], T) -> T` | Unwrap `Ok` or return default |
| `result::is_ok` | `(Result[T, E]) -> bool` | `true` if `Ok` |
| `result::map` | `(Result[T, E], \|T\| -> U) -> Result[U, E]` | Transform `Ok` value, preserving `Err` |
| `result::map_err` | `(Result[T, E], \|E\| -> F) -> Result[T, F]` | Transform `Err` value, preserving `Ok` |

---

## Printing (`println`, `print`, `eprintln`)

Use `println` for standard output, `print` when you want to stay on the same line (such as prompts), and `eprintln` for diagnostics and errors so they don't pollute `stdout` pipelines.

```rust
println("Pipeline started");
print("Progress: ");
println("100%");
eprintln("Warning: 2 rows skipped");
```

## Explicit Conversions (`int_to_string`, `float_to_string`, `bool_to_string`)

Because Aqo never performs implicit string coercion with `+`, use these helpers (or `"${expr}"` interpolation) to convert primitives to text:

```rust
let n = 42;
let rate = 0.75;
let ok = true;

println("n=" + int_to_string(n) + ", rate=" + float_to_string(rate) + ", ok=" + bool_to_string(ok));
```

## Assertions (`assert`, `assert_eq`)

Used inside `test "..."` blocks (and runtime invariants) to verify expected values:

```rust
test "assertions" {
    assert(2 + 2 == 4);
    assert_eq("aqo", "aqo");
}
```

## `Option` & `Result` Helpers (`option::*`, `result::*`)

When you want a concise fallback or transformation without writing a full `match` block (short aliases `opt::*` and `res::*` are also supported):

```rust
let maybe_port: Option[int] = None;
let port = option::unwrap_or(maybe_port, 8080); // 8080
let has_port = option::is_some(maybe_port);     // false
```

```rust
let parsed: Result[int, string] = Err("invalid");
let safe_val = result::unwrap_or(parsed, 0); // 0
let succeeded = result::is_ok(parsed);       // false
```

---

## Putting It Together

```rust
fn divide(a: int, b: int) -> Result[int, string] {
    if b == 0 {
        return Err("division by zero");
    }
    return Ok(a / b);
}

fn main() {
    let maybe_port: Option[int] = None;
    let port = option::unwrap_or(maybe_port, 8080);
    println("Listening on port " + int_to_string(port));

    let outcome = divide(42, 6);
    println("Success: " + bool_to_string(result::is_ok(outcome)));

    match outcome {
        Ok(value) => println("Result: " + int_to_string(value)),
        Err(msg) => eprintln("Error: " + msg),
    }
}
```
