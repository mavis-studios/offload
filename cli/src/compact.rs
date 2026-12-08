use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// Claude Code cuts hook output at 10,000 characters; stay under it.
pub const CAP: usize = 9_500;
const KEEP_FILES: usize = 20;
const PREFIXES: [&str; 12] = [
    "<system-reminder",
    "<command-name>",
    "<command-message>",
    "<local-command",
    "<task-notification",
    "<user-prompt-submit-hook",
    "Stop hook feedback",
    "Caveat:",
    "[Request interrupted",
    "Another Claude session sent a message",
    "This session is being continued",
    "<bash-",
];

pub struct Order {
    pub timestamp: String,
    pub text: String,
}

pub struct Pins {
    pub session_id: String,
    pub trigger: String,
    pub orders: Vec<Order>,
    pub files: Vec<String>,
    pub background: Vec<(String, String)>,
}

fn user_text(entry: &Value) -> Option<String> {
    if entry.get("type")?.as_str()? != "user" {
        return None;
    }
    let flag = |k: &str| entry.get(k).and_then(Value::as_bool).unwrap_or(false);
    if flag("isMeta") || flag("isSidechain") || flag("isCompactSummary") || flag("isVisibleInTranscriptOnly") {
        return None;
    }
    if entry.get("toolUseResult").is_some() || entry.get("hookText").is_some() {
        return None;
    }
    if let Some(origin) = entry.get("origin") {
        if origin.get("kind").and_then(Value::as_str) != Some("human") {
            return None;
        }
    }
    let content = entry.get("message")?.get("content")?;
    let text = match content {
        Value::String(s) => s.clone(),
        Value::Array(blocks) => {
            if blocks.iter().any(|b| b.get("type").and_then(Value::as_str) == Some("tool_result")) {
                return None;
            }
            blocks
                .iter()
                .filter(|b| b.get("type").and_then(Value::as_str) == Some("text"))
                .filter_map(|b| b.get("text").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join("\n")
        }
        _ => return None,
    };
    let trimmed = text.trim();
    if trimmed.is_empty() || PREFIXES.iter().any(|p| trimmed.starts_with(p)) {
        return None;
    }
    Some(text)
}

/// Every text a user-role line carries, of any kind, to look for task notices.
fn any_text(entry: &Value) -> String {
    match entry.get("message").and_then(|m| m.get("content")) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(blocks)) => blocks
            .iter()
            .map(|b| match b.get("type").and_then(Value::as_str) {
                Some("text") => b.get("text").and_then(Value::as_str).unwrap_or("").to_string(),
                Some("tool_result") => match b.get("content") {
                    Some(Value::String(s)) => s.clone(),
                    Some(Value::Array(inner)) => inner.iter().filter_map(|i| i.get("text").and_then(Value::as_str)).collect::<Vec<_>>().join("\n"),
                    _ => String::new(),
                },
                _ => String::new(),
            })
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

fn between<'a>(text: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let start = text.find(open)? + open.len();
    let end = text[start..].find(close)? + start;
    Some(text[start..end].trim())
}

