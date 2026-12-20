# Seed Compiler Architecture

The Aqo seed compiler is written in Rust with **zero external dependencies** (`std` only) and structured into independent stages, paving the way for future self-hosting of the frontend in Aqo while keeping the minimal C99 runtime.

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
src/codegen_c.rs  → Clean, strict C99 code
   │
   ▼
src/driver.rs     → cc -std=c99 -O2 + runtime/aqo_rt.c → native binary
```

## Inspecting Generated C99

You can inspect the exact C99 emitted for any program:

```bash
aqo emit-c examples/hello.aq
```

## C99 Runtime (`runtime/`)

- `runtime/aqo_rt.h` and `runtime/aqo_rt.c` provide:
  - Reference-counted `AqoString`, `AqoSlice`, and `AqoMap` with Copy-on-Write (`rc == 1` mutates in-place; `rc > 1` clones).
  - Standard library primitives (`std/str`, `std/slice`, `std/map`, `std/fs`, `std/io`, `std/env`, `std/path`, `std/csv`, `std/json`, `std/time`, `std/math`, `std/process`, `std/tui`).
