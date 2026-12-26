# `std/base64`

Standard RFC-4648 Base64 encoding and decoding for HTTP `Basic Auth` headers, webhook payloads, and token handling.

```rust
import std/base64;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `base64::encode` | `(string) -> string` | Encode UTF-8 string to Base64 |
| `base64::decode` | `(string) -> Result[string, string]` | Decode Base64 string back to UTF-8 |

## Example

```rust
import std/base64;

fn main() -> Result[unit, string] {
    let token = base64::encode("user:secret");
    let restored = base64::decode(token)?;
    println("Encoded: ${token}, Restored: ${restored}");
    return Ok(());
}
```
