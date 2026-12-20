# Funções

Em Aqo não existem classes, herança ou métodos virtuais. Toda a lógica de um programa é organizada em **funções explícitas** que recebem dados e retornam novos dados.

## Assinaturas e Retorno Explícitos

Toda função declara explicitamente o tipo de cada parâmetro e o tipo de retorno (quando não for `unit`), e **sempre usa `return` explícito** ao retornar um valor:

```rust
fn add(a: int, b: int) -> int {
    return a + b;
}

fn log_banner(title: string) {
    println("=== " + title + " ===");
}
```

- Funções com tipo de retorno diferente de `unit` **exigem `return expr;`** (sem retorno implícito).
- Em funções que retornam `unit`, `return;` sem valor encerra a execução antecipadamente.

## Ordem de Declaração e Recursão

O compilador faz uma passagem prévia registrando todas as assinaturas de funções, `struct`s e `union`s do arquivo. Isso significa que:

- Você pode declarar `main` no topo ou no final do arquivo, na ordem que achar mais legível.
- Funções podem chamar umas às outras livremente (incluindo recursão):

```rust
fn factorial(n: int) -> int {
    if n <= 1 {
        return 1;
    }
    return n * factorial(n - 1);
}
```

## Organizando Código sem Classes

Sem métodos acoplados a objetos, a convenção idiomática do Aqo é usar **nomes descritivos com prefixo de domínio** e colocar o dado principal como primeiro parâmetro para compor com `|>`:

```rust
fn row_is_valid(row: RawRow) -> bool {
    return row.amount > 0;
}

fn row_format(row: RawRow) -> string {
    return "#" + int_to_string(row.id) + " " + row.customer;
}
```

---

## Prelude Padrão

As funções abaixo estão sempre disponíveis sem necessidade de `import`:

### I/O
| Função | Assinatura | Descrição |
| --- | --- | --- |
| `println` | `(string) -> unit` | Escreve a string em `stdout` com quebra de linha |
| `print` | `(string) -> unit` | Escreve a string em `stdout` sem quebra de linha |

### Conversões e Strings
| Função | Assinatura | Descrição |
| --- | --- | --- |
| `int_to_string` | `(int) -> string` | Converte `int` para `string` |
| `float_to_string` | `(float) -> string` | Converte `float` para `string` |
| `bool_to_string` | `(bool) -> string` | Converte `bool` para `"true"` ou `"false"` |
| `str_concat` | `(string, string) -> string` | Concatena duas strings (mesmo efeito de `+`) |
| `str_len` | `(string) -> int` | Retorna o tamanho em bytes da string |

### Slices
| Função | Assinatura | Descrição |
| --- | --- | --- |
| `slice_len` | `(Slice[T]) -> int` | Quantidade de elementos no slice |
| `slice_push` | `(Slice[T], T) -> Slice[T]` | Retorna slice com novo elemento ao final (COW) |
| `slice_set` | `(Slice[T], int, T) -> Slice[T]` | Retorna slice com elemento atualizado no índice (COW) |
| `slice_get` | `(Slice[T], int) -> T` | Lê elemento no índice (mesmo efeito de `s[i]`) |

Próximo capítulo: **[Structs e Slices](structs-and-slices.md)**.
