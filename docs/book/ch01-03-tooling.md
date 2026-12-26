# 1.3 Tooling Overview

One of Aqo's goals is to ship a complete, cohesive developer experience out of the box. Everything you need to check, build, format, test, and edit Aqo code lives inside the single `aqo` binary.

## Core Commands

| Command | Purpose |
| --- | --- |
| `aqo run <file.aq>` | Compile and immediately execute a program |
| `aqo build <file.aq> -o <out>` | Compile to a standalone native executable |
| `aqo check <file.aq>` | Parse and type-check without generating a binary |
| `aqo test <file.aq>` | Compile and run all `test "..."` blocks in the file |
| `aqo fmt <file.aq>` | Format source code using the official style |
| `aqo lsp` | Start the JSON-RPC 2.0 Language Server over `stdio` |

## Fast Feedback with `aqo check`

When iterating on types, unions, or refactors, `aqo check` validates syntax and types without spending time linking a native binary:

```bash
aqo check pipeline.aq
```

## Consistent Style with `aqo fmt`

Instead of debating formatting rules in code reviews, run the official formatter:

```bash
aqo fmt pipeline.aq
```

## Built-in Testing with `aqo test`

Aqo has first-class `test` blocks built directly into the language — no external test runner required:

```rust
test "greeting works" {
    assert_eq(greet("Aqo"), "Hello from Aqo!");
}
```

Run tests with:

```bash
aqo test hello.aq
```

When you compile with `aqo build` or `aqo run`, `test` blocks are automatically stripped out so they never bloat your production binary. We will explore testing in depth in **[Chapter 11](ch11-01-writing-tests.md)**.

## Linking Native C Libraries

Need to link a system library such as SQLite or zlib for C FFI? Pass `-l` directly to `aqo build`:

```bash
aqo build app.aq -o app -l sqlite3
```

We will cover C FFI in detail in **[Chapter 13](ch13-01-extern-fn.md)**.

## Editor Support (`aqo lsp`)

`aqo lsp` provides live diagnostics in editors that support the Language Server Protocol (including a bundled Zed extension and Tree-sitter grammar in `editors/`). See **[Appendix C: Editor Setup & LSP](appendix-03-editors.md)** for setup instructions.

---

Previous: **[1.2 Hello, World!](ch01-02-hello-world.md)** · Next: **[Chapter 2: Programming a Sales ETL Pipeline](ch02-00-etl-project.md)**
