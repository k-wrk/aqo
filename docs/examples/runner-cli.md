# Runner CLI & Dry-Run

Use `aqo init` and `std/runner` to build safe, scriptable ETL CLIs with `--dry-run`, `--sample`, `--headless`, `--json` reports, Dead Letter Queue (DLQ) logging, secret redaction, and automatic `.env` loading.

## 1. Scaffold a Pipeline

Generate a ready-to-run ETL template wired with `std/runner`:

```bash
aqo init pipeline.aq
```

## 2. Automatic `.env` Loading & Secret Redaction

Before executing a script, `aqo run` automatically loads a local `.env` file (if present in the working directory) without overwriting variables already set in the environment:

```dotenv
API_TOKEN=sk_live_9876543210abcdef
AQO_DLQ_PATH=rejected.ndjson
```

Use `runner::mask_secret` whenever printing credentials or connection strings in diagnostics.

## 3. Runner-Aware Pipeline (`runner_demo.aq`)

```rust
import std/env;
import std/fs;
import std/json;
import std/runner;
import std/slice;

union Validation {
    Valid { id: string, amount: int },
    Invalid { raw: string, reason: string },
}

fn validate_record(raw: string) -> Validation {
    if !json::is_valid(raw) {
        return Validation::Invalid { raw: raw, reason: "malformed json" };
    }
    let id_opt = json::get_string(raw, "id");
    if !opt::is_some(id_opt) {
        return Validation::Invalid { raw: raw, reason: "missing id" };
    }
    let amt_opt = json::get_int(raw, "amount");
    if !opt::is_some(amt_opt) {
        return Validation::Invalid { raw: raw, reason: "missing amount" };
    }
    let id = opt::unwrap_or(id_opt, "");
    let amount = opt::unwrap_or(amt_opt, 0);
    if amount <= 0 {
        return Validation::Invalid { raw: raw, reason: "amount must be positive" };
    }
    return Validation::Valid { id: id, amount: amount };
}

fn main() {
    let token = opt::unwrap_or(env::var("API_TOKEN"), "");
    if !runner::is_headless() && str_len(token) > 0 {
        println("Using token: ${runner::mask_secret(token)}");
    }

    let records = [
        "{\"id\":\"tx-100\",\"amount\":250}",
        "{\"id\":\"tx-101\",\"amount\":-10}",
        "{\"id\":\"tx-102\",\"amount\":500}",
        "{bad json",
    ];

    let batch = match runner::sample_limit() {
        Some(n) => slice::take(records, n),
        None => records,
    };

    let valid_total = 0;
    let valid_count = 0;
    let invalid_count = 0;

    for raw in batch {
        match validate_record(raw) {
            Validation::Valid { id, amount } => {
                valid_count = valid_count + 1;
                valid_total = valid_total + amount;
                if !runner::is_headless() {
                    if runner::is_dry_run() {
                        println("[dry-run] would load ${id} (${amount})");
                    } else {
                        println("[load] ${id} (${amount})");
                    }
                }
            },
            Validation::Invalid { raw, reason } => {
                invalid_count = invalid_count + 1;
                match runner::dlq_write(raw) {
                    Ok(_) => {},
                    Err(e) => { eprintln("dlq error: ${e}"); },
                }
                if !runner::is_headless() {
                    println("[dlq] ${reason}");
                }
            },
        }
    }

    if !runner::is_headless() {
        println("processed=${slice::len(batch)} valid=${valid_count} invalid=${invalid_count} total=${valid_total} dlq=${runner::dlq_path()}");
    }
}
```

## 4. Dry-Run, Sampling & JSON Report Output

Run the pipeline in safe preview mode—limiting input to 2 records, suppressing interactive output, and emitting a machine-readable JSON execution report:

```bash
aqo run examples/runner_demo.aq --dry-run --sample 2 --headless --json
```

Sample JSON report output:

```json
{
  "file": "examples/runner_demo.aq",
  "status": "ok",
  "exit_code": 0,
  "duration_ms": 14,
  "dry_run": true,
  "sample": 2,
  "headless": true,
  "dlq_path": "rejected.ndjson"
}
```

> **Note:** In `--dry-run` mode, `runner::dlq_write` skips writing to disk so you can safely test transformations against production data before running a full load.
