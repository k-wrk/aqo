# `std/http`

Synchronous HTTP client for fetching REST APIs, posting JSON payloads, sending Bearer-authenticated requests, and building custom HTTP calls.

```rust
import std/http;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `http::get` | `(string) -> Result[string, string]` | Send HTTP `GET` and return response body |
| `http::post_json` | `(string, string) -> Result[string, string]` | Send HTTP `POST` with `application/json` body |
| `http::post_json_auth` | `(string, string, string) -> Result[string, string]` | Send HTTP `POST` with JSON body and `Bearer` token |
| `http::request` | `(string, string, string, Map[string, string]) -> Result[Map[string, string], string]` | Custom `(method, url, body, headers)` returning `"status"` and `"body"` |

---

## Simple GET & JSON POST

- **`http::get(url)`** fetches a resource and returns its body as `string`.
- **`http::post_json(url, json_body)`** sets `Content-Type: application/json` automatically.
- **`http::post_json_auth(url, json_body, token)`** adds `Authorization: Bearer <token>`.

## Custom Requests (`http::request`)

When you need `PUT`, `DELETE`, custom headers, or the HTTP status code:

```rust
import std/map;

let headers: Map[string, string] = map::new()
    |> map::set("X-Api-Key", api_key);

let res = http::request("GET", "https://api.example.com/v1/items", "", headers)?;
let status = map::get_or(res, "status", "");
let body   = map::get_or(res, "body", "");
```

---

## Putting It Together

```rust
import std/http;
import std/env;

fn main() -> Result[unit, string] {
    let body = http::get("https://httpbin.org/get")?;
    println(body);

    let token = opt::unwrap_or(env::var("API_TOKEN"), "");
    let res = http::post_json_auth(
        "https://api.example.com/events",
        "{\"event\":\"sync\"}",
        token,
    )?;
    println(res);
    return Ok(());
}
```
