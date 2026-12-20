# LLMs

A documentação do **Aqo** segue o padrão [`llms.txt`](https://llmstxt.org/) (assim como Hono e outros projetos modernos) para que assistentes de código e agentes de IA entendam a sintaxe, os tipos e a biblioteca padrão do Aqo com precisão.

## Arquivos Disponíveis

- **[`llms.txt`](llms.txt)** — Índice leve com links para todas as páginas da documentação.
- **[`llms-full.txt`](llms-full.txt)** — Referência completa da linguagem, CLI, biblioteca padrão (`std/*`) e exemplo de ETL em um único arquivo Markdown pronto para contexto de LLM.

## Como Usar

### No Zed, Cursor, Claude ou Antigravity
Aponte o agente ou cole o conteúdo de `docs/llms-full.txt` (ou a URL `/llms-full.txt` quando publicado) no contexto da conversa antes de pedir para escrever ou refatorar código `.aq`.

### Exemplo de Prompt
```text
Use a referência em docs/llms-full.txt para escrever uma CLI em Aqo (.aq)
que leia um arquivo CSV com std/fs e std/csv, agrupe valores por região
usando Map[string, int] e salve o relatório final.
```
