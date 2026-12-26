# 12. Building a Production ETL CLI

In this chapter, we bring everything you have learned together — CLI arguments, file I/O, CSV parsing, error propagation with `?`, functional pipelines, and automated tests — to build a standalone native CLI tool: **`csvsum`**.

## What `csvsum` Does

`csvsum` reads a CSV file of sales records (`id,region,amount`), filters rows matching a requested region, sums the valid amounts, reports any malformed rows to stderr, and prints the total.

Usage:

```bash
./csvsum sales.csv south
```

## Step 1: Parsing Arguments and Handling Errors

Create `csvsum.aq`. We use `std/env` to read command-line arguments, `std/fs` to read the file, `std/str` to split lines and parse integers, and `std/csv` to parse each CSV row:

```rust
import std/env;
import std/fs;
import std/str;
import std/csv;

struct Summary {
    region: string,
    matched: int,
    total: int,
    errors: int,
}

fn process_csv(content: string, target_region: string) -> Summary {
    let lines = str::split(content, "\n");
    let matched = 0;
    let total = 0;
    let errors = 0;
    let i = 0;

    for line in lines {
        let trimmed = str::trim(line);
        // Skip header row (i == 0) and blank lines
        if i == 0 || trimmed == "" {
            i = i + 1;
        } else {
            let cols = csv::parse_line(trimmed, ",");
            if slice_len(cols) < 3 {
                errors = errors + 1;
            } else {
                let region = str::to_lower(str::trim(cols[1]));
                if region == target_region {
                    match str::parse_int(str::trim(cols[2])) {
                        Ok(amt) => {
                            total = total + amt;
                            matched = matched + 1;
                        },
                        Err(_) => {
                            errors = errors + 1;
                        },
                    }
                }
            }
            i = i + 1;
        }
    }

    return Summary {
        region: target_region,
        matched: matched,
        total: total,
        errors: errors,
    };
}

fn run(path: string, region: string) -> Result[Summary, string] {
    let content = fs::read_to_string(path)?;
    return Ok(process_csv(content, str::to_lower(region)));
}

fn main() {
    let args = env::args();
    if slice_len(args) < 3 {
        eprintln("Usage: csvsum <file.csv> <region>");
        return;
    }

    let path = args[1];
    let region = args[2];

    match run(path, region) {
        Ok(s) => {
            println("Region:  ${s.region}");
            println("Matched: ${s.matched} rows");
            println("Total:   ${s.total}");
            if s.errors > 0 {
                eprintln("Warning: ${s.errors} malformed row(s) skipped");
            }
        },
        Err(msg) => {
            eprintln("Fatal error: ${msg}");
        },
    }
}
```

## Step 2: Adding Unit Tests

Because `process_csv` is a pure function taking `string` -> `Summary`, we can test it without touching the filesystem:

```rust
test "process_csv aggregates target region and counts bad rows" {
    let sample = "id,region,amount\n1,south,150\n2,north,999\n3,south,300\n4,south,bad\n";
    let res = process_csv(sample, "south");
    assert_eq(res.matched, 2);
    assert_eq(res.total, 450);
    assert_eq(res.errors, 1);
}
```

## Step 3: Test and Build a Standalone Binary

```bash
aqo test csvsum.aq
aqo build csvsum.aq -o csvsum
```

You now have a fast, dependency-free native CLI! For production ETL CLIs with built-in `--dry-run`, structured logging, and step orchestration, also check out **[`std/runner`](../stdlib/runner.md)**.

---

Previous: **[11.1 Writing Automated Tests](ch11-01-writing-tests.md)** · Next: **[13.1 C FFI (`extern fn`)](ch13-01-extern-fn.md)**
