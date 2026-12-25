# `std/runner`

Runtime helpers for ETL pipelines, safe execution modes, Dead Letter Queue (DLQ) logging, and secret redaction—paired with built-in `aqo run` flags and `.env` loading.

```rust
import std/runner;
```

| Function | Signature | Description |
| --- | --- | --- |
| `runner::is_dry_run` | `() -> bool` | Returns `true` when `AQO_DRY_RUN=1` (or `--dry-run`) is active |
| `runner::is_headless` | `() -> bool` | Returns `true` when `AQO_HEADLESS=1` (or `--headless`) is active |
| `runner::sample_limit` | `() -> Option[int]` | Returns `Some(n)` when `AQO_SAMPLE=<n>` (or `--sample <n>`) is set, else `None` |
| `runner::dlq_path` | `() -> string` | Returns the configured DLQ path (`AQO_DLQ_PATH`, default `"rejected.ndjson"`) |
| `runner::dlq_write` | `(string) -> Result[unit, string]` | Append a rejected record line to the DLQ file (skipped in dry-run mode) |
| `runner::mask_secret` | `(string) -> string` | Mask a secret value for safe logging and diagnostics |

## CLI Runner Flags

`aqo run <file.aq>` supports built-in flags for safe ETL execution and automation:

| Flag | Environment Variable | Description |
| --- | --- | --- |
| `--dry-run` | `AQO_DRY_RUN=1` | Skip side effects and DLQ writes |
| `--sample <N>` | `AQO_SAMPLE=<N>` | Limit the number of records processed |
| `--headless` | `AQO_HEADLESS=1` | Disable interactive TUI prompts/rendering |
| `--json` | — | Emit a compact JSON execution report to stdout |
| `--dlq <path>` | `AQO_DLQ_PATH=<path>` | Override the Dead Letter Queue output path (default: `rejected.ndjson`) |

## `.env` Auto-Loading

Before executing a script, `aqo run` automatically loads a local `.env` file (if present in the working directory) into the process environment without overwriting already-set environment variables.

## Scaffolding with `aqo init`

Create a ready-to-run ETL template wired with `std/runner` conventions:

```bash
aqo init pipeline.aq
aqo run pipeline.aq --dry-run --sample 10
```
