# Arquitetura do Seed Compiler

O *seed compiler* do Aqo é escrito em Rust com **zero dependências externas** (`std` apenas) e dividido em estágios independentes, facilitando uma futura reescrita (*self-hosting*) do frontend em Aqo mantendo o runtime mínimo em C99.

## Pipeline de Compilação

```text
arquivo.aq
   │
   ▼
src/lexer.rs      → Tokens com Span (linha, coluna, byte offset)
   │
   ▼
src/parser.rs     → AST (recursive descent + desugaring de |>)
   │
   ▼
src/typeck.rs     → CheckedProgram (inferência local, match exaustivo, monomorfização)
   │
   ▼
src/codegen_c.rs  → Código C99 estrito e legível
   │
   ▼
src/driver.rs     → cc -std=c99 -O2 + runtime/aqo_rt.c → binário nativo
```

## Inspecionando o C99 Gerado

Você pode visualizar exatamente o C99 que o compilador gera para qualquer programa:

```bash
just emit-c examples/hello.aq
```

## Runtime C99 (`runtime/`)

- `runtime/aqo_rt.h` e `runtime/aqo_rt.c` fornecem:
  - `AqoString` com contagem de referências (`rc`).
  - `AqoSlice` genérico por `elem_size` com Copy-on-Write (`rc == 1` muta in-place; `rc > 1` clona).
  - Primitivas de I/O e conversão (`aqo_println`, `aqo_int_to_string`, etc.).