pub fn build_pins(log: &str, session_id: &str, trigger: &str) -> Pins {
    let mut pins = Pins { session_id: session_id.into(), trigger: trigger.into(), orders: vec![], files: vec![], background: vec![] };
    let mut started: Vec<(String, String)> = Vec::new(); // (tool_use id, description)
    let mut task_of: HashMap<String, String> = HashMap::new(); // tool_use id -> task id
    let mut finished: Vec<String> = Vec::new();
    for line in log.lines() {
        let Ok(entry) = serde_json::from_str::<Value>(line) else { continue };
        match entry.get("type").and_then(Value::as_str) {
            Some("user") => {
                if let Some(text) = user_text(&entry) {
                    let timestamp = entry.get("timestamp").and_then(Value::as_str).unwrap_or("").to_string();
                    pins.orders.push(Order { timestamp, text });
                }
                let text = any_text(&entry);
                if let Some(id) = between(&text, "<task-id>", "</task-id>") {
                    if between(&text, "<status>", "</status>").is_some_and(|s| s != "running") {
                        finished.push(id.to_string());
                    }
                }
                if let Some(Value::Array(blocks)) = entry.get("message").and_then(|m| m.get("content")) {
                    for b in blocks.iter().filter(|b| b.get("type").and_then(Value::as_str) == Some("tool_result")) {
                        let Some(use_id) = b.get("tool_use_id").and_then(Value::as_str) else { continue };
                        let text = any_text(&json!({"message": {"content": [b]}}));
                        if let Some(at) = text.find("ID: ") {
                            let id: String = text[at + 4..].chars().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '-').collect();
                            if !id.is_empty() {
                                task_of.insert(use_id.to_string(), id);
                            }
                        }
                    }
                }
            }
            Some("assistant") => {
                let Some(Value::Array(blocks)) = entry.get("message").and_then(|m| m.get("content")) else { continue };
                for b in blocks.iter().filter(|b| b.get("type").and_then(Value::as_str) == Some("tool_use")) {
                    let name = b.get("name").and_then(Value::as_str).unwrap_or("");
                    let input = b.get("input").cloned().unwrap_or(Value::Null);
                    if matches!(name, "Edit" | "Write" | "MultiEdit" | "NotebookEdit") {
                        if let Some(path) = input.get("file_path").or_else(|| input.get("notebook_path")).and_then(Value::as_str) {
                            pins.files.retain(|f| f != path);
                            pins.files.push(path.to_string());
                        }
                    }
                    if input.get("run_in_background").and_then(Value::as_bool) == Some(true) {
                        let what = input.get("description").or_else(|| input.get("command")).or_else(|| input.get("prompt")).and_then(Value::as_str).unwrap_or(name);
                        let what: String = what.chars().take(160).collect();
                        started.push((b.get("id").and_then(Value::as_str).unwrap_or("").to_string(), what));
                    }
                }
            }
            _ => {}
        }
    }
    let skip = pins.files.len().saturating_sub(KEEP_FILES);
    pins.files.drain(..skip);
    for (use_id, what) in started {
        let task = task_of.get(&use_id).cloned().unwrap_or_else(|| use_id.clone());
        if !finished.contains(&task) {
            pins.background.push((task, what));
        }
    }
    pins
}

pub fn pins_json(pins: &Pins, log_path: &str) -> Value {
    json!({
        "version": 1,
        "session_id": pins.session_id,
        "transcript_path": log_path,
        "trigger": pins.trigger,
        "orders": pins.orders.iter().map(|o| json!({"timestamp": o.timestamp, "text": o.text})).collect::<Vec<_>>(),
        "files_touched": pins.files,
        "open_background": pins.background.iter().map(|(id, what)| json!({"task_id": id, "description": what})).collect::<Vec<_>>(),
    })
}

fn open_work(files: &[String], background: &[(String, String)]) -> String {
    let mut out = String::new();
    if !files.is_empty() {
        out.push_str("Files edited or written lately (newest last):\n");
        for f in files {
            out.push_str(&format!("- {f}\n"));
        }
    }
    if !background.is_empty() {
        out.push_str("Background tasks with no completion notice:\n");
        for (id, what) in background {
            out.push_str(&format!("- {id}: {what}\n"));
        }
    }
    if out.is_empty() {
        out.push_str("None recorded.\n");
    }
    out
}

/// Takes as many of the newest orders as fit in `room` characters, and returns them oldest first.
fn fit_orders(orders: &[Order], room: usize) -> (Vec<String>, usize) {
    let mut lines: Vec<String> = Vec::new();
    let mut used = 0;
    for (n, o) in orders.iter().enumerate().rev() {
        let mut line = format!("{}. [{}] {}\n", n + 1, o.timestamp, o.text);
        let cost = line.chars().count();
        if used + cost > room {
            if lines.is_empty() {
                let keep = room.saturating_sub(60);
                line = format!("{} [cut here; full text in the pins file]\n", line.chars().take(keep).collect::<String>());
            } else {
                break;
            }
        }
        used += line.chars().count();
        lines.push(line);
    }
    let dropped = orders.len() - lines.len();
    lines.reverse();
    (lines, dropped)
}

pub fn instructions(pins: &Pins, pins_path: &str) -> String {
    let head = "Write the summary so the work can go on without the lost turns. Rules:\n\
        1. Keep every user order below word for word under a heading ORDERS, oldest first. Do not shorten or merge them.\n\
        2. Under OPEN WORK, list what is not finished: tasks started and not done, background tasks still running, and files being edited.\n\
        3. Drop tool output bodies. Keep at most one line per tool call.\n\n";
    let tail = format!("\nOPEN WORK as recorded:\n{}", open_work(&pins.files, &pins.background));
    let fixed = head.chars().count() + tail.chars().count() + 300;
    let (lines, dropped) = fit_orders(&pins.orders, CAP.saturating_sub(fixed));
    let note = if dropped > 0 {
        format!("({dropped} older orders are not listed here; they are saved in {pins_path} and come back after compaction.)\n")
    } else {
        String::new()
    };
    format!("{head}ORDERS (verbatim):\n{note}{}{tail}", lines.concat())
}

