# Structs e Slices

Para modelar registros estruturados e lotes de dados em memória, Aqo combina **`struct`** (registros tipados imutáveis) com **`Slice[T]`** (coleções dinâmicas com Copy-on-Write).

## Structs

Uma `struct` define um registro com campos fixos e tipados:

```rust
struct RawRow {
    id: int,
    customer: string,
    amount: int,
}
```

### Construção e Acesso a Campos

Na inicialização, todos os campos devem ser informados pelo nome:

```rust
fn main() {
    let row = RawRow {
        id: 1,
        customer: "Ana",
        amount: 150,
    };

    println(row.customer);
    println(int_to_string(row.amount));
}
```

### Imutabilidade e Atualização Funcional (`..base`)

Campos de `struct` não são mutados diretamente (`row.amount = 200` não existe). Para criar uma cópia alterando apenas alguns campos, use a sintaxe `..base`:

```rust
fn apply_discount(row: RawRow, discount: int) -> RawRow {
    RawRow {
        amount: row.amount - discount,
        ..row
    }
}
```

---

## `Slice[T]`

`Slice[T]` é a coleção dinâmica tipada usada para listas, lotes de registros e buffers de transformação.

### Criando e Lendo Slices

```rust
let nums = [10, 20, 30];        // inferido: Slice[int]
let empty: Slice[int] = [];     // anotação obrigatória em slice vazio

let first = nums[0];            // 10 (com bounds check)
let second = slice_get(nums, 1);// 20
let count = slice_len(nums);    // 3
```

### Atualizando Slices com `slice_push` e `slice_set`

```rust
let xs = [1, 2, 3];
let ys = slice_push(xs, 4);     // [1, 2, 3, 4]
let zs = slice_set(ys, 0, 99);  // [99, 2, 3, 4]
```

---

## Como Funciona o Copy-on-Write (COW)

Um dos grandes diferenciais do Aqo é oferecer **semântica funcional** (sem mutação acidental de dados compartilhados) **sem precisar de Garbage Collector** nem anotações complexas de *lifetimes*.

Cada `Slice[T]` aponta para um buffer interno que guarda um contador de referências (`rc`):

- **Quando `rc == 1` (referência única):**
  Se apenas uma variável aponta para o buffer (como um acumulador dentro de um `for`), `slice_push` e `slice_set` **modificam o buffer no lugar (*in-place*)**, redimensionando apenas quando a capacidade acaba. Custo amortizado $O(1)$, sem cópias desnecessárias.
- **Quando `rc > 1` (buffer compartilhado):**
  Se outra variável também referencia o mesmo slice, `slice_push` ou `slice_set` **clona o buffer antes de escrever**, garantindo que a referência original continue intacta.

```text
rc == 1  ──►  slice_push / slice_set muta in-place (rápido, zero cópia extra)
rc >  1  ──►  slice_push / slice_set clona buffer  (seguro, imutabilidade preservada)
```

---

## Lambdas com `slice::filter`, `slice::map` e `slice::fold`

Para transformações declarativas em pipelines com `|>`, `std/slice` aceita lambdas curtas (`|x| expr`):

```rust
import std/slice;

let total = orders
    |> slice::filter(|o| o.amount > 0)
    |> slice::map(|o| apply_bonus(o, 10))
    |> slice::fold(0, |acc, o| acc + o.amount);
```

---

## `Map[string, V]` (Dicionário com COW)

Para agrupamentos (`GROUP BY`), contagens por chave e *lookups* em memória, use `Map[string, V]` do módulo `std/map`:

```rust
import std/map;

let by_region: Map[string, int] = map::new();
for o in orders {
    let prev = match map::get(by_region, o.region) {
        Some(v) => v,
        None => 0,
    };
    by_region = map::set(by_region, o.region, prev + o.amount);
}
```

Próximo capítulo: **[Módulos e Ferramentas](modules-and-tooling.md)**.
