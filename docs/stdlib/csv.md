# `std/csv`

Parsing e formatação de linhas CSV/TSV com suporte a campos entre aspas e escapes `""`.

```rust
import std/csv;
```

## Funções

| Função | Assinatura | Descrição |
| --- | --- | --- |
| `csv::parse_line` | `(string, string) -> Slice[string]` | Faz parse de uma linha respeitando aspas |
| `csv::format_row` | `(Slice[string], string) -> string` | Formata colunas em linha CSV com escape automático |

## Exemplo

```rust
import std/csv;

let cols = csv::parse_line("1,\"Ana, Silva\",450", ",");
println(cols[1]); // Ana, Silva

let line = csv::format_row(["1", "Ana, Silva", "450"], ",");
println(line);    // 1,"Ana, Silva",450
```
