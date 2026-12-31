# `std/yaml`

Typed YAML deserialization and serialization for infrastructure, CI/CD, and ETL pipeline configuration files. Works with any Aqo `struct` or `union`.

```rust
import std/yaml;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `yaml::decode` | `(string) -> Result[T, string]` | Deserialize YAML string into a typed `struct` (annotate target type) |
| `yaml::encode` | `(T) -> Result[string, string]` | Serialize any `struct` to YAML |

## Example

```rust
import std/fs;
import std/yaml;

struct PipelineConfig {
    name: string,
    batch_size: int,
}

fn main() -> Result[unit, string] {
    let raw = fs::read_to_string("pipeline.yaml")?;
    let parsed: Result[PipelineConfig, string] = yaml::decode(raw);
    let cfg = parsed?;
    println("${cfg.name} (batch=${cfg.batch_size})");
    return Ok(());
}
```
