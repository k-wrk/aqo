# NDJSON Streaming & Native Tests

Process large NDJSON files in constant $O(1)$ memory with `fs::each_line` and `std/json`, and verify logic with built-in `aqo test` blocks:

```rust
import std/fs;
import std/json;
import std/path;

test "stream NDJSON sum" {
    let tmp = path::join("/tmp", "events.jsonl");
    let _ = fs::write_lines(tmp, [
        "{\"region\":\"south\",\"amount\":100}",
        "{\"region\":\"south\",\"amount\":250}",
        "{\"region\":\"north\",\"amount\":50}",
    ]);

    let south_total = 0;
    let _ = fs::each_line(tmp, |line| {
        let region = json::get_string(line, "region") |> opt::unwrap_or("");
        if region == "south" {
            let amt = json::get_int(line, "amount") |> opt::unwrap_or(0);
            south_total = south_total + amt;
        }
    });
    let _ = fs::remove(tmp);

    assert_eq(south_total, 350);
}
```

```bash
aqo test examples/ndjson_test.aq
```
