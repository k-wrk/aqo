# `std/map`

Copy-on-Write dictionary `Map[string, V]` for aggregations and lookups.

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
