# Prelude

Built-in types, printing helpers, conversions, assertions, and `Option`/`Result` utilities always available in every Aqo file without an `import`.

## Built-in Types

- `Option[T]` (`Some(v)` / `None`)
- `Result[T, E]` (`Ok(v)` / `Err(e)`)
- `Slice[T]` (COW dynamic slice)
- `Map[string, V]` (COW dictionary)

## Functions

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
| `opt::unwrap_or` | `(Option[T], T) -> T` | Unwrap `Some` or return default |
| `opt::is_some` | `(Option[T]) -> bool` | `true` if `Some` |
| `res::unwrap_or` | `(Result[T, E], T) -> T` | Unwrap `Ok` or return default |
| `res::is_ok` | `(Result[T, E]) -> bool` | `true` if `Ok` |

## Example

```rust
fn divide(a: int, b: int) -> Result[int, string] {
    if b == 0 {
        return Err("division by zero");
    }
    return Ok(a / b);
}

fn main() {
    let maybe_port: Option[int] = None;
    let port = opt::unwrap_or(maybe_port, 8080);
    println("Listening on port " + int_to_string(port));

    let outcome = divide(42, 6);
    println("Success: " + bool_to_string(res::is_ok(outcome)));

    match outcome {
        Ok(value) => println("Result: " + int_to_string(value)),
        Err(msg) => eprintln("Error: " + msg),
    }
}
```
