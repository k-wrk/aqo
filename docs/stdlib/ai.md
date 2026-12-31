# `std/ai`

Vendor-agnostic AI & LLM primitives for any **OpenAI-compatible** endpoint (**Ollama**, **OpenAI**, **OpenRouter**, **Groq**, **vLLM**, **Cloudflare AI Gateway**). Supports **named parameters with defaults** (`url` defaults to `AI_BASE_URL` or `http://localhost:11434/v1`, `api_key` defaults to `""`, `system` defaults to `""`).

> **On-demand feature:** importing `std/ai` automatically enables the `http` Cargo feature in `runtime/aqo_rt`.

```rust
import std/ai;
```

## Quick Reference

| Function | Parameters & Defaults | Return Type | Description |
| --- | --- | --- | --- |
| `ai::chat` | `(model, prompt, system="", url="", api_key="")` | `Result[string, string]` | Universal `/v1/chat/completions` chat |
| `ai::extract` | `(model, prompt, system="", url="", api_key="", retries=0)` | `Result[T, string]` | Structured JSON output decoded directly into your `struct` (with optional self-healing `retries`) |
| `ai::chat_cached` | `(cache_db, model, prompt, system="", url="", api_key="", tag="default", expire=0)` | `Result[string, string]` | SQLite-cached chat (`expire` in seconds, `0` = never expires, grouped by `tag`) |
| `ai::cache_clear_tag` | `(cache_db: string, tag: string)` | `Result[int, string]` | Delete cached entries for a specific `tag` |
| `ai::cache_clear` | `(cache_db: string)` | `Result[int, string]` | Delete all cached entries in `cache_db` |
| `ai::embed` | `(model, text, url="", api_key="")` | `Result[Slice[float], string]` | Generate embedding vector (`/v1/embeddings`) |
| `ai::similarity` | `(Slice[float], Slice[float])` | `float` | Cosine similarity between two vectors (`-1.0` to `1.0`) |
| `ai::chunk_text` | `(text: string, max_chars: int, overlap: int)` | `Slice[string]` | Split long documents into overlapping chunks for RAG |
| `ai::estimate_tokens` | `(text: string)` | `int` | Fast token count estimate (~4 chars/token) |
| `ai::compact` | `(text: string)` | `string` | Strip ANSI, collapse whitespace, and deduplicate consecutive lines (RTK-style) |
| `ai::truncate_tokens` | `(text: string, max_tokens: int)` | `string` | Keep head + tail within a token budget |
| `ai::compact_json` | `(json: string)` | `string` | Minify JSON and prune `null` / `""` fields to cut token cost |

## Example

```rust
import std/ai;

struct Invoice {
    vendor: string,
    total_cents: int,
}

fn parse_invoice(text: string) -> Result[Invoice, string] {
    let inv: Result[Invoice, string] = ai::extract(
        model: "llama3.2",
        system: "Return JSON with vendor (string) and total_cents (int).",
        prompt: text,
    );
    return inv;
}
```
