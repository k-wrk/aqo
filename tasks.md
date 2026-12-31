# Aqo — Plano de Tarefas (Fase 1)

**Foco da Fase 1:** Linguagem + Compilador (migração para backend **Rust**) + Stdlib de Dados.  
**Objetivo:** Consolidar uma base segura, ergonômica e rápida de evoluir para suportar as duas frentes do projeto (**ETL local** e **Validação de IA**), deixando o Runner CLI / DAG para a Fase 2.

---

## Decisões Arquiteturais da Fase 1

- **Backend Rust em vez de C99:** Elimina gerenciamento manual de memória, sanitizers (ASan/UBSan) e FFI C frágil, abrindo acesso direto ao ecossistema Rust (`serde_json`, `csv`, `rusqlite`, e futuramente `reqwest`, `polars`/`arrow`, `ratatui`).
- **Sem borrow checker no Aqo:** Como Aqo é imutável por padrão, o `codegen_rs` gera Rust idiomático usando `Rc<T>` / `Arc<T>` e `Clone` em structs de valor, evitando atrito com o borrow checker do `rustc`.
- **Build incremental com cache:** O `driver` mantém um diretório de cache (ex: `.aqo/target`) para que crates da stdlib compilem uma única vez.

---

## Bloco 1 — Backend Rust (`codegen_rs`) e Paridade

- [x] **1.1** Criar `src/codegen_rs.rs` com emissão de código Rust para o núcleo da linguagem (`struct`, `union`, `match` exaustivo, `|>`, `Option`/`Result` com `?`, closures e tipos primitivos).
- [x] **1.2** Definir runtime mínimo em Rust (`runtime/aqo_rt`) para `string`, `Slice[T]` e `Map[string, V]` com semântica imutável/CoW.
- [x] **1.3** Atualizar `src/driver.rs` para compilar via `cargo`/`rustc` usando cache persistente (`.aqo/target`) e suportar `aqo run`, `aqo build` e `aqo test`.
- [x] **1.4** Rodar toda a suíte atual (`examples/*_test.aq` e exemplos não-interativos) no backend Rust até atingir 100% de paridade.
- [x] **1.5** Remover `src/codegen_c.rs` e `runtime/aqo_rt.{c,h}`.

---

## Fase 2 — `std/http` e Runner CLI (Concluída)

- [x] **2.1** Remover backend C99 legado (`src/codegen_c.rs`, `runtime/aqo_rt.{c,h}`, `emit-c`).
- [x] **2.2** Adicionar `std/http` no `runtime/aqo_rt` (via `ureq`), `src/typeck.rs` e `src/codegen_rs.rs` (`http::get`, `http::post_json`, `http::post_json_auth`, `http::request`) com testes locais via `TcpListener`.
- [x] **2.3** Implementar Runner CLI em `aqo run` (`--dry-run`, `--sample <N>`, `--headless`, `--json`, `--dlq <path>`) e `aqo init <name>`, além do módulo `std/runner` (`runner::is_dry_run`, `runner::is_headless`, `runner::sample_limit`, `runner::dlq_write`, `runner::dlq_path`).
- [x] **2.4** Criar `examples/runner_demo.aq` testando `std/runner` + DLQ + `--json`, atualizar `docs/llms-full.txt` e `README.md`, e validar com `just test`.

---

## Fase 2.5 — Ergonomia, Produção e Documentação (Concluída)

- [x] **2.5.1** Adicionar `aqo build --release` em `src/main.rs` e `src/driver.rs` (gerando binários otimizados via `cargo build --release`).
- [x] **2.5.2** Melhorar `std/csv` (`csv::parse_with_headers` retornando `Slice[Map[string, string]]`) e `std/json` (`json::stringify_map`, `json::stringify_slice`).
- [x] **2.5.3** Carregamento automático de `.env` no `aqo run` com helper `runner::mask_secret` e ofuscação de segredos em relatórios.
- [x] **2.5.4** Criar páginas `docs/stdlib/sqlite.md`, `docs/stdlib/http.md` e `docs/stdlib/runner.md` e registrar no `zensical.toml`.

---

## Fase 3 — Conectores Multi-Fonte com Cargo Features sob Demanda (Concluída)

- [x] **3.1** **Arquitetura sob demanda:** `features` no `runtime/aqo_rt/Cargo.toml` e detecção automática no `src/driver.rs` (`detect_rt_features`) conforme os `import std/...;` do arquivo `.aq`.
- [x] **3.2** **Quick wins de dados:** `json::get_path`, `json::parse_array`, `fs::glob` e `fs::list_dir`.
- [x] **3.3** **Arquivos & Compressão:** `std/compress` (`.gz`/`.zst`), `std/xlsx` (`calamine` → NDJSON) e `std/parquet` (`parquet` → NDJSON).
- [x] **3.4** **Bancos & Object Storage:** `std/pg` (Postgres), `std/mysql` (MySQL), `std/mongo` (MongoDB) e `std/s3` (AWS S3, Cloudflare R2, MinIO).

---

## Próximas Fases

- **Voltar depois — Runner DAG:** Runner DAG (`--from <tarefa>`), cache/hash de etapas em SQLite e políticas de `retries`/`backoff`/`timeout`.
- **Integrações futuras (sob demanda):** `std/sftp` e mensageria (`Kafka` / `NATS`).
- **Fase 4 (Harness de IA):** `std/harness.aq` (5 travas de segurança + suíte de *evals*).
- **Fase 5 (Memória & Escala):** Integração com HelioDB e TUI operacional rica.

---

## Bloco 2 — Diagnósticos para Humanos e Agentes (`compiler` + `aqo lsp`)

