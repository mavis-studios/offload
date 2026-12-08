use std::fs;
use std::path::Path;

use indexmap::IndexMap;
use rdm::{Opt, Output, Signature};
use serde_json::{Map, Value, json};

use crate::items::Item;
use crate::model::Model;

const SEP: &str = " > ";
const UNSORTED: &str = "Unsorted";

/// `{path: [the paths directly under it]}`; the root is the empty string.
pub struct Tree {
    children: IndexMap<String, Vec<String>>,
}

impl Tree {
    fn new() -> Self {
        let mut children = IndexMap::new();
        children.insert(String::new(), Vec::new());
        Tree { children }
    }

    fn add(&mut self, path: &str) {
        let mut above = String::new();
        for part in path.split(SEP).map(str::trim).filter(|p| !p.is_empty()) {
            let here = if above.is_empty() { part.to_string() } else { format!("{above}{SEP}{part}") };
            if !self.children.contains_key(&here) {
                self.children.insert(here.clone(), Vec::new());
                self.children.get_mut(&above).unwrap().push(here.clone());
            }
            above = here;
        }
    }

    fn under(&self, path: &str) -> &[String] {
        self.children.get(path).map(Vec::as_slice).unwrap_or_default()
    }

    pub fn size(&self) -> usize {
        self.children.len() - 1
    }
}

pub fn name(path: &str) -> &str {
    path.rsplit_once(SEP).map_or(path, |(_, n)| n)
}

/// One path per line with " > " between levels. A line of the form `id : path` keeps the path.
pub fn parse_text(text: &str) -> Tree {
    let mut tree = Tree::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let path = line.split_once(" : ").map_or(line, |(_, rest)| rest);
        tree.add(path.trim());
    }
    tree
}

fn add_json(tree: &mut Tree, above: &str, value: &Value) {
    let join = |n: &str| if above.is_empty() { n.to_string() } else { format!("{above}{SEP}{n}") };
    match value {
        Value::Object(map) => {
            for (key, below) in map {
                let here = join(key);
                tree.add(&here);
                add_json(tree, &here, below);
            }
        }
        Value::Array(list) => {
            for entry in list {
                match entry {
                    Value::String(s) => tree.add(&join(s)),
                    other => add_json(tree, above, other),
                }
            }
        }
        _ => {}
    }
}

pub fn read_tree(path: &Path) -> Result<Tree, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
    let tree = if text.trim_start().starts_with('{') {
        let value: Value = serde_json::from_str(&text).map_err(|e| format!("{} is not valid JSON: {e}", path.display()))?;
        let mut tree = Tree::new();
        add_json(&mut tree, "", &value);
        tree
    } else {
        parse_text(&text)
    };
    if tree.size() == 0 {
        return Err(format!("{} holds no categories.", path.display()));
    }
    Ok(tree)
}

struct Found {
    trail: Vec<String>,
    keys: Vec<String>,
    probabilities: Vec<f64>,
}

/// The key of the abstain option offered at every level, beside the real categories.
const NONE: &str = "none of these";

fn ask(options: &[String]) -> Result<Signature, String> {
    let output = Output::choice(
        "Which category best matches the item in `inputs.item`?",
        options
            .iter()
            .map(|o| Opt::new(o.as_str(), ""))
            .chain(std::iter::once(Opt::new(NONE, "None of these categories fits the item."))),
    );
    Ok(Signature::parse("item -> category").map_err(|e| e.to_string())?.with_output("category", output))
}

