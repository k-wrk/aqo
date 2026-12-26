# AI Schema Gate (Ollama REST API)

LLMs are great at extracting structured fields from messy text, but their JSON outputs should **never** go straight into a production database unchecked.

This recipe uses Aqo as a **deterministic schema gate** in front of a local **[Ollama](https://ollama.com)** REST API (`http://localhost:11434/api/generate`), combining **`json::encode`**, **`json::decode`**, exhaustive **`union` + `match`**, **`std/sqlite`**, and **`std/tui`**:

![AI Schema Gate Demo](../assets/tui/ai_schema_gate.gif)

```rust
import std/env;
import std/fs;
import std/http;
import std/json;
import std/path;
import std/sqlite;
import std/str;
import std/tui;

struct OllamaRequest {
    model: string,
    prompt: string,
    format: string,
    stream: bool,
}

struct Expense {
    category: string,
    amount: int,
    confidence: float,
}

union Decision {
    Accept { request_id: string, category: string, amount: int },
    Review { request_id: string, reason: string, confidence: float },
    Reject { request_id: string, reason: string },
}

fn call_ollama(model: string, expense_text: string) -> Result[string, string] {
    let url = opt::unwrap_or(env::var("OLLAMA_URL"), "http://localhost:11434/api/generate");
    let req = OllamaRequest {
        model: model,
        prompt: "Extract JSON with keys category (string), amount (int), confidence (float 0..1) from: ${expense_text}",
        format: "json",
        stream: false,
    };

    let raw_http = http::post_json(url, json::encode(req))?;
    let model_json = opt::unwrap_or(json::get_string(raw_http, "response"), "");
    if str::len(model_json) == 0 {
        return Err("Ollama returned empty 'response' field");
    }
    return Ok(model_json);
}

fn evaluate_payload(request_id: string, payload: string) -> Decision {
    let decoded: Result[Expense, string] = json::decode(payload);
    return match decoded {
        Err(_) => Decision::Reject {
            request_id: request_id,
            reason: "schema mismatch or malformed JSON",
        },
        Ok(exp) => {
            if str::len(str::trim(exp.category)) == 0 {
                return Decision::Reject {
                    request_id: request_id,
                    reason: "missing required field: category",
                };
            }
            if exp.amount <= 0 || exp.amount > 10000 {
                return Decision::Reject {
                    request_id: request_id,
                    reason: "policy cap violated: amount must be 1..10000",
                };
            }
            if exp.confidence < 0.0 || exp.confidence > 1.0 {
                return Decision::Reject {
                    request_id: request_id,
                    reason: "invalid confidence (expected 0.0..1.0)",
                };
            }
            if exp.confidence < 0.85 {
                return Decision::Review {
                    request_id: request_id,
                    reason: "low confidence (< 0.85)",
                    confidence: exp.confidence,
                };
            }
            Decision::Accept {
                request_id: request_id,
                category: exp.category,
                amount: exp.amount,
            }
        },
    };
}
```

## Running & Testing

```bash
# Run offline unit tests
aqo test examples/ai_schema_gate.aq

# Run live against Ollama (falls back to demo payloads if Ollama is offline)
OLLAMA_MODEL=llama3.2 aqo run examples/ai_schema_gate.aq
```
