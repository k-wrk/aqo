# `std/math`

Operações matemáticas básicas para `int` e `float`.

```rust
import std/math;
```

## Funções

| Função | Assinatura | Descrição |
| --- | --- | --- |
| `math::abs` | `(int) -> int` | Valor absoluto inteiro |
| `math::abs_f` | `(float) -> float` | Valor absoluto de ponto flutuante |
| `math::min` | `(int, int) -> int` | Menor de dois inteiros |
| `math::max` | `(int, int) -> int` | Maior de dois inteiros |
| `math::clamp` | `(int, int, int) -> int` | Limita `x` ao intervalo `[lo, hi]` |
| `math::floor` | `(float) -> float` | Arredonda para baixo |
| `math::ceil` | `(float) -> float` | Arredonda para cima |
| `math::round` | `(float) -> float` | Arredonda para o inteiro mais próximo |
