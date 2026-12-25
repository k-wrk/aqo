# Multi-Source Connectors

Aqo compiles heavy connectors on-demand via Cargo features in `runtime/aqo_rt`—you only pay compile time and binary size for the modules you actually `import`. Below are practical `.aq` recipes for connecting REST APIs, compressed batches, spreadsheets, Parquet, relational/document databases, and S3-compatible object storage.

## 1. REST API with `std/http` + `json::get_path` + `json::parse_array`

Fetch a JSON API response, extract a nested array with `json::get_path`, and iterate over each item:

```rust
import std/http;
import std/json;

fn main() -> Result[unit, string] {
    let body = http::get("https://api.example.com/v1/orders")?;

    let items_json = opt::unwrap_or(json::get_path(body, "data.items"), "[]");
    let items = json::parse_array(items_json)?;

    for item in items {
        let id = opt::unwrap_or(json::get_string(item, "id"), "unknown");
        let total = opt::unwrap_or(json::get_int(item, "total"), 0);
        println("${id}: ${total}");
    }
    return Ok(());
}
```

## 2. Compressed File Batches with `fs::glob` + `std/compress`

Discover `.gz` and `.zst` archives with `fs::glob`, decompress them in memory, and process each line:

```rust
import std/compress;
import std/fs;
import std/str;

fn main() -> Result[unit, string] {
    let gz_files = fs::glob("incoming/*.ndjson.gz")?;
    for file in gz_files {
        let content = compress::gzip_read(file)?;
        for line in str::split(content, "\n") {
            if str::len(str::trim(line)) > 0 {
                println("[gz] ${line}");
            }
        }
    }

    let zst_files = fs::glob("archive/*.ndjson.zst")?;
    for file in zst_files {
        let content = compress::zstd_read(file)?;
        println("[zst] ${file} (${str::len(content)} bytes)");
    }
    return Ok(());
}
```

## 3. Excel (`std/xlsx`) and Parquet (`std/parquet`) to NDJSON

Convert worksheets and analytical Parquet files directly into newline-delimited JSON:

```rust
import std/fs;
import std/parquet;
import std/xlsx;

fn main() -> Result[unit, string] {
    let xl_rows = xlsx::read_sheet_json("report.xlsx", "Sales")?;
    let xl_out = "";
    for row in xl_rows {
        xl_out = xl_out + row + "\n";
    }
    fs::write_string("sales_xlsx.ndjson", xl_out)?;

    let pq_rows = parquet::read_json("events.parquet")?;
    let pq_out = "";
    for row in pq_rows {
        pq_out = pq_out + row + "\n";
    }
    fs::write_string("events_parquet.ndjson", pq_out)?;

    return Ok(());
}
```

## 4. Postgres (`std/pg`), MySQL (`std/mysql`), MongoDB (`std/mongo`) & S3/R2/MinIO (`std/s3`)

Query relational or document stores and stage results to S3-compatible object storage:

```rust
import std/env;
import std/mongo;
import std/mysql;
import std/pg;
import std/s3;

fn main() -> Result[unit, string] {
    // PostgreSQL
    let pg_url = opt::unwrap_or(env::var("PG_URL"), "postgres://user:pass@localhost:5432/analytics");
    let pg_rows = pg::query_json(pg_url, "SELECT id, region, amount FROM sales LIMIT 100")?;

    // MySQL / MariaDB
    let mysql_url = opt::unwrap_or(env::var("MYSQL_URL"), "mysql://user:pass@localhost:3306/shop");
    let _ = mysql::exec(mysql_url, "CREATE TABLE IF NOT EXISTS sync_log (id INT, note VARCHAR(64))")?;

    // MongoDB
    let mongo_uri = opt::unwrap_or(env::var("MONGO_URI"), "mongodb://localhost:27017");
    for row in pg_rows {
        let _ = mongo::insert_json(mongo_uri, "etl", "sales_mirror", row)?;
    }

    // S3 / Cloudflare R2 / MinIO (pass "" as endpoint for standard AWS S3)
    let endpoint = opt::unwrap_or(env::var("S3_ENDPOINT"), "http://localhost:9000");
    let region = opt::unwrap_or(env::var("S3_REGION"), "us-east-1");
    let bucket = opt::unwrap_or(env::var("S3_BUCKET"), "etl-staging");
    let access_key = opt::unwrap_or(env::var("S3_ACCESS_KEY"), "");
    let secret_key = opt::unwrap_or(env::var("S3_SECRET_KEY"), "");

    let payload = "";
    for row in pg_rows {
        payload = payload + row + "\n";
    }
    s3::put_object(endpoint, region, bucket, "exports/sales.ndjson", payload, access_key, secret_key)?;

    return Ok(());
}
```
