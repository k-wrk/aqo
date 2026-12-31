# `std/slice`

Copy-on-Write slice operations and declarative ETL transformations (`filter`, `map`, `fold`, `group_by`, and aggregations) designed to compose cleanly with the `|>` pipe operator and closures (`|x| expr`).

```rust
import std/slice;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `slice::len` | `(Slice[T]) -> int` | Number of elements |
| `slice::is_empty` | `(Slice[T]) -> bool` | `true` if empty |
| `slice::push` | `(Slice[T], T) -> Slice[T]` | Append element (COW) |
| `slice::set` | `(Slice[T], int, T) -> Slice[T]` | Update index (COW) |
| `slice::get` | `(Slice[T], int) -> T` | Bounds-checked read |
| `slice::take` | `(Slice[T], int) -> Slice[T]` | First `n` elements |
| `slice::skip` | `(Slice[T], int) -> Slice[T]` | Skip first `n` elements |
| `slice::reverse` | `(Slice[T]) -> Slice[T]` | Reverse order |
| `slice::concat` | `(Slice[T], Slice[T]) -> Slice[T]` | Concatenate two slices |
| `slice::chunk` | `(Slice[T], int) -> Slice[Slice[T]]` | Split into chunks of size `n` |
| `slice::filter` | `(Slice[T], [workers: int], \|T\| -> bool) -> Slice[T]` | Keep matching elements (parallel when `workers: N` is set) |
| `slice::map` | `(Slice[T], [workers: int], \|T\| -> U) -> Slice[U]` | Transform each element (parallel when `workers: N` is set, preserves order) |
| `slice::each` | `(Slice[T], [workers: int], \|T\| -> _) -> unit` | Run a side-effect for each element (parallel when `workers: N` is set) |
| `slice::map_parallel` | `(Slice[T], \|T\| -> U) -> Slice[U]` | Parallel map spawning one thread per element (prefer `slice::map(workers: N, ...)` for bounded concurrency) |
| `slice::fold` | `(Slice[T], U, \|U, T\| -> U) -> U` | Reduce to single value |
| `slice::flat_map` | `(Slice[T], \|T\| -> Slice[U]) -> Slice[U]` | Map and flatten |
| `slice::find` | `(Slice[T], \|T\| -> bool) -> Option[T]` | First matching element |
| `slice::any` | `(Slice[T], \|T\| -> bool) -> bool` | Any element matches |
| `slice::all` | `(Slice[T], \|T\| -> bool) -> bool` | All elements match |
| `slice::count` | `(Slice[T], \|T\| -> bool) -> int` | Count matching elements |
| `slice::sum_by` | `(Slice[T], \|T\| -> int) -> int` | Sum integer key |
| `slice::unique_by` | `(Slice[T], \|T\| -> string) -> Slice[T]` | Deduplicate by key |
| `slice::group_by` | `(Slice[T], \|T\| -> string) -> Map[string, Slice[T]]` | Group by key (`GROUP BY`) |
| `slice::count_by` | `(Slice[T], \|T\| -> string) -> Map[string, int]` | Frequency count by key |
| `slice::sort_by` | `(Slice[T], \|T\| -> int) -> Slice[T]` | Sort ascending by integer key |
| `slice::sort_desc_by` | `(Slice[T], \|T\| -> int) -> Slice[T]` | Sort descending by integer key (Top-N) |
| `slice::min_by` | `(Slice[T], \|T\| -> int) -> Option[T]` | Element with minimum integer key |
| `slice::max_by` | `(Slice[T], \|T\| -> int) -> Option[T]` | Element with maximum integer key |
| `slice::avg_by` | `(Slice[T], \|T\| -> int) -> float` | Average of integer key (`0.0` if empty) |
| `slice::sliding` | `(Slice[T], int) -> Slice[Slice[T]]` | Sliding windows of length `n` |
| `slice::range` | `(int, int) -> Slice[int]` | Integer range `[start, end)` |
| `slice::partition` | `(Slice[T], \|T\| -> bool) -> (Slice[T], Slice[T])` | Split into `(matching, non_matching)` in one pass |
| `slice::zip` | `(Slice[T], Slice[U]) -> Slice[(T, U)]` | Pair elements from two slices into tuples |

---

## Core Inspection & Copy-on-Write Updates

- **`slice::len(xs)`** / **`slice::is_empty(xs)`** inspect size.
- **`slice::push(xs, val)`** appends `val` and returns a new slice.
- **`slice::set(xs, idx, val)`** returns a new slice with index `idx` updated.
- **`slice::get(xs, idx)`** reads element `idx` with bounds checking.

```rust
let xs = [10, 20, 30];
let ys = xs |> slice::push(40) |> slice::set(0, 99);
// ys == [99, 20, 30, 40], xs is unchanged
```

## Slicing, Batching & Reordering

- **`slice::take(xs, n)`** / **`slice::skip(xs, n)`** paginate or drop headers.
- **`slice::chunk(xs, size)`** splits a slice into batches of `size` — ideal for bulk DB inserts or API pagination.
- **`slice::concat(a, b)`** and **`slice::reverse(xs)`** combine or invert order.

```rust
let batches = records |> slice::skip(1) |> slice::chunk(100);
```

## Functional Combinators (`filter`, `map`, `each`, `fold`, `flat_map`)

Transform collections declaratively without manual index loops:

```rust
let total = [1, 2, 3, 4, 5, 6]
    |> slice::filter(|n| n % 2 == 0)
    |> slice::map(|n| n * 10)
    |> slice::fold(0, |acc, n| acc + n); // 120
```

Pass `workers: N` (before or after the lambda) to `slice::map`, `slice::filter`, or `slice::each` for bounded multi-threaded execution using native OS threads while preserving output order:

```rust
let summaries = docs |> slice::map(workers: 4, |doc| {
    ai::chat(model: "gpt-4o-mini", prompt: doc)
});

servers |> slice::each(workers: 8, |host| {
    let _ = ssh::exec(host, "systemctl reload app");
});
```

## Predicates & Lookups (`find`, `any`, `all`, `count`)

- **`slice::find(xs, pred)`** returns `Option[T]` (`Some(first)` or `None`).
- **`slice::any(xs, pred)`** / **`slice::all(xs, pred)`** return `bool`.
- **`slice::count(xs, pred)`** returns the number of matching items.

```rust
let has_negative = amounts |> slice::any(|a| a < 0);
let valid_count  = amounts |> slice::count(|a| a > 0);
```

## ETL Aggregations (`sum_by`, `unique_by`, `group_by`, `count_by`)

Built specifically for SQL-like analytics in pure Aqo:

- **`slice::sum_by(xs, |x| x.amount)`** sums an `int` projection.
- **`slice::unique_by(xs, |x| x.id)`** deduplicates preserving first occurrence.
- **`slice::group_by(xs, |x| x.region)`** returns `Map[string, Slice[T]]`.
- **`slice::count_by(xs, |x| x.region)`** returns `Map[string, int]`.

```rust
let by_region = sales |> slice::group_by(|s| s.region);
let counts    = sales |> slice::count_by(|s| s.region);
```

---

## Putting It Together

```rust
import std/slice;

fn main() {
    let numbers = [1, 2, 3, 4, 5, 6];

    let doubled_evens = numbers
        |> slice::filter(|n| n % 2 == 0)
        |> slice::map(|n| n * 2);

    let total = slice::sum_by(doubled_evens, |n| n);
    println("Sum of doubled evens: ${total}");

    match slice::find(doubled_evens, |n| n > 5) {
        Some(v) => println("First > 5: ${v}"),
        None => println("None found"),
    }
}
```
