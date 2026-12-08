use std::fs;
use std::path::Path;

use serde_json::Value;

pub struct Item {
    pub id: Value,
    pub label: String,
    pub raw: Value,
}

/// Reads a JSON Lines file (or a JSON array) of objects and pulls out `field` as each item's label.
pub fn read(path: &Path, field: &str) -> Result<Vec<Item>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
    let rows: Vec<Value> = if text.trim_start().starts_with('[') {
        serde_json::from_str(&text).map_err(|e| format!("{} is not a JSON array: {e}", path.display()))?
    } else {
        let mut rows = Vec::new();
        for (n, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            rows.push(serde_json::from_str(line).map_err(|e| format!("{} line {}: {e}", path.display(), n + 1))?);
        }
        rows
    };
    let mut items = Vec::new();
    for (n, row) in rows.into_iter().enumerate() {
        let label = match row.get(field) {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Null) | None => {
                let have: Vec<&str> = row.as_object().map(|o| o.keys().map(String::as_str).collect()).unwrap_or_default();
                return Err(format!("Item {} has no field \"{field}\". Fields it has: {}.", n + 1, have.join(", ")));
            }
            Some(other) => other.to_string(),
        };
        let id = row.get("id").or_else(|| row.get("path")).cloned().unwrap_or(Value::from(n + 1));
        items.push(Item { id, label, raw: row });
    }
    Ok(items)
}
