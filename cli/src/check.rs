use serde_json::{Value, json};

use crate::items::Item;
use crate::model::Model;

pub fn verdict(p_yes: f64, threshold: f64) -> &'static str {
    if p_yes >= threshold {
        "pass"
    } else if p_yes <= 1.0 - threshold {
        "fail"
    } else {
        "unsure"
    }
}

pub fn run(model: &Model, items: &[Item], rule: &str, threshold: f64) -> Result<Value, String> {
    let question = format!("Does the item in `inputs.item` satisfy this rule: {rule}?");
    let yes = format!("Yes: the item satisfies the rule \"{rule}\".");
    let no = format!("No: the item does not satisfy the rule \"{rule}\".");
    let mut results = Vec::new();
    let (mut pass, mut fail, mut unsure) = (0, 0, 0);
    for (n, item) in items.iter().enumerate() {
        let p = model.yes(&question, &yes, &no, "item", &rdm::inputs! { "item" => &item.label })?;
        let v = verdict(p, threshold);
        match v {
            "pass" => pass += 1,
            "fail" => fail += 1,
            _ => unsure += 1,
        }
        eprintln!("[{}/{}] {v:6} p={p:.2}  {}", n + 1, items.len(), item.label);
        results.push(json!({ "id": item.id, "label": item.label, "verdict": v, "probability": (p * 1000.0).round() / 1000.0 }));
    }
    eprintln!("pass {pass}, fail {fail}, unsure {unsure}; {} model calls", model.calls());
    Ok(json!({
        "rule": rule,
        "threshold": threshold,
        "counts": { "pass": pass, "fail": fail, "unsure": unsure },
        "results": results,
        "calls": model.calls(),
    }))
}

#[cfg(test)]
mod tests {
    use super::verdict;

    #[test]
    fn verdict_bands() {
        assert_eq!(verdict(0.9, 0.7), "pass");
        assert_eq!(verdict(0.7, 0.7), "pass");
        assert_eq!(verdict(0.5, 0.7), "unsure");
        assert_eq!(verdict(0.3, 0.7), "fail");
        assert_eq!(verdict(0.1, 0.7), "fail");
    }
}
