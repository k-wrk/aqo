# `std/id`

Unique identifier generators for databases, distributed ETL batches, and audit logs: **ULID** (26-char Crockford Base32, lexicographically sortable by millisecond timestamp) and **UUIDv4**.

```rust
import std/id;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `id::ulid` | `() -> string` | Generate a 26-char time-sortable ULID |
| `id::uuid_v4` | `() -> string` | Generate a 36-char random UUIDv4 |

## Example

```rust
import std/id;

fn main() {
    println("ULID:   ${id::ulid()}");
    println("UUIDv4: ${id::uuid_v4()}");
}
```
