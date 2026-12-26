# Introduction

Welcome to Aqo! Before we write our first line of code, let's talk about **why Aqo exists** and the design principles that shape every feature you will learn in this book.

## The Gap Aqo Fills

Teams building data pipelines and operational CLIs usually face an uncomfortable trade-off:

- **Scripting languages** (like Python) are quick to write, but suffer from runtime type errors, slow startup, dependency/virtualenv headaches, and high memory overhead when processing large datasets.
- **Systems languages** (like C, C++, or Rust) produce fast standalone binaries, but often demand complex memory management, lifetime annotations, or verbose boilerplate for everyday data transformations.

Aqo sits deliberately in the middle: **a minimalist, explicit, functional-core language that compiles to a single native binary with no Garbage Collector.**

## Five Core Principles

As you read this book, you will see five principles repeated everywhere in Aqo:

### 1. Explicit Over Implicit
Function signatures always declare their parameter types and return types, and returning a value always uses an explicit `return` statement. There are no implicit numeric coercions (you cannot silently mix `int` and `float`) and no "truthiness" rules (`if` and `while` strictly require a `bool`).

Type inference exists where it reduces noise without hurting readability — in local `let` bindings.

### 2. No `null`, No Exceptions
Null pointer crashes and uncaught exceptions are among the most common failures in data pipelines. Aqo has neither. Instead:

- Optional values are represented by `Option[T]` (`Some(value)` or `None`).
- Fallible operations return `Result[T, E]` (`Ok(value)` or `Err(error)`).
- Domain states are modeled with tagged `union` types and checked exhaustively by `match`.

If you add a new variant to a `union`, the compiler immediately points out every `match` expression in your codebase that needs to handle it.

### 3. Data Flows Top-to-Bottom
Data in Aqo is immutable by default and transforms cleanly through the pipe operator (`|>`):

```rust
import std/slice;

let south_total = sales
    |> slice::filter(|s| s.region == "south")
    |> slice::sum_by(|s| s.amount);
```

Instead of reading deeply nested function calls inside-out, you read pipelines in the exact order data moves.

### 4. Single Native Binary, No GC
Aqo compiles to native code with deterministic Reference Counting and Copy-on-Write (COW) for `string`, `Slice[T]`, and `Map[string, V]`. You get predictable latency, low memory overhead, and a single executable you can copy to any server or container.

### 5. Batteries Included for ETL & CLIs
The standard library ships with `std/csv`, `std/json`, `std/parquet`, `std/xlsx`, `std/sqlite`, `std/pg`, `std/mysql`, `std/mongo`, `std/s3`, `std/http`, `std/runner`, and `std/tui`, alongside built-in `test` blocks, `aqo fmt`, and `aqo lsp`.

---

Next: **[Chapter 1: Installation](ch01-01-installation.md)**.
