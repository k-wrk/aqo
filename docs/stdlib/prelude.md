# Prelude

Built-in types and functions always available without `import`.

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
