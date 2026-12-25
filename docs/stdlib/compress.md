# `std/compress`

Read and write Gzip (`.gz`) and Zstandard (`.zst`) compressed text files.

> **On-demand feature:** `std/compress` is compiled on-demand via the `compress` Cargo feature in `runtime/aqo_rt` only when imported.

```rust
import std/compress;
```

| Function | Signature | Description |
| --- | --- | --- |
| `compress::gzip_read` | `(string) -> Result[string, string]` | Decompress a `.gz` file at `path` and return its UTF-8 contents |
| `compress::gzip_write` | `(string, string) -> Result[unit, string]` | Compress `content` with Gzip and write to `path` |
| `compress::zstd_read` | `(string) -> Result[string, string]` | Decompress a `.zst` file at `path` and return its UTF-8 contents |
| `compress::zstd_write` | `(string, string) -> Result[unit, string]` | Compress `content` with Zstandard and write to `path` |

## Example

```rust
import std/compress;

fn main() -> Result[unit, string] {
    let payload = "id,amount\n1,100\n2,250\n";
    compress::gzip_write("sales.csv.gz", payload)?;
    let restored = compress::gzip_read("sales.csv.gz")?;
    println(restored);

    compress::zstd_write("sales.csv.zst", payload)?;
    let zst_restored = compress::zstd_read("sales.csv.zst")?;
    println(zst_restored);
    return Ok(());
}
```
