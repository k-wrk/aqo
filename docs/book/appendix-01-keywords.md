# Appendix A: Keywords & Operators

This appendix is a quick reference for Aqo's reserved keywords, built-in types, and operators.

## Keywords

| Keyword | Purpose |
| --- | --- |
| `fn` | Declare a function |
| `extern` | Declare an external C FFI function (`extern fn`) |
| `return` | Return a value from a function |
| `let` | Declare a local variable binding |
| `struct` | Define a product data type with named fields |
| `union` | Define a tagged union (sum type) |
| `match` | Exhaustive pattern matching expression |
| `if` / `else` | Conditional branching |
| `for` / `in` | Iterate over a `Slice[T]` |
| `while` | Condition-based loop |
| `import` | Import a `std/...` or local `./...` module |
| `test` | Define a built-in unit test block |
| `true` / `false` | Boolean literals |

## Built-in Types & Prelude Constructors

| Identifier | Kind |
| --- | --- |
| `int`, `float`, `bool`, `string`, `unit` | Primitive types |
| `Slice[T]` | Copy-on-Write dynamic array |
| `Map[string, V]` | Copy-on-Write string-keyed dictionary |
| `Option[T]` (`Some(v)`, `None`) | Optional value union |
| `Result[T, E]` (`Ok(v)`, `Err(e)`) | Recoverable error union |

## Operators

| Category | Operators |
| --- | --- |
| Arithmetic | `+`, `-`, `*`, `/`, `%` (`int` only) |
| Comparison | `==`, `!=`, `<`, `<=`, `>`, `>=` |
| Logical | `&&`, `||`, `!` |
| Pipeline | `|>` |
| Error propagation | `?` |
| Struct update | `..base` |
| String interpolation | `"${expr}"` |
| Closure / Lambda | `|params| expr` |

---

Previous: **[14.1 Interactive Terminal UIs](ch14-01-tui-basics.md)** · Next: **[Appendix B: Compiler Architecture](appendix-02-architecture.md)**
