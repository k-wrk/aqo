# FFI com C (`extern fn`)

Aqo permite chamar funções de bibliotecas C diretamente usando declarações `extern fn`, sem camadas de abstração pesadas.

## Declarando Funções Externas

```rust
extern fn abs(x: int) -> int;
extern fn atoi(s: string) -> int;

fn main() {
    println("abs(-42) = ${abs(-42)}");
    println("atoi(\"2026\") = ${atoi(\"2026\")}");
}
```

- Parâmetros `string` são convertidos automaticamente para `const char *`.
- Retornos `string` são encapsulados automaticamente em `string` do Aqo.

## Linkando Bibliotecas Externas (`-l`)

Para linkar bibliotecas C instaladas no sistema (como SQLite, DuckDB ou zlib), passe `-l <nome>` no `aqo build`:

```bash
aqo build meu_app.aq -o meu_app -l sqlite3
```