- [x] **2.1** Padronizar mensagens de erro do `lexer`, `parser` e `typeck` com arquivo, linha, coluna, trecho de código e sugestão objetiva de correção.
- [x] **2.2** Garantir que erros do `rustc` nunca vazem crus para o usuário final (código gerado com `#![allow(...)]` e validação no `typeck`).
- [x] **2.3** Validar `aqo lsp` (diagnósticos em tempo real via `TypeChecker::check`, incluindo `std/sqlite` automaticamente).
- [x] **2.4** Atualizar `docs/llms.txt`, `docs/llms-full.txt`, `docs/internals/architecture.md` e `README.md` para refletir o backend Rust e a stdlib atualizada.

---

## Bloco 3 — Stdlib de Dados (`std/json`, `std/csv`, `std/fs`)

- [x] **3.1** Implementar `std/json` sobre `serde_json` com parseamento seguro retornando `Option`/`Result` (sem panics em payloads malformados).
- [x] **3.2** Implementar `std/csv` sobre o crate `csv` com suporte a cabeçalhos, linhas inválidas e leitura segura.
- [x] **3.3** Revisar `std/fs` (`each_line` em $O(1)$ de memória, leitura/escrita e append para logs/DLQ em NDJSON).
- [x] **3.4** Validar fluxo ergonômico de JSON/CSV para `struct` e `union` (demonstrado em `examples/etl_sqlite.aq` e `examples/ai_schema_gate.aq`).

---

## Bloco 4 — Persistência Local (`std/sqlite`) e Ecossistema

- [x] **4.1** Adicionar módulo `std/sqlite` usando `rusqlite` (`bundled`) — zero dependência externa no sistema operacional.
- [x] **4.2** Expor API enxuta em `std/sqlite` (`exec`, `exec_params`, `query_json`, `query_scalar`) suficiente para estado de ETL, cache e auditoria de IA.
- [x] **4.3** Documentar o novo runtime `runtime/aqo_rt` e a API `std/sqlite` em `docs/internals/architecture.md` e `docs/llms-full.txt`.

---

## Bloco 5 — Exemplos de Validação e Benchmarks

- [x] **5.1** **Exemplo ETL (`examples/etl_sqlite.aq`):** Ler NDJSON → validar schema via `union`/`match` → gravar válidos no SQLite e inválidos em `rejected.ndjson`.
- [x] **5.2** **Exemplo Validação de IA (`examples/ai_schema_gate.aq`):** Receber payload JSON simulando resposta de LLM → validar em `union` estrita (`Accept | Review | Reject`) → checar invariantes determinísticos → registrar auditoria no SQLite.
- [x] **5.3** Criar receita `just bench` medindo tempo de compilação incremental (~0.35s), tempo de execução (~0.30s) e pico de memória RSS (~3.4 MiB).

---

## Fora de Escopo na Fase 1 (Próximas Fases)

- **Fase 2:** `std/harness.aq` (5 travas de IA + `reqwest`/HTTP), suíte de *evals*, Runner CLI (`aqo init`, `--dry-run`, `--sample`, `--headless --json`).
- **Fase 3:** Runner DAG (`--from`), integração com HelioDB, TUI operacional rica e bindings analíticos (`arrow`/`parquet`/`duckdb`).


---

## v0.3.0 — Ergonomia de Dados & Inspirações Scala (Concluída)

- [x] **v0.3.1** **CSV Tipado & Streaming $O(1)$:** `csv::decode`, `csv::encode`, `csv::stream_file`, `json::stream_ndjson`.
- [x] **v0.3.2** **`std/slice` Analítico & Combinadores `Option`/`Result`:** `slice::sort_by`, `slice::min_by`, `slice::max_by`, `slice::avg_by`, `slice::sliding`, `slice::range`, `opt::map`, `res::map`, `res::map_err`.
- [x] **v0.3.3** **Datas ISO & Regex:** `time::now_iso`, `time::parse_iso`, `time::format_unix`, e novo módulo `std/regex` (`is_match`, `find`, `find_all`, `replace_all`).
- [x] **v0.3.4** **Sintaxe da Linguagem (Scala-inspired):** Strings multilinha/raw (`"""..."""`) e Match Guards (`pattern if cond => ...`).
- [x] **v0.3.5** **Testes & Documentação:** Suíte de testes em `.aq` (`examples/v030_features_test.aq`), atualização da Stdlib, `zensical.toml` e `llms*.txt`.


---

## v0.4.0 — Production Pipelines, DX & Distribution (Planejada)

### Pilar 1 — Resiliência & Orquestração (`std/runner` v2)
- [ ] **v0.4.1** `runner::retry(attempts, backoff_ms, || ...)` com backoff exponencial para HTTP, Ollama, S3 e bancos.
- [ ] **v0.4.2** Runner DAG com `--from <etapa>` para retomar pipelines parcialmente executados.
- [ ] **v0.4.3** Checkpointing em SQLite para retomada de lotes grandes sem reprocessamento.

### Pilar 2 — Ergonomia da Linguagem & DX (`aqo`)
- [ ] **v0.4.4** `for i, item in slice` (iteração nativa com índice).
- [ ] **v0.4.5** Manifesto `aqo.toml` (nome do projeto, entrypoint, flags padrão e organização multi-arquivo).
- [ ] **v0.4.6** Evolução do `aqo lsp` (autocomplete de módulos `std/*` e hover com assinaturas).

### Pilar 3 — Distribuição & Conectores
- [ ] **v0.4.7** GitHub Releases + instalador (`curl | sh` / Homebrew tap) com binários pré-compilados (macOS arm64 + Linux x86_64/arm64).
- [ ] **v0.4.8** Conectores sob demanda de alto impacto: `std/sftp` e `std/duckdb`.
