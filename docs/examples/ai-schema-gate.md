# AI Schema Gate

Use Aqo as a deterministic arbiter for LLM JSON outputs: parse untrusted model payloads with `std/json`, enforce business invariants into a strict `union Decision { Accept, Review, Reject }`, and log every verdict to a SQLite audit trail.

```rust
import std/fs;
import std/json;
import std/path;
import std/sqlite;
import std/str;

union Decision {
    Accept { request_id: string, category: string, amount: int },
    Review { request_id: string, reason: string, confidence: float },
    Reject { request_id: string, reason: string },
}

fn evaluate_payload(request_id: string, payload: string) -> Decision {
    if !json::is_valid(payload) {
        return Decision::Reject {
            request_id: request_id,
            reason: "malformed JSON from model",
        };
    }

    let category = match json::get_string(payload, "category") {
        Some(v) => v,
        None => "",
    };
    if str_len(category) == 0 {
        return Decision::Reject {
            request_id: request_id,
            reason: "missing required field: category",
        };
    }

    let amount = match json::get_int(payload, "amount") {
        Some(v) => v,
        None => -1,
    };
    if amount <= 0 {
        return Decision::Reject {
            request_id: request_id,
            reason: "business invariant violated: amount must be > 0",
        };
    }
    if amount > 10000 {
        return Decision::Reject {
            request_id: request_id,
            reason: "business invariant violated: amount exceeds policy cap (10000)",
        };
    }

    let confidence = match json::get_float(payload, "confidence") {
        Some(v) => v,
        None => -1.0,
    };
    if confidence < 0.0 || confidence > 1.0 {
        return Decision::Reject {
            request_id: request_id,
            reason: "invalid confidence score (expected 0.0..1.0)",
        };
    }

    if confidence < 0.85 {
        return Decision::Review {
            request_id: request_id,
            reason: "confidence below auto-approval threshold (0.85)",
            confidence: confidence,
        };
    }

    return Decision::Accept {
        request_id: request_id,
        category: category,
        amount: amount,
    };
}

fn init_audit_db(db_path: string) {
    let _ = fs::remove(db_path);
    let _ = sqlite::exec(
        db_path,
        "CREATE TABLE IF NOT EXISTS ai_audit (request_id TEXT PRIMARY KEY, verdict TEXT NOT NULL, detail TEXT NOT NULL);"
    );
}

fn log_decision(db_path: string, decision: Decision) -> string {
    return match decision {
        Decision::Accept { request_id, category, amount } => {
            let detail = "category=${category}, amount=${amount}";
            let params: Slice[string] = [request_id, "ACCEPT", detail];
            let _ = sqlite::exec_params(
                db_path,
                "INSERT INTO ai_audit (request_id, verdict, detail) VALUES (?1, ?2, ?3);",
                params
            );
            "ACCEPT"
        },
        Decision::Review { request_id, reason, confidence } => {
            let detail = "${reason} (confidence=${confidence})";
            let params: Slice[string] = [request_id, "REVIEW", detail];
            let _ = sqlite::exec_params(
                db_path,
                "INSERT INTO ai_audit (request_id, verdict, detail) VALUES (?1, ?2, ?3);",
                params
            );
            "REVIEW"
        },
        Decision::Reject { request_id, reason } => {
            let params: Slice[string] = [request_id, "REJECT", reason];
            let _ = sqlite::exec_params(
                db_path,
                "INSERT INTO ai_audit (request_id, verdict, detail) VALUES (?1, ?2, ?3);",
                params
            );
            "REJECT"
        },
    };
}

fn count_verdict(db_path: string, verdict: string) -> int {
    let params: Slice[string] = [verdict];
    return match sqlite::query_scalar(db_path, "SELECT COUNT(*) FROM ai_audit WHERE verdict = ?1;", params) {
        Ok(opt) => match opt {
            Some(s) => match str::parse_int(s) {
                Ok(n) => n,
                Err(_) => -1,
            },
            None => 0,
        },
        Err(_) => -1,
    };
}

fn main() {
    let db_path = path::join("/tmp", "aqo_ai_schema_gate_main.db");
    init_audit_db(db_path);

    let d1 = evaluate_payload("req-001", "{\"category\":\"travel\",\"amount\":420,\"confidence\":0.96}");
    let d2 = evaluate_payload("req-002", "{\"category\":\"software\",\"amount\":1200,\"confidence\":0.62}");
    let d3 = evaluate_payload("req-003", "{malformed llm output");
    let d4 = evaluate_payload("req-004", "{\"category\":\"hardware\",\"amount\":-250,\"confidence\":0.99}");

    let _ = log_decision(db_path, d1);
    let _ = log_decision(db_path, d2);
    let _ = log_decision(db_path, d3);
    let _ = log_decision(db_path, d4);

    let accepted = count_verdict(db_path, "ACCEPT");
    let reviewed = count_verdict(db_path, "REVIEW");
    let rejected = count_verdict(db_path, "REJECT");

    println("AI Schema Gate summary: ACCEPT=${accepted}, REVIEW=${reviewed}, REJECT=${rejected}");

    let empty_params: Slice[string] = [];
    match sqlite::query_json(db_path, "SELECT request_id, verdict, detail FROM ai_audit ORDER BY request_id;", empty_params) {
        Ok(rows) => {
            for row in rows {
                println("  ${row}");
            }
        },
        Err(err) => {
            println("Audit query error: ${err}");
        },
    }

    let _ = fs::remove(db_path);
}
```

## Running & Testing

```bash
aqo run examples/ai_schema_gate.aq
aqo test examples/ai_schema_gate.aq
```
