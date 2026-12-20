# LLMs

**Aqo** documentation follows the [`llms.txt`](https://llmstxt.org/) standard so coding assistants and AI agents can understand Aqo's syntax, type system, and standard library accurately.

## Available Files

- **[`llms.txt`](llms.txt)** — Lightweight index linking to every documentation page.
- **[`llms-full.txt`](llms-full.txt)** — Complete single-file Markdown reference of the language, CLI, standard library (`std/*`), and ETL examples.

## How to Use

Point your editor or agent (Zed, Cursor, Claude, Antigravity) to `/llms-full.txt` or `docs/llms-full.txt` before asking it to write or refactor `.aq` code.

### Example Prompt
```text
Use docs/llms-full.txt to write an Aqo (.aq) CLI that reads a CSV file with
std/fs and std/csv, groups values by region using Map[string, int], and writes
a summary report.
```
