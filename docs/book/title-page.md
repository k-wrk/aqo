# The Aqo Programming Language

*v0.2.1 Alpha — Active Development*

Welcome to **The Aqo Programming Language**, the official book for learning Aqo from first principles to production ETL pipelines and fast native CLIs.

Aqo is designed around a simple premise: **data processing code should be as clear to read as a shell pipeline, as safe to maintain as a statically typed functional language, and as fast to run as a standalone native binary — with zero garbage collector and zero hidden magic.**

## Who This Book Is For

This book assumes you have written code in at least one programming language before (such as Python, Go, Rust, TypeScript, or SQL-heavy scripting), though you do not need prior experience with systems programming or functional languages.

If you build:

- **ETL & data pipelines** that parse CSV, JSON, Parquet, Excel, or database streams;
- **Fast native CLIs** that distribute as a single binary with instant startup;
- **Terminal dashboards and operational tools** using built-in TUI primitives;

then Aqo was built for your workflow.

## How to Use This Book

This book is meant to be read in sequence from Chapter 1 onward. Earlier chapters introduce foundational concepts that later chapters build upon:

- **Chapters 1–4** cover installation, your first real ETL pipeline, core language concepts, and Aqo's immutability + Copy-on-Write memory model.
- **Chapters 5–9** cover data modeling with `struct` and tagged `union`, exhaustive `match`, modules, collections (`Slice`, `string`, `Map`), and explicit error handling with `Result` and `Option`.
- **Chapters 10–14** cover functional pipelines and closures, built-in testing, building a production ETL CLI, C FFI interoperability, and interactive TUIs.
- **Appendices** provide a quick reference for keywords, operators, compiler internals, and editor setup.

You can also jump directly to the **[Standard Library Reference](../stdlib/prelude.md)** whenever you need details on a specific module like `std/csv`, `std/json`, `std/sqlite`, or `std/tui`.

---

Ready to begin? Start with the **[Introduction](ch00-00-introduction.md)**.
