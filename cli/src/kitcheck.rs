use std::fs;
use std::path::PathBuf;
use std::process::Command;

use serde_json::{Value, json};

pub fn managed_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("OFFLOAD_MANAGED_DIR") {
        return PathBuf::from(dir);
    }
    if cfg!(target_os = "macos") {
        PathBuf::from("/Library/Application Support/ClaudeCode")
    } else if cfg!(windows) {
        PathBuf::from(r"C:\Program Files\ClaudeCode")
    } else {
        PathBuf::from("/etc/claude-code")
    }
}

/// True when the JSON text turns on allowManagedHooksOnly.
pub fn sets_managed_hooks_only(text: &str) -> bool {
    serde_json::from_str::<Value>(text)
        .ok()
        .and_then(|v| v.get("allowManagedHooksOnly").and_then(Value::as_bool))
        .unwrap_or(false)
}

fn output_of(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).to_string())
}

pub fn run() -> Value {
    let dir = managed_dir();
    let mut files = vec![dir.join("managed-settings.json")];
    if let Ok(read) = fs::read_dir(dir.join("managed-settings.d")) {
        let mut drops: Vec<PathBuf> = read.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
        drops.sort();
        files.extend(drops);
    }
    let mut read_ok = Vec::new();
    let mut unreadable = Vec::new();
    let mut set = false;
    for file in files {
        match fs::read_to_string(&file) {
            Ok(text) => {
                read_ok.push(file.display().to_string());
                set |= sets_managed_hooks_only(&text);
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => unreadable.push(format!("{}: {e}", file.display())),
        }
    }
    let mut other = Vec::new();
    if cfg!(windows) {
        let text = output_of("reg", &["query", r"HKLM\SOFTWARE\Policies\ClaudeCode", "/v", "Settings"]);
        if let Some(text) = &text {
            if let Some(at) = text.find("allowManagedHooksOnly") {
                let after: String = text[at..].chars().skip(21).take(12).collect();
                set |= after.contains("true");
            }
        }
        other.push(json!({"source": "Windows registry HKLM\\SOFTWARE\\Policies\\ClaudeCode", "readable": text.is_some()}));
    } else if cfg!(target_os = "macos") {
        let text = output_of("defaults", &["read", "/Library/Managed Preferences/com.anthropic.claudecode", "allowManagedHooksOnly"]);
        if text.as_deref().map(str::trim) == Some("1") {
            set = true;
        }
        other.push(json!({"source": "macOS managed preferences com.anthropic.claudecode", "readable": text.is_some()}));
    }
    let verdict = if set {
        "BLOCKED: allowManagedHooksOnly is set, so user settings hooks and user mods do not run. The only route is an administrator adding the two hooks to the managed settings."
    } else {
        "OPEN: allowManagedHooksOnly is not set in anything read here. Merge settings-hooks.json into your own settings.json."
    };
    json!({
        "os": std::env::consts::OS,
        "managed_dir": dir.display().to_string(),
        "files_read": read_ok,
        "unreadable": unreadable,
        "other_sources": other,
        "allowManagedHooksOnly": set,
        "verdict": verdict,
        "not_checked": ["server-managed settings set in the Claude admin console", "an MDM profile this program cannot read"],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_flag() {
        assert!(sets_managed_hooks_only(r#"{"allowManagedHooksOnly": true}"#));
        assert!(!sets_managed_hooks_only(r#"{"allowManagedHooksOnly": false}"#));
        assert!(!sets_managed_hooks_only(r#"{"hooks": {}}"#));
        assert!(!sets_managed_hooks_only("not json"));
    }
}
