# `std/http`

Synchronous HTTP client for fetching APIs, posting JSON payloads, and sending custom authenticated requests.

```rust
import std/http;
```

| Function | Signature | Description |
| --- | --- | --- |
| `http::get` | `(string) -> Result[string, string]` | Send an HTTP `GET` request and return the response body |
| `http::post_json` | `(string, string) -> Result[string, string]` | Send an HTTP `POST` request with `Content-Type: application/json` and return the response body |
| `http::post_json_auth` | `(string, string, string) -> Result[string, string]` | Send an HTTP `POST` with JSON body and a `Bearer` token (`Authorization: Bearer <token>`) |
| `http::request` | `(string, string, string, Map[string, string]) -> Result[Map[string, string], string]` | Send a custom request `(method, url, body, headers)` and return a response map (`"status"`, `"body"`) |

## Example

```rust
import std/http;
import std/env;

fn main() -> Result[unit, string] {
    let body = http::get("https://httpbin.org/get")?;
    println(body);

    let token = env::get("API_TOKEN").unwrap_or("");
    let res = http::post_json_auth(
        "https://api.example.com/events",
        "{\"event\":\"sync\"}",
        token,
    )?;
    println(res);
    return Ok(());
}
```
