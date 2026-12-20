# `std/path`

Manipulação de caminhos de arquivo.

```rust
import std/path;
```

## Funções

| Função | Assinatura | Descrição |
| --- | --- | --- |
| `path::join` | `(string, string) -> string` | Une dois segmentos de caminho |
| `path::basename` | `(string) -> string` | Nome do arquivo (ex.: `"dados.csv"`) |
| `path::dirname` | `(string) -> string` | Diretório pai |
| `path::extension` | `(string) -> string` | Extensão sem ponto (ex.: `"csv"`) |

## Exemplo

```rust
import std/path;

let full = path::join("/tmp/etl", "vendas.csv");
println(path::basename(full));  // vendas.csv
println(path::extension(full)); // csv
```
