# `std/json`

Extração leve de campos de objetos JSON (ideal para logs e arquivos NDJSON) e escape seguro de strings JSON.

```rust
import std/json;
```

## Funções

| Função | Assinatura | Descrição |
| --- | --- | --- |
| `json::is_valid` | `(string) -> bool` | Verifica formato básico de JSON (`{...}`, `[...]`, `"..."`) |
| `json::get_string` | `(string, string) -> Option[string]` | Extrai campo string pela chave |
| `json::get_int` | `(string, string) -> Option[int]` | Extrai campo inteiro pela chave |
| `json::get_float` | `(string, string) -> Option[float]` | Extrai campo float pela chave |
| `json::get_bool` | `(string, string) -> Option[bool]` | Extrai campo booleano pela chave |
| `json::stringify_string` | `(string) -> string` | Escapa e envolve a string em aspas JSON |

## Exemplo

```rust
import std/json;

fn main() {
    let raw = "{\"region\":\"sul\",\"amount\":300,\"active\":true}";
    let region = json::get_string(raw, "region") |> opt::unwrap_or("desconhecida");
    let amount = json::get_int(raw, "amount") |> opt::unwrap_or(0);
    println("${region}: ${amount}");
}
```
