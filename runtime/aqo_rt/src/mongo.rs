use mongodb::bson::{self, Bson, Document};
use mongodb::sync::Client;

pub fn find_json(
    uri: String,
    db: String,
    collection: String,
    filter_json: String,
) -> Result<Vec<String>, String> {
    let filter_str = if filter_json.trim().is_empty() {
        "{}"
    } else {
        filter_json.as_str()
    };
    let filter_val: serde_json::Value =
        serde_json::from_str(filter_str).map_err(|e| e.to_string())?;
    let filter: Document = bson::to_document(&filter_val).map_err(|e| e.to_string())?;

    let client = Client::with_uri_str(&uri).map_err(|e| e.to_string())?;
    let coll = client.database(&db).collection::<Document>(&collection);
    let cursor = coll.find(filter).run().map_err(|e| e.to_string())?;

    let mut out = Vec::new();
    for doc in cursor {
        let doc = doc.map_err(|e| e.to_string())?;
        let s = serde_json::to_string(&doc).map_err(|e| e.to_string())?;
        out.push(s);
    }
    Ok(out)
}

pub fn insert_json(
    uri: String,
    db: String,
    collection: String,
    doc_json: String,
) -> Result<String, String> {
    let doc_val: serde_json::Value =
        serde_json::from_str(&doc_json).map_err(|e| e.to_string())?;
    let doc: Document = bson::to_document(&doc_val).map_err(|e| e.to_string())?;

    let client = Client::with_uri_str(&uri).map_err(|e| e.to_string())?;
    let coll = client.database(&db).collection::<Document>(&collection);
    let res = coll.insert_one(doc).run().map_err(|e| e.to_string())?;

    match res.inserted_id {
        Bson::ObjectId(oid) => Ok(oid.to_hex()),
        other => Ok(other.to_string()),
    }
}
