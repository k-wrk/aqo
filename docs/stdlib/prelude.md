# Prelude

O **Prelude** contém os tipos e funções que estão sempre disponíveis em qualquer arquivo `.aq`, sem precisar de `import`.

## Tipos Integrados

- `Option[T]` — `Some(valor)` ou `None`
- `Result[T, E]` — `Ok(valor)` ou `Err(erro)`
- `Slice[T]` — coleção dinâmica tipada com Copy-on-Write
- `Map[string, V]` — dicionário tipado com Copy-on-Write

## Funções

| Função | Assinatura | Descrição |
| --- | --- | --- |
| `println` | `(string) -> unit` | Escreve linha em `stdout` |
| `print` | `(string) -> unit` | Escreve em `stdout` sem quebra de linha |
| `eprintln` | `(string) -> unit` | Escreve linha em `stderr` |
| `int_to_string` | `(int) -> string` | Converte `int` para `string` |
| `float_to_string` | `(float) -> string` | Converte `float` para `string` |
| `bool_to_string` | `(bool) -> string` | Converte `bool` para `"true"` ou `"false"` |
| `assert` | `(bool) -> unit` | Falha o teste se a condição for `false` |
| `assert_eq` | `(T, T) -> unit` | Falha o teste se `a != b` |

## Helpers de `Option` e `Result`

| Função | Assinatura | Descrição |
| --- | --- | --- |
| `opt::unwrap_or` | `(Option[T], T) -> T` | Retorna o valor ou o padrão se `None` |
| `opt::is_some` | `(Option[T]) -> bool` | `true` se for `Some` |
| `res::unwrap_or` | `(Result[T, E], T) -> T` | Retorna o valor `Ok` ou o padrão se `Err` |
| `res::is_ok` | `(Result[T, E]) -> bool` | `true` se for `Ok` |

## Exemplo

```rust
fn main() {
    println("Total: " + int_to_string(42));
    eprintln("Aviso: usando valor padrão");
}
```
