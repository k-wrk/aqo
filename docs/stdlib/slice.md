# `std/slice`

Operações e transformações declarativas sobre `Slice[T]` (com semântica Copy-on-Write).

```rust
import std/slice;
```

## Funções

| Função | Assinatura | Descrição |
| --- | --- | --- |
| `slice::len` | `(Slice[T]) -> int` | Quantidade de elementos |
| `slice::is_empty` | `(Slice[T]) -> bool` | `true` se o slice estiver vazio |
| `slice::push` | `(Slice[T], T) -> Slice[T]` | Adiciona elemento ao final (COW) |
| `slice::set` | `(Slice[T], int, T) -> Slice[T]` | Atualiza índice (COW) |
| `slice::get` | `(Slice[T], int) -> T` | Lê elemento no índice |
| `slice::take` | `(Slice[T], int) -> Slice[T]` | Retorna os primeiros `n` elementos |
| `slice::skip` | `(Slice[T], int) -> Slice[T]` | Pula os primeiros `n` elementos |
| `slice::reverse` | `(Slice[T]) -> Slice[T]` | Inverte a ordem dos elementos |
| `slice::concat` | `(Slice[T], Slice[T]) -> Slice[T]` | Concatena dois slices |
| `slice::filter` | `(Slice[T], \|T\| -> bool) -> Slice[T]` | Filtra elementos que satisfazem o predicado |
| `slice::map` | `(Slice[T], \|T\| -> U) -> Slice[U]` | Transforma cada elemento |
| `slice::fold` | `(Slice[T], U, \|U, T\| -> U) -> U` | Reduz o slice a um único valor |
| `slice::flat_map` | `(Slice[T], \|T\| -> Slice[U]) -> Slice[U]` | Explode cada elemento em um slice e achata |
| `slice::find` | `(Slice[T], \|T\| -> bool) -> Option[T]` | Primeiro elemento que satisfaz o predicado |
| `slice::any` | `(Slice[T], \|T\| -> bool) -> bool` | `true` se algum elemento satisfaz |
| `slice::all` | `(Slice[T], \|T\| -> bool) -> bool` | `true` se todos os elementos satisfazem |
| `slice::count` | `(Slice[T], \|T\| -> bool) -> int` | Conta elementos que satisfazem |
| `slice::sum_by` | `(Slice[T], \|T\| -> int) -> int` | Soma um campo inteiro de cada elemento |
| `slice::chunk` | `(Slice[T], int) -> Slice[Slice[T]]` | Quebra o slice em micro-lotes de tamanho `n` |
| `slice::unique_by` | `(Slice[T], \|T\| -> string) -> Slice[T]` | Deduplica mantendo a primeira ocorrência da chave |
| `slice::group_by` | `(Slice[T], \|T\| -> string) -> Map[string, Slice[T]]` | Agrupa elementos por chave (`GROUP BY`) |
| `slice::count_by` | `(Slice[T], \|T\| -> string) -> Map[string, int]` | Conta ocorrências por chave |

## Exemplo

```rust
import std/slice;

fn main() {
    let total = [10, -5, 20, 30]
        |> slice::filter(|x| x > 0)
        |> slice::map(|x| x * 2)
        |> slice::fold(0, |acc, x| acc + x);

    println(int_to_string(total)); // 120
}
```