pub fn restore_context(pins: &Value, pins_path: &str) -> String {
    let orders: Vec<Order> = pins["orders"]
        .as_array()
        .map(|a| a.iter().map(|o| Order { timestamp: o["timestamp"].as_str().unwrap_or("").into(), text: o["text"].as_str().unwrap_or("").into() }).collect())
        .unwrap_or_default();
    let files: Vec<String> = pins["files_touched"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default();
    let background: Vec<(String, String)> = pins["open_background"]
        .as_array()
        .map(|a| a.iter().map(|v| (v["task_id"].as_str().unwrap_or("").to_string(), v["description"].as_str().unwrap_or("").to_string())).collect())
        .unwrap_or_default();
    let work = open_work(&files, &background);
    let rule = "RULE: acknowledge each order before other work.\n";
    let fixed = work.chars().count() + rule.len() + 300;
    let (lines, dropped) = fit_orders(&orders, CAP.saturating_sub(fixed));
    let note = if dropped > 0 { format!("({dropped} older orders are in {pins_path}; read it.)\n") } else { String::new() };
    format!("ORDERS (every user order, verbatim, oldest first):\n{note}{}\nOPEN WORK:\n{work}\n{rule}", lines.concat())
}

pub fn pins_path_for(log_path: &Path) -> PathBuf {
    let stem = log_path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "session".into());
    log_path.with_file_name(format!("{stem}.offload-pins.json"))
}

fn read_stdin() -> Value {
    let mut text = String::new();
    let _ = std::io::stdin().read_to_string(&mut text);
    serde_json::from_str(&text).unwrap_or(Value::Null)
}

/// Hooks must never block compaction: every failure is a note on stderr and an exit of 0.
pub fn pre() {
    let input = read_stdin();
    let Some(path) = input["transcript_path"].as_str() else {
        eprintln!("offload compact pre: no transcript_path on stdin.");
        return;
    };
    let log = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => return eprintln!("offload compact pre: cannot read {path}: {e}"),
    };
    let pins = build_pins(&log, input["session_id"].as_str().unwrap_or(""), input["trigger"].as_str().unwrap_or(""));
    let pins_path = pins_path_for(Path::new(path));
    if let Err(e) = fs::write(&pins_path, serde_json::to_string_pretty(&pins_json(&pins, path)).unwrap()) {
        eprintln!("offload compact pre: cannot write {}: {e}", pins_path.display());
    }
    let mut text = instructions(&pins, &pins_path.to_string_lossy());
    if let Some(custom) = input["custom_instructions"].as_str() {
        let extra = format!("\nThe user also asked: {custom}\n");
        if text.chars().count() + extra.chars().count() < 9_900 {
            text.push_str(&extra);
        }
    }
    print!("{text}");
    eprintln!("offload compact pre: {} orders pinned to {}.", pins.orders.len(), pins_path.display());
}

pub fn restore() {
    let input = read_stdin();
    let found = if let Some(path) = input["transcript_path"].as_str() {
        Some(pins_path_for(Path::new(path)))
    } else {
        input["session_id"].as_str().and_then(find_by_session)
    };
    let Some(path) = found else {
        return eprintln!("offload compact restore: no transcript_path or session_id on stdin.");
    };
    let Ok(text) = fs::read_to_string(&path) else {
        return eprintln!("offload compact restore: no pins file at {}.", path.display());
    };
    let Ok(pins) = serde_json::from_str::<Value>(&text) else {
        return eprintln!("offload compact restore: {} is not valid JSON.", path.display());
    };
    let context = restore_context(&pins, &path.to_string_lossy());
    println!("{}", json!({"hookSpecificOutput": {"hookEventName": "SessionStart", "additionalContext": context}}));
}

