# `std/runner`

Runtime helpers for safe ETL execution: `--dry-run` mode, `--sample <N>` limiting, `--headless` automation, Dead Letter Queue (DLQ) logging, secret redaction, and `.env` auto-loading.

```rust
import std/runner;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `runner::is_dry_run` | `() -> bool` | `true` when `AQO_DRY_RUN=1` (or `--dry-run`) is active |
| `runner::is_headless` | `() -> bool` | `true` when `AQO_HEADLESS=1` (or `--headless`) is active |
| `runner::sample_limit` | `() -> Option[int]` | `Some(n)` when `--sample <n>` / `AQO_SAMPLE=<n>` is set |
| `runner::dlq_path` | `() -> string` | Configured DLQ path (`AQO_DLQ_PATH`, default `"rejected.ndjson"`) |
| `runner::dlq_write` | `(string) -> Result[unit, string]` | Append a rejected record line to the DLQ (no-op in dry-run) |
| `runner::mask_secret` | `(string) -> string` | Mask a secret value for safe logging |
| `runner::retry` | `(int, int, \|\| Result[T, E]) -> Result[T, E]` | Retry a fallible closure with exponential backoff (`attempts`, `backoff_ms`) |

---

## CLI Runner Flags

`aqo run <file.aq>` supports built-in flags for safe ETL execution:

| Flag | Environment Variable | Description |
| --- | --- | --- |
| `--dry-run` | `AQO_DRY_RUN=1` | Skip side effects and DLQ writes |
| `--sample <N>` | `AQO_SAMPLE=<N>` | Limit the number of records processed |
| `--headless` | `AQO_HEADLESS=1` | Disable interactive TUI prompts/rendering |
| `--json` | — | Emit a compact JSON execution report to stdout |
| `--dlq <path>` | `AQO_DLQ_PATH=<path>` | Override the Dead Letter Queue output path |

## `.env` Auto-Loading & `aqo init`

Before executing a script, `aqo run` automatically loads `.env` from the working directory without overwriting existing environment variables. Scaffold a new pipeline wired with `std/runner` using:

```bash
aqo init pipeline.aq
aqo run pipeline.aq --dry-run --sample 10
```

---

## Putting It Together

```rust
import std/runner;
import std/env;

fn main() -> Result[unit, string] {
    let api_key = opt::unwrap_or(env::var("API_KEY"), "sk_live_1234567890");
    println("Using key: ${runner::mask_secret(api_key)}");

    if runner::is_dry_run() {
        println("Dry-run active: skipping writes");
    } else {
        let _ = runner::dlq_write("{\"row\":42,\"reason\":\"invalid amount\"}")?;
    }
    return Ok(());
}
```
