# `std/toml`

Typed TOML deserialization and serialization for configuration files (`aqo.toml`, pipeline configs, credentials). Works with any Aqo `struct` or `union`.

```rust
import std/toml;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `toml::decode` | `(string) -> Result[T, string]` | Deserialize TOML string into a typed `struct` (annotate target type) |
| `toml::encode` | `(T) -> Result[string, string]` | Serialize any `struct` to pretty-printed TOML |

## Example

```rust
import std/fs;
import std/toml;

struct Config {
    name: string,
    port: int,
    debug: bool,
}

fn main() -> Result[unit, string] {
    let raw = fs::read_to_string("config.toml")?;
    let parsed: Result[Config, string] = toml::decode(raw);
    let cfg = parsed?;
    println("${cfg.name} on port ${cfg.port}");
    return Ok(());
}
```
