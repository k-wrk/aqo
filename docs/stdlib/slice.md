# `std/slice`

Copy-on-Write slice operations and declarative ETL transformations.

```rust
import std/slice;
```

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
| `slice::filter` | `(Slice[T], \|T\| -> bool) -> Slice[T]` | Keep matching elements |
| `slice::map` | `(Slice[T], \|T\| -> U) -> Slice[U]` | Transform each element |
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
