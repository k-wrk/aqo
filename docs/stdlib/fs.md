# `std/fs`

Leitura, escrita e verificação de arquivos no sistema de arquivos.

```rust
import std/fs;
```

## Funções

| Função | Assinatura | Descrição |
| --- | --- | --- |
| `fs::read_to_string` | `(string) -> Result[string, string]` | Lê todo o conteúdo de um arquivo |
| `fs::write_string` | `(string, string) -> Result[unit, string]` | Cria ou sobrescreve arquivo |
| `fs::append_string` | `(string, string) -> Result[unit, string]` | Acrescenta texto ao final do arquivo |
| `fs::exists` | `(string) -> bool` | Verifica se o caminho existe |
| `fs::remove` | `(string) -> Result[unit, string]` | Remove um arquivo |
| `fs::read_lines` | `(string) -> Result[Slice[string], string]` | Lê todas as linhas de um arquivo |
| `fs::write_lines` | `(string, Slice[string]) -> Result[unit, string]` | Escreve um slice de linhas no arquivo |
| `fs::each_line` | `(string, \|string\| -> unit) -> Result[unit, string]` | Itera linha-a-linha em streaming ($O(1)$ RAM) |

## Exemplo

```rust
import std/fs;

fn save_and_read(path: string) -> Result[string, string] {
    fs::write_string(path, "id,amount\n1,150\n")?;
    let content = fs::read_to_string(path)?;
    Ok(content)
}
```
