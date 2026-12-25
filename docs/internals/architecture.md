# Seed Compiler Architecture

The Aqo seed compiler is written in Rust with **zero external dependencies** (`std` only) and structured into independent stages, compiling Aqo programs to Rust backed by the `runtime/aqo_rt` crate.

## Compilation Pipeline

```text
file.aq
   │
   ▼
src/lexer.rs      → Tokens with Span (line, column, byte offset)
   │
   ▼
src/parser.rs     → AST (recursive descent + |> and ${...} desugaring)
   │
   ▼
src/typeck.rs     → CheckedProgram (local inference, exhaustive match, monomorphization)
   │
   ▼
src/codegen_rs.rs → Clean Rust code
   │
   ▼
src/driver.rs     → cargo build (persistent .aqo/target incremental cache) + runtime/aqo_rt → native binary
```

## Inspecting Generated Rust

You can inspect the exact Rust code emitted for any program:

```bash
aqo emit-rs examples/hello.aq
```

## Rust Runtime (`runtime/aqo_rt`)

- `runtime/aqo_rt` is a Rust library crate providing:
  - Reference-counted `AqoString`, `AqoSlice<T>`, and `AqoMap<V>` with Copy-on-Write (`Rc::make_mut` mutates in-place when unique and clones when shared).
  - Standard library primitives (`std/str`, `std/slice`, `std/map`, `std/fs`, `std/io`, `std/env`, `std/path`, `std/csv` via `csv`, `std/json` via `serde_json`, `std/sqlite` via bundled `rusqlite`, `std/time`, `std/math`, `std/process`, `std/tui`).
  - Fast rebuilds via a persistent `.aqo/target` incremental Cargo cache so `aqo_rt` and its dependencies are compiled once.