/// The walk of `hierarchy`: follow every category at least `follow` times as likely as the likeliest
/// (at most `branch` of them), down to a leaf.
fn descend(model: &Model, tree: &Tree, item: &str, node: &str, opts: &Options, found: &mut Vec<Found>, trail: &[String], keys: &[String], probs: &[f64]) -> Result<(), String> {
    let options = tree.under(node);
    if options.is_empty() {
        found.push(Found { trail: trail.to_vec(), keys: keys.to_vec(), probabilities: probs.to_vec() });
        return Ok(());
    }
    // Every level, one option included, is asked with an abstain option beside it: a small model
    // judges a relative choice far better than an absolute yes or no, so a bad fit has to beat "none".
    let odds = model.choose(ask(options)?, rdm::inputs! { "item" => item }, "category")?;
    let none = odds.get(NONE).copied().unwrap_or(0.0);
    let mut rated: Vec<(&String, f64)> = options.iter().map(|o| (o, odds.get(o).copied().unwrap_or(0.0))).collect();
    rated.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let best = rated[0].1;
    if none >= best * opts.abstain {
        // Nothing here fits: stop at the parent. At the root, the item ends up Unsorted.
        if !trail.is_empty() {
            found.push(Found { trail: trail.to_vec(), keys: keys.to_vec(), probabilities: probs.to_vec() });
        }
        return Ok(());
    }
    for (option, p) in rated.into_iter().filter(|(_, p)| *p >= best * opts.follow && *p * opts.abstain > none).take(opts.branch) {
        let mut next = trail.to_vec();
        next.push(name(option).to_string());
        let mut next_keys = keys.to_vec();
        next_keys.push(option.clone());
        let mut next_probs = probs.to_vec();
        next_probs.push((p * 1000.0).round() / 1000.0);
        descend(model, tree, item, option, opts, found, &next, &next_keys, &next_probs)?;
    }
    Ok(())
}

pub struct Options {
    pub follow: f64,
    pub branch: usize,
    pub accept: f64,
    /// Stop at the parent when "none of these" is at least this many times as likely as the best category.
    pub abstain: f64,
    pub max_paths: usize,
}

/// Asks whether the item belongs under a category, as a two-option choice. True at `accept` or above.
fn fits(model: &Model, item: &str, category: &str, accept: f64) -> Result<bool, String> {
    let p = model.yes(
        "Does the item in `inputs.item` belong in the category `inputs.category`?",
        "Yes: the item belongs in the category.",
        "No: the item does not belong in the category.",
        "item, category",
        &rdm::inputs! { "item" => item, "category" => category },
    )?;
    Ok(p >= accept)
}

/// Keeps the paths the model agrees with, each cut back to the deepest level that fits. An item no level fits is dropped.
fn confirm(model: &Model, item: &str, mut found: Vec<Found>, opts: &Options) -> Result<Vec<Found>, String> {
    let weight = |f: &Found| f.probabilities.iter().product::<f64>();
    found.sort_by(|a, b| weight(b).partial_cmp(&weight(a)).unwrap_or(std::cmp::Ordering::Equal));
    found.truncate(opts.max_paths);
    let mut known: std::collections::HashMap<String, bool> = std::collections::HashMap::new();
    let mut kept: Vec<Found> = Vec::new();
    for f in found {
        for depth in (1..=f.keys.len()).rev() {
            let key = &f.keys[depth - 1];
            let ok = match known.get(key) {
                Some(ok) => *ok,
                None => {
                    let ok = fits(model, item, key, opts.accept)?;
                    known.insert(key.clone(), ok);
                    ok
                }
            };
            if ok {
                let cut = Found { trail: f.trail[..depth].to_vec(), keys: f.keys[..depth].to_vec(), probabilities: f.probabilities[..depth].to_vec() };
                if !kept.iter().any(|k| k.keys == cut.keys) {
                    kept.push(cut);
                }
                break;
            }
        }
    }
    Ok(kept)
}

pub fn run(model: &Model, tree: &Tree, items: &[Item], opts: &Options) -> Result<Value, String> {
    let mut rows = Vec::new();
    let mut unsorted = 0;
    for (n, item) in items.iter().enumerate() {
        let mut walked = Vec::new();
        descend(model, tree, &item.label, "", opts, &mut walked, &[], &[], &[])?;
        let sorted = confirm(model, &item.label, walked, opts)?;
        let (paths, probabilities): (Vec<Vec<String>>, Vec<Vec<f64>>) = if sorted.is_empty() {
            unsorted += 1;
            (vec![vec![UNSORTED.to_string()]], vec![vec![]])
        } else {
            (sorted.iter().map(|f| f.trail.clone()).collect(), sorted.iter().map(|f| f.probabilities.clone()).collect())
        };
        eprintln!("[{}/{}] {} -> {}", n + 1, items.len(), item.label, paths.iter().map(|p| p.join(SEP)).collect::<Vec<_>>().join(" | "));
        rows.push(json!({ "id": item.id, "label": item.label, "paths": paths, "probabilities": probabilities, "data": item.raw }));
    }
    let all_paths: Vec<Vec<String>> = rows
        .iter()
        .flat_map(|r| r["paths"].as_array().unwrap().iter().map(|p| p.as_array().unwrap().iter().map(|s| s.as_str().unwrap().to_string()).collect()))
        .collect();
    eprintln!("{} items sorted, {} unsorted; {} model calls", items.len() - unsorted, unsorted, model.calls());
    Ok(json!({
        "tree": nodes("All", items.len(), &all_paths),
        "items": rows,
        "summary": { "items": items.len(), "unsorted": unsorted, "calls": model.calls() },
    }))
}

