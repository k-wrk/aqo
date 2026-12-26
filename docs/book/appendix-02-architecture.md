# Appendix B: Compiler Architecture

The Aqo seed compiler is written in Rust with **zero external dependencies** (`std` only) and is structured into clean, independent stages that compile `.aq` source files into Rust backed by the `runtime/aqo_rt` crate.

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

You can inspect the exact Rust code emitted for any Aqo program with `aqo emit-rs`:

```bash
aqo emit-rs examples/hello.aq
```

This is a great way to understand how Aqo's tagged unions, pattern matching, pipes, and Copy-on-Write types compile down to native code.

## The Rust Runtime (`runtime/aqo_rt`)

`runtime/aqo_rt` is a Rust library crate providing:

- **Reference-counted Copy-on-Write types** (`AqoString`, `AqoSlice<T>`, `AqoMap<V>`): backed by `Rc::make_mut`, mutating in-place when uniquely owned (`rc == 1`) and cloning transparently when shared (`rc > 1`).
- **Standard library implementations**: `std/str`, `std/slice`, `std/map`, `std/fs`, `std/io`, `std/env`, `std/path`, `std/csv` (via `csv`), `std/json` (via `serde_json`), `std/sqlite` (via bundled `rusqlite`), `std/pg`, `std/mysql`, `std/mongo`, `std/s3`, `std/http`, `std/compress`, `std/xlsx`, `std/parquet`, `std/runner`, `std/time`, `std/math`, `std/process`, and `std/tui`.
- **Fast incremental rebuilds**: `src/driver.rs` maintains a persistent `.aqo/target` Cargo cache so `aqo_rt` and its dependencies are compiled once and reused across builds.

---

Previous: **[Appendix A: Keywords & Operators](appendix-01-keywords.md)** · Next: **[Appendix C: Editor Setup & LSP](appendix-03-editors.md)**
