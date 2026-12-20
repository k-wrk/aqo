# Operadores e Pipe

Neste capítulo vamos ver todos os operadores do Aqo, sua tabela de precedência e como o operador **pipe (`|>`)** transforma pipelines de dados em código legível de cima para baixo.

## Operadores Aritméticos

| Operador | Operação | Tipos aceitos |
| --- | --- | --- |
| `+` | Adição (ou concatenação em `string`) | `int`, `float`, `string` |
| `-` | Subtração (ou negação unária `-x`) | `int`, `float` |
| `*` | Multiplicação | `int`, `float` |
| `/` | Divisão (inteira em `int`, real em `float`) | `int`, `float` |
| `%` | Resto da divisão (módulo) | apenas `int` |

```rust
let total = 10 + 5 * 2;     // 20 (multiplicação tem precedência)
let grouped = (10 + 5) * 2; // 30
let rem = 17 % 5;           // 2
let neg = -total;           // -20
```

## Operadores de Comparação

Todos retornam `bool` e exigem que ambos os lados tenham o **mesmo tipo**:

- Igualdade (`int`, `float`, `bool`, `string`): `==`, `!=`
- Ordenação (`int`, `float`): `<`, `<=`, `>`, `>=`

```rust
let same_name = "Ana" == "Ana";   // true
let in_range = amount >= 10 && amount <= 100;
```

## Operadores Lógicos

Operam exclusivamente sobre `bool`, com **avaliação em curto-circuito** (*short-circuit*):

- `&&` — E lógico (se o lado esquerdo for `false`, o direito nem é avaliado)
- `||` — OU lógico (se o lado esquerdo for `true`, o direito nem é avaliado)
- `!` — Negação lógica

## Tabela de Precedência

Da **maior** para a **menor** precedência:

1. Pós-fixos: acesso a campo (`x.campo`), indexação (`s[i]`), chamada (`f(...)`)
2. Unários: `-x`, `!x`
3. Multiplicativos: `*`, `/`, `%`
4. Aditivos: `+`, `-`
5. Comparação: `<`, `<=`, `>`, `>=`
6. Igualdade: `==`, `!=`
7. E lógico: `&&`
8. OU lógico: `||`
9. Pipe: `|>`

---

## O Operador Pipe (`|>`)

O operador `|>` é o coração ergonômico do Aqo para fluxos de ETL. Ele permite escrever transformações sequenciais na **ordem natural de leitura**.

Compare as duas formas de escrever o mesmo cálculo:

```rust
// Sem pipe (leitura de dentro para fora)
println(format_summary(sum_amounts(filter_valid_amounts(batch))));

// Com pipe (leitura de cima para baixo)
batch
    |> filter_valid_amounts
    |> sum_amounts
    |> format_summary
    |> println;
```

### Regra de Desugaring

O pipe é resolvido diretamente no parser em duas formas simples:

1. **Função com 1 argumento** (`x |> f`):
   ```rust
   "Aqo" |> greet |> println;
   // equivale a:
   println(greet("Aqo"));
   ```

2. **Função com argumentos extras** (`x |> f(a, b)`):
   O valor à esquerda entra sempre como o **primeiro argumento**:
   ```rust
   fn add(a: int, b: int) -> int { a + b }
   fn multiply(a: int, b: int) -> int { a * b }

   let res = 10
       |> add(5)       // add(10, 5)  => 15
       |> multiply(2); // multiply(15, 2) => 30
   ```

### Convenção de Design em Aqo

Como o `|>` sempre injeta o valor no **primeiro parâmetro**, projete suas funções de transformação colocando o dado principal primeiro e as configurações/parâmetros extras depois:

```rust
// Bom: compõe naturalmente com |>
fn filter_min_amount(rows: Slice[RawRow], min: int) -> Slice[RawRow] { ... }

// Uso:
batch |> filter_min_amount(100) |> sum_amounts;
```

Próximo capítulo: **[Pattern Matching e Unions](pattern-matching.md)**.
