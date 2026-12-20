# Tipos Básicos

Neste capítulo vamos explorar os tipos primitivos do Aqo, como declarar e tipar variáveis locais com `let`, e por que a linguagem evita coerções implícitas.

## Visão Geral dos Tipos Primitivos

Aqo possui cinco tipos primitivos:

| Tipo | Descrição | Exemplos |
| --- | --- | --- |
| `int` | Inteiro com sinal de 64 bits | `0`, `42`, `-10`, `1_000_000` |
| `float` | Ponto flutuante de 64 bits (IEEE 754) | `3.14`, `-0.5`, `100.0` |
| `bool` | Valor lógico verdadeiro ou falso | `true`, `false` |
| `string` | Texto UTF-8 imutável (RC + COW) | `"olá"`, `"linha 1\nlinha 2"` |
| `unit` / `void` | Ausência de valor útil | retorno padrão de funções sem `->` |

---

## Inteiros (`int`) e Ponto Flutuante (`float`)

Números inteiros são sempre de 64 bits com sinal (`int`), o que evita surpresas com *overflow* em contadores de lotes ou somatórios de ETL. Você pode usar `_` como separador visual de milhares:

```rust
let rows_processed = 1_500_000;
let delta = -250;
let tax_rate = 0.085;
```

### Sem coerção implícita entre `int` e `float`

Em Aqo, `int` e `float` **não** se misturam automaticamente em expressões aritméticas:

```rust
let a = 10;      // int
let b = 2.5;     // float
// let c = a + b; // ERRO de compilação: tipos incompatíveis ('int' e 'float')
```

Essa restrição é intencional: em processamento de dados e valores financeiros, misturar inteiros e ponto flutuante silenciosamente é uma fonte clássica de bugs sutis.

---

## Booleanos (`bool`)

Um `bool` só pode ser `true` ou `false`. Diferente de linguagens dinâmicas, Aqo **não tem *truthiness***: `0`, `""` ou `[]` nunca são tratados como `false` em condições `if` ou `while`.

```rust
let is_valid = true;
let has_errors = false;
let should_commit = is_valid && !has_errors;
```

---

## Strings (`string`)

Strings são delimitadas por aspas duplas `"` e suportam sequências de escape padrão:

| Sequência | Significado |
| --- | --- |
| `\n` | Quebra de linha |
| `\r` | Retorno de carro |
| `\t` | Tabulação |
| `\"` | Aspas duplas literais |
| `\\` | Barra invertida literal |
| `\0` | Caractere nulo |

```rust
let header = "id\tcustomer\tamount\n";
let quoted = "Cliente: \"Ana\"";
let total_bytes = str_len(header);
```

Strings são **imutáveis** e gerenciadas por contagem de referências (RC): copiar uma `string` para outra variável ou passá-la para uma função não duplica os bytes na memória.

### Interpolação de Strings (`"${expr}"`)

Você pode interpolar expressões `int`, `float`, `bool` e `string` diretamente dentro de strings:

```rust
let region = "sul";
let total = 450;
let msg = "Região ${region}: total = ${total}";
println(msg); // Região sul: total = 450
```

---

## Declaração de Variáveis com `let`

Dentro de funções, `let` introduz uma variável local com **inferência de tipo local**:

```rust
fn main() {
    let count = 10;               // inferido: int
    let price: float = 19.90;     // anotação explícita: float
    let label = "lote-2026";      // inferido: string
}
```

### Quando a anotação de tipo é obrigatória?

O compilador sempre exige tipo explícito quando não há informação suficiente na expressão à direita:

1. **Slice vazio:**
   ```rust
   let ids: Slice[int] = [];
   ```
2. **`Option` vazio (`None`):**
   ```rust
   let missing: Option[string] = None;
   ```
3. **`Result` em uma variável local:**
   ```rust
   let status: Result[int, string] = Ok(200);
   ```

> **Por que inferência apenas local?**
> Em Aqo, assinaturas de função (`fn`) são sempre explícitas. Isso garante que você entenda o contrato de qualquer função batendo o olho na primeira linha — sem precisar de hover de IDE nem inferência global lenta.

---

## Conversões Explícitas para `string`

Para montar mensagens de log ou relatórios, converta valores explicitamente usando o prelude:

```rust
let id = 42;
let score = 98.5;
let ok = true;

let report = "id=" + int_to_string(id)
    + " score=" + float_to_string(score)
    + " ok=" + bool_to_string(ok);

println(report);
```

Próximo capítulo: **[Operadores e Pipe](basic-operators.md)**.
