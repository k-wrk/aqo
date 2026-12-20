# `std/io`

Leitura de entrada padrão (`stdin`) e escrita direta em `stdout` / `stderr`.

```rust
import std/io;
```

## Funções

| Função | Assinatura | Descrição |
| --- | --- | --- |
| `io::read_line` | `() -> Option[string]` | Lê uma linha de `stdin` (`None` em EOF) |
| `io::read_stdin` | `() -> Result[string, string]` | Lê todo o conteúdo de `stdin` |
| `io::write_stdout` | `(string) -> unit` | Escreve em `stdout` sem quebra de linha |
| `io::write_stderr` | `(string) -> unit` | Escreve em `stderr` com quebra de linha |
