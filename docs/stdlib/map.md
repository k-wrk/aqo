# `std/map`

Dicionário tipado `Map[string, V]` com semântica Copy-on-Write — ideal para `GROUP BY`, contagens e *lookups* em memória.

```rust
import std/map;
```

## Funções

| Função | Assinatura | Descrição |
| --- | --- | --- |
| `map::new` | `() -> Map[string, V]` | Cria um mapa vazio (requer anotação de tipo) |
| `map::set` | `(Map[string, V], string, V) -> Map[string, V]` | Insere ou atualiza chave (COW) |
| `map::get` | `(Map[string, V], string) -> Option[V]` | Busca valor pela chave |
| `map::get_or` | `(Map[string, V], string, V) -> V` | Busca valor ou retorna `default` |
| `map::has` | `(Map[string, V], string) -> bool` | Verifica se a chave existe |
| `map::remove` | `(Map[string, V], string) -> Map[string, V]` | Remove chave (COW) |
| `map::len` | `(Map[string, V]) -> int` | Quantidade de entradas |
| `map::keys` | `(Map[string, V]) -> Slice[string]` | Lista todas as chaves |
| `map::values` | `(Map[string, V]) -> Slice[V]` | Lista todos os valores |
| `map::merge` | `(Map[string, V], Map[string, V]) -> Map[string, V]` | Combina dois mapas |

## Exemplo

```rust
import std/map;

fn main() {
    let totals: Map[string, int] = map::new();
    totals = map::set(totals, "sul", 300);
    totals = map::set(totals, "norte", 150);

    match map::get(totals, "sul") {
        Some(v) => println("Sul: " + int_to_string(v)),
        None => println("Sem dados"),
    }
}
```
