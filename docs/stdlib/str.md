# `std/str`

Manipulação de strings UTF-8 imutáveis e parsing seguro de números.

```rust
import std/str;
```

## Funções

| Função | Assinatura | Descrição |
| --- | --- | --- |
| `str::len` | `(string) -> int` | Tamanho em bytes |
| `str::concat` | `(string, string) -> string` | Concatena duas strings |
| `str::trim` | `(string) -> string` | Remove espaços/quebras nas extremidades |
| `str::split` | `(string, string) -> Slice[string]` | Divide a string pelo separador |
| `str::join` | `(Slice[string], string) -> string` | Junta um slice de strings com separador |
| `str::contains` | `(string, string) -> bool` | Verifica se contém substring |
| `str::starts_with` | `(string, string) -> bool` | Verifica prefixo |
| `str::ends_with` | `(string, string) -> bool` | Verifica sufixo |
| `str::replace` | `(string, string, string) -> string` | Substitui todas as ocorrências |
| `str::to_lower` | `(string) -> string` | Converte ASCII para minúsculas |
| `str::to_upper` | `(string) -> string` | Converte ASCII para maiúsculas |
| `str::slice` | `(string, int, int) -> string` | Fatia a partir de `start` com tamanho `len` |
| `str::pad_left` | `(string, int, string) -> string` | Preenche à esquerda até `width` |
| `str::pad_right` | `(string, int, string) -> string` | Preenche à direita até `width` |
| `str::parse_int` | `(string) -> Result[int, string]` | Faz parse seguro para `int` |
| `str::parse_float` | `(string) -> Result[float, string]` | Faz parse seguro para `float` |

## Exemplo

```rust
import std/str;

fn main() {
    let cleaned = "  ana,beto,carla  " |> str::trim |> str::to_upper;
    let names = str::split(cleaned, ",");
    println(str::join(names, " | ")); // ANA | BETO | CARLA
}
```
