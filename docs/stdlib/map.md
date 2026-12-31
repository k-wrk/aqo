# `std/map`

Copy-on-Write string-keyed dictionary `Map[string, V]` for `GROUP BY` aggregations, configuration tables, deduplication, and fast in-memory lookups.

```rust
import std/map;
```

## Quick Reference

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

---

## Creating and Updating (`#{ ... }`, `new`, `set`, `remove`, `merge`)

Create maps inline using the map literal syntax **`#{ "key": value }`** (or `map::new()` with a type annotation for an empty map):

```rust
let scores = #{
    "ada": 95,
    "grace": 98,
};

for name, score in scores {
    println("${name} => ${score}");
}
```

Because maps are Copy-on-Write, `map::set`, `map::remove`, and `map::merge` return an updated map without mutating earlier references:

```rust
let base: Map[string, int] = map::new();
let m1 = base |> map::set("a", 1) |> map::set("b", 2);
let m2 = m1 |> map::remove("a");
```

When merging two maps with `map::merge(left, right)`, keys from `right` override matching keys in `left`:

```rust
let config = map::merge(defaults, overrides);
```

## Safe Lookups (`get`, `get_or`, `has`)

- **`map::get(m, k)`** returns `Option[V]` — use when missing keys need distinct handling.
- **`map::get_or(m, k, default)`** returns `V` directly — ideal for counters and aggregations.
- **`map::has(m, k)`** checks membership as `bool`.

```rust
let count = map::get_or(totals, "south", 0);
totals = map::set(totals, "south", count + 1);
```

## Inspecting Entries (`len`, `keys`, `values`)

Iterate over all entries by looping over `map::keys(m)`:

```rust
for k in map::keys(scores) {
    let v = map::get_or(scores, k, 0);
    println("${k} => ${v}");
}
```

---

## Putting It Together

```rust
import std/map;

fn main() {
    let empty: Map[string, int] = map::new();
    let scores = empty
        |> map::set("ada", 95)
        |> map::set("grace", 98);

    match map::get(scores, "ada") {
        Some(score) => println("Ada: ${score}"),
        None => println("Ada not found"),
    }

    let guest = map::get_or(scores, "guest", 0);
    println("Guest: ${guest}");
    println("Entries: ${map::len(scores)}");
}
```
