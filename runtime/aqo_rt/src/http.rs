use crate::AqoMap;

pub fn get(url: String) -> Result<String, String> {
    let resp = ureq::get(&url).call().map_err(|e| e.to_string())?;
    resp.into_string().map_err(|e| e.to_string())
}

pub fn post_json(url: String, body: String) -> Result<String, String> {
    let resp = ureq::post(&url)
        .set("Content-Type", "application/json")
        .send_string(&body)
        .map_err(|e| e.to_string())?;
    resp.into_string().map_err(|e| e.to_string())
}

pub fn post_json_auth(url: String, body: String, bearer_token: String) -> Result<String, String> {
    let resp = ureq::post(&url)
        .set("Content-Type", "application/json")
        .set("Authorization", &format!("Bearer {}", bearer_token))
        .send_string(&body)
        .map_err(|e| e.to_string())?;
    resp.into_string().map_err(|e| e.to_string())
}

pub fn request(
    method: String,
    url: String,
    body: String,
    headers: AqoMap<String>,
) -> Result<AqoMap<String>, String> {
    let mut req = ureq::request(&method, &url);
    for key in headers.keys() {
        if let Some(val) = headers.get(&key) {
            req = req.set(&key, &val);
        }
    }
    let result = if body.is_empty() {
        req.call()
    } else {
        req.send_string(&body)
    };
    let (status, resp_body) = match result {
        Ok(resp) => {
            let status = resp.status().to_string();
            let text = resp.into_string().map_err(|e| e.to_string())?;
            (status, text)
        }
        Err(ureq::Error::Status(code, resp)) => {
            let status = code.to_string();
            let text = resp.into_string().unwrap_or_default();
            (status, text)
        }
        Err(ureq::Error::Transport(e)) => return Err(e.to_string()),
    };
    let out = AqoMap::new()
        .set("status".to_string(), status)
        .set("body".to_string(), resp_body);
    Ok(out)
}
