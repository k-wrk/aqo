# `std/map`

Copy-on-Write string-keyed dictionary `Map[string, V]` for aggregations, configuration tables, and fast in-memory lookups.

```rust
import std/map;
```

| Function | Signature | Description |
| --- | --- | --- |
| `map::new` | `() -> Map[string, V]` | Create empty map (annotate type) |
| `map::set` | `(Map[string, V], string, V) -> Map[string, V]` | Insert or update key (COW) |
| `map::get` | `(Map[string, V], string) -> Option[V]` | Look up key |
| `map::get_or` | `(Map[string, V], string, V) -> V` | Look up key or return default |
| `map::has` | `(Map[string, V], string) -> bool` | Check key existence |
| `map::remove` | `(Map[string, V], string) -> Map[string, V]` | Remove key (COW) |
| `map::len` | `(Map[string, V]) -> int` | Number of entries |
| `map::keys` | `(Map[string, V]) -> Slice[string]` | All keys |
| `map::values` | `(Map[string, V]) -> Slice[V]` | All values |
| `map::merge` | `(Map[string, V], Map[string, V]) -> Map[string, V]` | Merge two maps |

## Example

```rust
import std/map;

fn main() {
    let empty: Map[string, int] = map::new();
    let scores = empty
        |> map::set("ada", 95)
        |> map::set("grace", 98);

    match map::get(scores, "ada") {
        Some(score) => println("Ada: " + int_to_string(score)),
        None => println("Ada not found"),
    }

    let guest = map::get_or(scores, "guest", 0);
    println("Guest: " + int_to_string(guest));
    println("Entries: " + int_to_string(map::len(scores)));
}
```
