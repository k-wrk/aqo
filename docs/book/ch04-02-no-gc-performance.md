# 4.2 Performance Without a GC

Because Aqo compiles directly to native machine code (via its C99/Rust codegen backend) with no garbage collector, your programs start in milliseconds and have predictable memory usage.

Here are practical guidelines to get the best performance out of Aqo in large-scale data pipelines.

## 1. Stream Large Files Instead of Loading Everything Into RAM

If you are processing a 20 GB CSV or NDJSON log file, don't load the whole file into a single `string` or `Slice[T]`. Use Aqo's $O(1)$-memory streaming APIs in `std/fs` and `std/csv` to process one line or record at a time.

```rust
// Conceptual streaming pattern:
// Read one line -> parse -> validate -> emit to sink or DLQ
```

We will build a full streaming CLI pipeline in **[Chapter 12](ch12-00-cli-project.md)**.

## 2. Keep Accumulators Uniquely Owned

When building up a `Slice[T]` or `Map[string, V]` inside a loop, rebind the variable directly (`out = slice_push(out, item)`) rather than keeping extra aliases to intermediate versions in scope. That allows Copy-on-Write to reuse the existing allocation in place.

## 3. Filter Early in Your Pipelines

In a `|>` chain, place `slice::filter` steps **before** expensive `slice::map` or string-formatting steps so you don't waste CPU cycles transforming rows that will be discarded:

```rust
import std/slice;

// Good: filter first, then transform
let report = records
    |> slice::filter(|r| r.status == "active")
    |> slice::map(|r| format_record(r));
```

## 4. Prefer `int` and `float` Over Repeated String Parsing

Parse raw text fields into typed `struct` fields (`int`, `float`, `bool`) once at the edge of your pipeline (during the Extract/Validate stage). Downstream Transform and Aggregate stages can then operate on native 64-bit numbers with zero parsing overhead.

---

Previous: **[4.1 Immutability & Copy-on-Write](ch04-01-immutability-and-cow.md)** · Next: **[5.1 Defining Structs](ch05-01-defining-structs.md)**
