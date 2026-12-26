# 4.1 Immutability & Copy-on-Write

Every programming language makes a fundamental choice about how memory and data mutation work:

- **Garbage-collected languages** (Python, Go, Java) make sharing easy, but introduce stop-the-world GC pauses and higher memory footprints.
- **Manual / borrow-checked languages** (C, C++, Rust) give maximum control, but require explicit memory management or lifetime annotations.

Aqo chooses a third path tailored for **data pipelines and CLIs**: **immutable-by-default values backed by Reference Counting (RC) and Copy-on-Write (COW), with no Garbage Collector.**

## Value Semantics: No Accidental Aliasing

In Aqo, core heap-allocated types — `string`, `Slice[T]`, and `Map[string, V]` — behave with **value semantics**:

```rust
fn main() {
    let original = [10, 20, 30];
    let updated = slice_push(original, 40);

    println("original len: ${slice_len(original)}"); // 3
    println("updated len:  ${slice_len(updated)}");  // 4
}
```

Passing `original` to a function or deriving `updated` from it **never** silently mutates `original`. You can pass a slice or map into multiple pipeline branches and know with certainty that one branch cannot corrupt another.

## How Copy-on-Write (COW) Keeps This Fast

If values are immutable, doesn't every `slice_push` or `map::set` copy the entire collection?

**No!** Under the hood, Aqo's runtime (`aqo_rt`) tracks a **reference count** on heap buffers:

1. **Passing or copying a value** (`let b = a;`) is an $O(1)$ operation — it only increments the reference count without copying the underlying elements.
2. **Updating a value** (`slice_push(xs, item)` or `map::set(m, k, v)`):
   - If the buffer is **uniquely owned** (reference count == 1), the runtime can mutate the buffer **in place** without copying!
   - If the buffer is **shared** (reference count > 1), the runtime allocates a fresh copy before modifying it, leaving all other references untouched.

This gives you the safety of pure functional immutability with near-imperative performance in tight loops.

```rust
fn build_sequence(n: int) -> Slice[int] {
    let out: Slice[int] = [];
    let i = 0;
    while i < n {
        // Because `out` is uniquely owned and immediately rebound,
        // the runtime can append efficiently without quadratic copying.
        out = slice_push(out, i);
        i = i + 1;
    }
    return out;
}
```

## Why This Matters for ETL

In ETL pipelines, bugs from shared mutable state are notoriously hard to reproduce (e.g., a normalization helper mutating a row dictionary that was also logged to an audit table). With immutable values + COW:

- Every transformation step is a **pure function** `Input -> Output`.
- Debugging a pipeline means inspecting the value at any stage of `|>`.
- Memory is freed deterministically as soon as the last reference goes out of scope.

---

Previous: **[3.5 Control Flow](ch03-05-control-flow.md)** · Next: **[4.2 Performance Without a GC](ch04-02-no-gc-performance.md)**
