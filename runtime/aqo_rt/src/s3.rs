use s3::creds::Credentials;
use s3::{Bucket, Region};

fn make_bucket(
    endpoint: &str,
    region: &str,
    bucket: &str,
    access_key: &str,
    secret_key: &str,
) -> Result<Box<Bucket>, String> {
    let reg = if !endpoint.is_empty() {
        Region::Custom {
            region: region.to_string(),
            endpoint: endpoint.to_string(),
        }
    } else {
        region.parse::<Region>().map_err(|e| e.to_string())?
    };
    let creds = Credentials::new(Some(access_key), Some(secret_key), None, None, None)
        .map_err(|e| e.to_string())?;
    let b = Bucket::new(bucket, reg, creds).map_err(|e| e.to_string())?;
    if !endpoint.is_empty() {
        Ok(b.with_path_style())
    } else {
        Ok(b)
    }
}

pub fn get_object(
    endpoint: String,
    region: String,
    bucket: String,
    key: String,
    access_key: String,
    secret_key: String,
) -> Result<String, String> {
    let b = make_bucket(&endpoint, &region, &bucket, &access_key, &secret_key)?;
    let resp = b.get_object(&key).map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(resp.bytes()).into_owned())
}

pub fn put_object(
    endpoint: String,
    region: String,
    bucket: String,
    key: String,
    body: String,
    access_key: String,
    secret_key: String,
) -> Result<(), String> {
    let b = make_bucket(&endpoint, &region, &bucket, &access_key, &secret_key)?;
    b.put_object(&key, body.as_bytes())
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn list_keys(
    endpoint: String,
    region: String,
    bucket: String,
    prefix: String,
    access_key: String,
    secret_key: String,
) -> Result<Vec<String>, String> {
    let b = make_bucket(&endpoint, &region, &bucket, &access_key, &secret_key)?;
    let results = b.list(prefix, None).map_err(|e| e.to_string())?;
    let mut keys = Vec::new();
    for res in results {
        for obj in res.contents {
            keys.push(obj.key);
        }
    }
    Ok(keys)
}
