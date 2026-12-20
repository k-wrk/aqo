# NDJSON em Streaming e Testes (`aqo test`)

Para arquivos grandes de logs ou NDJSON (um objeto JSON por linha), `fs::each_line` lê linha por linha em memória constante ($O(1)$), combinando com `std/json` e testes nativos via `aqo test`.

```rust
import std/fs;
import std/json;
import std/path;

test "soma streaming de arquivo NDJSON" {
    let tmp = path::join("/tmp", "events.jsonl");
    let _ = fs::write_lines(tmp, [
        "{\"region\":\"sul\",\"amount\":100}",
        "{\"region\":\"sul\",\"amount\":250}",
        "{\"region\":\"norte\",\"amount\":50}",
    ]);

    let sul_total = 0;
    let _ = fs::each_line(tmp, |line| {
        let region = json::get_string(line, "region") |> opt::unwrap_or("");
        if region == "sul" {
            let amt = json::get_int(line, "amount") |> opt::unwrap_or(0);
            sul_total = sul_total + amt;
        }
    });
    let _ = fs::remove(tmp);

    assert_eq(sul_total, 350);
}
```

Execute os testes diretamente pela CLI:

```bash
aqo test examples/ndjson_test.aq
```

```text
PASS string interpolation
PASS std/json extraction and stringify
PASS streaming fs::each_line on NDJSON
3 test(s) passed
```
