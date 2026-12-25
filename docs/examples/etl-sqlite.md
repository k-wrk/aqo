# ETL with SQLite & DLQ

An end-to-end NDJSON ETL pipeline that validates incoming records with a tagged `union` and exhaustive `match`, persists valid rows into SQLite via parameterized `std/sqlite` queries, and writes rejected lines to a `rejected.ndjson` dead-letter file.

```rust
import std/fs;
import std/json;
import std/path;
import std/sqlite;
import std/str;

struct Record {
    id: string,
    region: string,
    amount: int,
}

union Validation {
    Valid(Record),
    Invalid(string),
}

struct EtlSummary {
    valid_count: int,
    rejected_count: int,
    total_amount: int,
}

fn validate_line(line: string) -> Validation {
    if !json::is_valid(line) {
        return Validation::Invalid("malformed JSON");
    }

    let id = match json::get_string(line, "id") {
        Some(v) => v,
        None => "",
    };
    if str_len(id) == 0 {
        return Validation::Invalid("missing or empty id");
    }

    let region = match json::get_string(line, "region") {
        Some(v) => v,
        None => "",
    };
    if str_len(region) == 0 {
        return Validation::Invalid("missing or empty region");
    }

    let amount = match json::get_int(line, "amount") {
        Some(v) => v,
        None => -1,
    };
    if amount <= 0 {
        return Validation::Invalid("amount must be positive");
    }

    return Validation::Valid(Record {
        id: id,
        region: region,
        amount: amount,
    });
}

fn run_etl(lines: Slice[string], db_path: string, rejected_path: string) -> EtlSummary {
    let _ = fs::remove(db_path);
    let _ = fs::remove(rejected_path);

    let _ = sqlite::exec(
        db_path,
        "CREATE TABLE IF NOT EXISTS sales (id TEXT PRIMARY KEY, region TEXT NOT NULL, amount INTEGER NOT NULL);"
    );

    let valid_count = 0;
    let rejected_count = 0;
    let rejected_buf = "";

    for line in lines {
        match validate_line(line) {
            Validation::Valid(rec) => {
                let params: Slice[string] = [rec.id, rec.region, int_to_string(rec.amount)];
                let _ = sqlite::exec_params(
                    db_path,
                    "INSERT INTO sales (id, region, amount) VALUES (?1, ?2, ?3);",
                    params
                );
                valid_count = valid_count + 1;
            },
            Validation::Invalid(reason) => {
                let entry = "{\"reason\":" + json::stringify_string(reason) + ",\"raw\":" + json::stringify_string(line) + "}\n";
                rejected_buf = rejected_buf + entry;
                rejected_count = rejected_count + 1;
            },
        }
    }

    let _ = fs::write_string(rejected_path, rejected_buf);

    let empty_params: Slice[string] = [];
    let total_amount = match sqlite::query_scalar(db_path, "SELECT COALESCE(SUM(amount), 0) FROM sales;", empty_params) {
        Ok(opt) => match opt {
            Some(s) => match str::parse_int(s) {
                Ok(n) => n,
                Err(_) => 0,
            },
            None => 0,
        },
        Err(_) => 0,
    };

    return EtlSummary {
        valid_count: valid_count,
        rejected_count: rejected_count,
        total_amount: total_amount,
    };
}

fn sample_batch() -> Slice[string] {
    return [
        "{\"id\":\"ord-1\",\"region\":\"sul\",\"amount\":150}",
        "{\"id\":\"ord-2\",\"region\":\"norte\",\"amount\":320}",
        "{\"id\":\"ord-3\",\"region\":\"sul\",\"amount\":-50}",
        "not-valid-json",
        "{\"id\":\"\",\"region\":\"leste\",\"amount\":90}",
        "{\"id\":\"ord-4\",\"region\":\"oeste\",\"amount\":230}",
    ];
}

fn main() {
    let db_path = path::join("/tmp", "aqo_etl_sqlite_main.db");
    let rejected_path = path::join("/tmp", "aqo_etl_sqlite_rejected.ndjson");

    let summary = run_etl(sample_batch(), db_path, rejected_path);
    println("ETL complete: valid=${summary.valid_count}, rejected=${summary.rejected_count}, total_amount=${summary.total_amount}");

    let empty_params: Slice[string] = [];
    match sqlite::query_json(db_path, "SELECT id, region, amount FROM sales ORDER BY id;", empty_params) {
        Ok(rows) => {
            println("SQLite rows (${slice_len(rows)}):");
            for row in rows {
                println("  ${row}");
            }
        },
        Err(err) => {
            println("SQLite query error: ${err}");
        },
    }

    let _ = fs::remove(db_path);
    let _ = fs::remove(rejected_path);
}

test "etl_sqlite persists valid records and writes rejected.ndjson" {
    let db_path = path::join("/tmp", "aqo_etl_sqlite_test.db");
    let rejected_path = path::join("/tmp", "aqo_etl_sqlite_test_rejected.ndjson");

    let summary = run_etl(sample_batch(), db_path, rejected_path);
    assert_eq(summary.valid_count, 3);
    assert_eq(summary.rejected_count, 3);
    assert_eq(summary.total_amount, 700);

    let _ = fs::remove(db_path);
    let _ = fs::remove(rejected_path);
}
```

## Running, Testing, and Building

Run the pipeline directly:

```bash
aqo run examples/etl_sqlite.aq
```

Run the embedded `test` blocks:

```bash
aqo test examples/etl_sqlite.aq
```

Compile a standalone native release binary:

```bash
aqo build --release examples/etl_sqlite.aq -o etl_sqlite
./etl_sqlite
```
