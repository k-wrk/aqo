# `std/hash`

Deterministic hashing helpers (`SHA-256` and `FNV-1a`) for ETL row deduplication, idempotency keys, and content fingerprinting — zero external dependencies.

```rust
import std/hash;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `hash::sha256` | `(string) -> string` | Lowercase 64-character hex SHA-256 digest |
| `hash::fnv1a` | `(string) -> int` | Fast 64-bit FNV-1a non-cryptographic hash |

## Example

```rust
import std/hash;

fn main() {
    let key = hash::sha256("order:1042:south:300");
    println("Idempotency key: ${key}");
}
```