fn find_by_session(session: &str) -> Option<PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    let projects = PathBuf::from(home).join(".claude").join("projects");
    for entry in fs::read_dir(projects).ok()?.flatten() {
        let candidate = entry.path().join(format!("{session}.offload-pins.json"));
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> String {
        let lines = [
            json!({"type":"user","timestamp":"2026-12-07T10:00:00Z","message":{"role":"user","content":"First order: build the sorter."}}),
            json!({"type":"assistant","message":{"content":[{"type":"tool_use","id":"t1","name":"Edit","input":{"file_path":"/work/a.rs"}},{"type":"tool_use","id":"t2","name":"Bash","input":{"command":"cargo build","description":"build it","run_in_background":true}}]}}),
            json!({"type":"user","toolUseResult":{"stdout":"x"},"message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"t1","content":"edited a.rs SECRET-TOOL-BODY-1"}]}}),
            json!({"type":"user","toolUseResult":{},"message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"t2","content":"Command running in background with ID: bg42 SECRET-TOOL-BODY-2"}]}}),
            json!({"type":"user","timestamp":"2026-12-07T10:01:00Z","message":{"role":"user","content":"<system-reminder>SECRET-REMINDER do not echo</system-reminder>"}}),
            json!({"type":"user","timestamp":"2026-12-07T10:02:00Z","message":{"role":"user","content":[{"type":"text","text":"Second order:\nkeep the multi-line text\nexactly."}]}}),
            json!({"type":"assistant","message":{"content":[{"type":"tool_use","id":"t3","name":"Write","input":{"file_path":"/work/b.rs"}}]}}),
            json!({"type":"user","timestamp":"2026-12-07T10:03:00Z","message":{"role":"user","content":"Third order: then check it."}}),
        ];
        lines.iter().map(|l| l.to_string()).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn pre_keeps_the_orders_and_nothing_else() {
        let pins = build_pins(&fixture(), "s1", "auto");
        let texts: Vec<&str> = pins.orders.iter().map(|o| o.text.as_str()).collect();
        assert_eq!(texts, vec!["First order: build the sorter.", "Second order:\nkeep the multi-line text\nexactly.", "Third order: then check it."]);
        assert_eq!(pins.files, vec!["/work/a.rs", "/work/b.rs"]);
        assert_eq!(pins.background, vec![("bg42".to_string(), "build it".to_string())]);
        let out = instructions(&pins, "/tmp/x.offload-pins.json");
        assert!(out.chars().count() < 10_000);
        for order in texts {
            assert!(out.contains(order));
        }
        assert!(!out.contains("SECRET-TOOL-BODY") && !out.contains("SECRET-REMINDER"));
    }

    #[test]
    fn finished_background_task_is_not_open() {
        let mut text = fixture();
        let done = json!({"type":"user","message":{"role":"user","content":"<task-notification><task-id>bg42</task-id><status>completed</status></task-notification>"}});
        text.push('\n');
        text.push_str(&done.to_string());
        assert!(build_pins(&text, "s1", "auto").background.is_empty());
    }

    #[test]
    fn restore_round_trips_the_orders() {
        let pins = build_pins(&fixture(), "s1", "auto");
        let saved = pins_json(&pins, "/t/s1.jsonl");
        let again: Value = serde_json::from_str(&saved.to_string()).unwrap();
        let context = restore_context(&again, "/t/s1.offload-pins.json");
        let mut at = 0;
        for o in &pins.orders {
            let found = context[at..].find(&o.text).expect("order missing or out of order");
            at += found + o.text.len();
            assert!(context.contains(&o.timestamp));
        }
        assert!(context.contains("ORDERS") && context.contains("OPEN WORK") && context.contains("/work/b.rs"));
        assert!(context.contains("acknowledge each order before other work"));
        assert!(!context.contains("SECRET"));
    }

    #[test]
    fn long_history_drops_oldest_from_stdout_only() {
        let mut lines = Vec::new();
        for n in 0..400 {
            lines.push(json!({"type":"user","timestamp":"t","message":{"role":"user","content":format!("order number {n} {}", "x".repeat(80))}}).to_string());
        }
        let pins = build_pins(&lines.join("\n"), "s", "auto");
        assert_eq!(pins.orders.len(), 400);
        let out = instructions(&pins, "/p");
        assert!(out.chars().count() < 10_000);
        assert!(out.contains("order number 399") && !out.contains("order number 0 "));
        assert!(out.contains("older orders are not listed"));
        let saved = pins_json(&pins, "/t");
        assert_eq!(saved["orders"].as_array().unwrap().len(), 400);
        let restored = restore_context(&saved, "/p");
        assert!(restored.chars().count() < 10_000 && restored.contains("order number 399"));
    }
}