/// The tree of the places items landed: each node counts the items at or below it.
fn nodes(root: &str, total: usize, paths: &[Vec<String>]) -> Value {
    let mut node = Node { name: root.to_string(), count: total, children: Vec::new() };
    for path in paths {
        let mut at = &mut node;
        for part in path {
            let i = match at.children.iter().position(|c| &c.name == part) {
                Some(i) => i,
                None => {
                    at.children.push(Node { name: part.clone(), count: 0, children: Vec::new() });
                    at.children.len() - 1
                }
            };
            at = &mut at.children[i];
            at.count += 1;
        }
    }
    node.to_json()
}

struct Node {
    name: String,
    count: usize,
    children: Vec<Node>,
}

impl Node {
    fn to_json(mut self) -> Value {
        self.children.sort_by(|a, b| (a.name == UNSORTED).cmp(&(b.name == UNSORTED)).then(b.count.cmp(&a.count)).then(a.name.cmp(&b.name)));
        let mut map = Map::new();
        map.insert("name".into(), json!(self.name));
        map.insert("count".into(), json!(self.count));
        map.insert("children".into(), Value::Array(self.children.into_iter().map(Node::to_json).collect()));
        Value::Object(map)
    }
}

pub const MARKER: &str = "/*OFFLOAD_DATA*/null";

pub fn html(template: &str, data: &Value) -> Result<String, String> {
    if !template.contains(MARKER) {
        return Err(format!("The viewer page has no {MARKER} marker."));
    }
    let json = data.to_string().replace("</", "<\\/");
    Ok(template.replacen(MARKER, &json, 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_tree_adds_parents() {
        let tree = parse_text("# header\n\ngid://x/1 : A > B > C\nA > D\nE\n");
        assert_eq!(tree.under(""), ["A", "E"]);
        assert_eq!(tree.under("A"), ["A > B", "A > D"]);
        assert_eq!(tree.under("A > B"), ["A > B > C"]);
        assert_eq!(tree.size(), 5);
    }

    #[test]
    fn json_tree() {
        let value: Value = serde_json::from_str(r#"{"Pets": {"Cats": ["Beds", "Toys"], "Dogs": {}}, "Tools": null}"#).unwrap();
        let mut tree = Tree::new();
        add_json(&mut tree, "", &value);
        assert_eq!(tree.under(""), ["Pets", "Tools"]);
        assert_eq!(tree.under("Pets"), ["Pets > Cats", "Pets > Dogs"]);
        assert_eq!(tree.under("Pets > Cats"), ["Pets > Cats > Beds", "Pets > Cats > Toys"]);
    }

    #[test]
    fn counts_and_marker() {
        let paths = vec![vec!["A".to_string(), "B".to_string()], vec!["A".to_string()], vec!["Unsorted".to_string()]];
        let value = nodes("All", 3, &paths);
        assert_eq!(value["children"][0]["name"], "A");
        assert_eq!(value["children"][0]["count"], 2);
        assert_eq!(value["children"][1]["name"], "Unsorted");
        let page = html("<script>const d = /*OFFLOAD_DATA*/null;</script>", &json!({"x": "</script>"})).unwrap();
        assert!(page.contains(r#"<\/script>"#) && !page.contains("null;"));
        assert!(html("nothing", &json!({})).is_err());
    }
}
