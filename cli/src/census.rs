use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

#[derive(Default, Clone)]
pub struct Filters {
    pub include_ext: Vec<String>,
    pub exclude_ext: Vec<String>,
    pub min_bytes: Option<u64>,
    pub max_bytes: Option<u64>,
    /// Seconds since the epoch: keep files modified at or after it.
    pub newer: Option<i64>,
    /// Seconds since the epoch: keep files modified before it.
    pub older: Option<i64>,
}

pub struct Record {
    pub path: String,
    pub name: String,
    pub ext: String,
    pub bytes: u64,
    pub modified: String,
    pub sha256_16: Option<String>,
    pub kind: &'static str,
}

impl Record {
    pub fn to_json(&self) -> Value {
        json!({
            "path": self.path, "name": self.name, "ext": self.ext, "bytes": self.bytes,
            "modified": self.modified, "sha256_16": self.sha256_16, "kind": self.kind,
        })
    }
}

pub struct Dropped {
    pub record: Record,
    pub reason: String,
    pub duplicate_of: Option<String>,
}

pub struct Census {
    pub kept: Vec<Record>,
    pub dropped: Vec<Dropped>,
}

pub fn kind_of(ext: &str) -> &'static str {
    match ext {
        "doc" | "docx" | "pdf" | "rtf" | "odt" | "pages" => "document",
        "xls" | "xlsx" | "xlsm" | "csv" | "tsv" | "ods" | "numbers" => "sheet",
        "ppt" | "pptx" | "key" | "odp" => "slides",
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "tif" | "tiff" | "webp" | "heic" | "svg" => "image",
        "mp3" | "wav" | "m4a" | "aac" | "flac" | "ogg" | "wma" => "audio",
        "mp4" | "mov" | "avi" | "mkv" | "wmv" | "webm" | "m4v" => "video",
        "eml" | "msg" | "mbox" | "pst" | "ost" => "mail",
        "txt" | "md" | "markdown" | "json" | "xml" | "yaml" | "yml" | "log" | "html" | "htm" => "text",
        "zip" | "7z" | "rar" | "tar" | "gz" | "tgz" | "bz2" | "xz" => "archive",
        _ => "other",
    }
}

pub fn is_temp(name: &str) -> bool {
    let lower = name.to_lowercase();
    name.starts_with("~$")
        || name.starts_with(".~")
        || lower.ends_with(".tmp")
        || lower == "thumbs.db"
        || lower == ".ds_store"
        || lower == "desktop.ini"
}

/// The filter that rejects a file, as a reason, or None when it passes.
pub fn filter_reason(ext: &str, bytes: u64, modified: i64, f: &Filters) -> Option<&'static str> {
    if !f.include_ext.is_empty() && !f.include_ext.iter().any(|e| e == ext) {
        return Some("filter:ext");
    }
    if f.exclude_ext.iter().any(|e| e == ext) {
        return Some("filter:ext");
    }
    if f.min_bytes.is_some_and(|n| bytes < n) {
        return Some("filter:min_bytes");
    }
    if f.max_bytes.is_some_and(|n| bytes > n) {
        return Some("filter:max_bytes");
    }
    if f.newer.is_some_and(|t| modified < t) {
        return Some("filter:newer");
    }
    if f.older.is_some_and(|t| modified >= t) {
        return Some("filter:older");
    }
    None
}

pub fn walk(root: &Path, files: &mut Vec<PathBuf>, unreadable: &mut Vec<(PathBuf, String)>) {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) => {
            unreadable.push((root.to_path_buf(), error.to_string()));
            return;
        }
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        let Ok(meta) = fs::symlink_metadata(&path) else { continue };
        if meta.is_dir() {
            walk(&path, files, unreadable);
        } else if meta.is_file() {
            files.push(path);
        }
    }
}

pub fn hash16(path: &Path) -> std::io::Result<String> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1 << 20];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }
    let digest = hasher.finalize();
    Ok(digest.iter().take(8).map(|b| format!("{b:02x}")).collect())
}

pub fn run(folder: &Path, filters: &Filters) -> Result<Census, String> {
    if !folder.is_dir() {
        return Err(format!("{} is not a folder.", folder.display()));
    }
    let mut files = Vec::new();
    let mut unreadable = Vec::new();
    walk(folder, &mut files, &mut unreadable);

    let mut census = Census { kept: Vec::new(), dropped: Vec::new() };
    let mut seen: HashMap<(u64, String), String> = HashMap::new();
    for path in files {
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        let shown = std::path::absolute(&path).unwrap_or_else(|_| path.clone()).to_string_lossy().into_owned();
        let (bytes, stamp) = match fs::metadata(&path) {
            Ok(meta) => (meta.len(), epoch_seconds(meta.modified().ok())),
            Err(_) => (0, 0),
        };
        let mut record = Record {
            path: shown, name: name.clone(), ext: ext.clone(), bytes,
            modified: iso(stamp), sha256_16: None, kind: kind_of(&ext),
        };
        let reason = if is_temp(&name) {
            Some("temp")
        } else if bytes == 0 {
            Some("empty")
        } else {
            filter_reason(&ext, bytes, stamp, filters)
        };
        if let Some(reason) = reason {
            census.dropped.push(Dropped { record, reason: reason.to_string(), duplicate_of: None });
            continue;
        }
        match hash16(&path) {
            Ok(h) => record.sha256_16 = Some(h),
            Err(error) => {
                census.dropped.push(Dropped { record, reason: format!("unreadable: {error}"), duplicate_of: None });
                continue;
            }
        }
        let key = (bytes, record.sha256_16.clone().unwrap_or_default());
        if let Some(first) = seen.get(&key) {
            let first = first.clone();
            census.dropped.push(Dropped { record, reason: "duplicate".into(), duplicate_of: Some(first) });
            continue;
        }
        seen.insert(key, record.path.clone());
        census.kept.push(record);
    }
    for (path, error) in unreadable {
        let record = Record {
            path: path.to_string_lossy().into_owned(),
            name: path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            ext: String::new(), bytes: 0, modified: iso(0), sha256_16: None, kind: "other",
        };
        census.dropped.push(Dropped { record, reason: format!("unreadable: {error}"), duplicate_of: None });
    }
    Ok(census)
}

pub fn dropped_json(d: &Dropped) -> Value {
    let mut value = d.record.to_json();
    if let Value::Object(map) = &mut value {
        map.insert("reason".into(), json!(d.reason));
        if let Some(of) = &d.duplicate_of {
            map.insert("duplicate_of".into(), json!(of));
        }
    }
    value
}

pub fn summary(census: &Census) -> Value {
    let mut by_kind: Map<String, Value> = Map::new();
    let mut by_reason: Map<String, Value> = Map::new();
    for r in &census.kept {
        let n = by_kind.get(r.kind).and_then(Value::as_u64).unwrap_or(0) + 1;
        by_kind.insert(r.kind.to_string(), json!(n));
    }
    for d in &census.dropped {
        let n = by_reason.get(&d.reason).and_then(Value::as_u64).unwrap_or(0) + 1;
        by_reason.insert(d.reason.clone(), json!(n));
    }
    json!({
        "scanned": census.kept.len() + census.dropped.len(),
        "kept": census.kept.len(),
        "dropped": census.dropped.len(),
        "by_kind": by_kind,
        "by_reason": by_reason,
    })
}

fn epoch_seconds(time: Option<SystemTime>) -> i64 {
    match time.map(|t| t.duration_since(UNIX_EPOCH)) {
        Some(Ok(d)) => d.as_secs() as i64,
        Some(Err(e)) => -(e.duration().as_secs() as i64),
        None => 0,
    }
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

pub fn iso(seconds: i64) -> String {
    let days = seconds.div_euclid(86400);
    let rest = seconds.rem_euclid(86400);
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rest / 3600, rest % 3600 / 60, rest % 60)
}

/// Parses YYYY-MM-DD as midnight UTC, in seconds since the epoch.
pub fn parse_date(text: &str) -> Result<i64, String> {
    let bad = || format!("{text:?} is not a date; write it as YYYY-MM-DD.");
    let parts: Vec<&str> = text.trim().split('-').collect();
    if parts.len() != 3 {
        return Err(bad());
    }
    let n: Vec<i64> = parts.iter().map(|p| p.parse::<i64>().map_err(|_| bad())).collect::<Result<_, _>>()?;
    if !(1..=12).contains(&n[1]) || !(1..=31).contains(&n[2]) {
        return Err(bad());
    }
    Ok(days_from_civil(n[0], n[1], n[2]) * 86400)
}

pub fn parse_exts(list: &[String]) -> Vec<String> {
    list.iter()
        .flat_map(|s| s.split(','))
        .map(|s| s.trim().trim_start_matches('.').to_lowercase())
        .filter(|s| !s.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("offload-census-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn kinds_by_extension() {
        assert_eq!(kind_of("pdf"), "document");
        assert_eq!(kind_of("xlsx"), "sheet");
        assert_eq!(kind_of("pptx"), "slides");
        assert_eq!(kind_of("png"), "image");
        assert_eq!(kind_of("mp3"), "audio");
        assert_eq!(kind_of("mp4"), "video");
        assert_eq!(kind_of("eml"), "mail");
        assert_eq!(kind_of("md"), "text");
        assert_eq!(kind_of("zip"), "archive");
        assert_eq!(kind_of("xyz"), "other");
    }

    #[test]
    fn temp_names() {
        for name in ["~$report.docx", ".~lock.a#", "a.tmp", "A.TMP", "Thumbs.db", ".DS_Store", "desktop.ini"] {
            assert!(is_temp(name), "{name}");
        }
        assert!(!is_temp("report.docx"));
        assert!(!is_temp("tmp.txt"));
    }

    #[test]
    fn dates_round_trip() {
        let t = parse_date("2024-02-29").unwrap();
        assert_eq!(iso(t), "2024-02-29T00:00:00Z");
        assert_eq!(parse_date("1970-01-01").unwrap(), 0);
        assert!(parse_date("2024/02/29").is_err());
        assert!(parse_date("2024-13-01").is_err());
    }

    #[test]
    fn user_filters() {
        let f = Filters {
            include_ext: vec!["pdf".into()],
            min_bytes: Some(10),
            max_bytes: Some(100),
            newer: Some(1000),
            older: Some(2000),
            ..Filters::default()
        };
        assert_eq!(filter_reason("docx", 50, 1500, &f), Some("filter:ext"));
        assert_eq!(filter_reason("pdf", 5, 1500, &f), Some("filter:min_bytes"));
        assert_eq!(filter_reason("pdf", 500, 1500, &f), Some("filter:max_bytes"));
        assert_eq!(filter_reason("pdf", 50, 500, &f), Some("filter:newer"));
        assert_eq!(filter_reason("pdf", 50, 2500, &f), Some("filter:older"));
        assert_eq!(filter_reason("pdf", 50, 1500, &f), None);
        let g = Filters { exclude_ext: vec!["pdf".into()], ..Filters::default() };
        assert_eq!(filter_reason("pdf", 50, 1500, &g), Some("filter:ext"));
    }

    #[test]
    fn folder_rules() {
        let dir = scratch("rules");
        fs::create_dir_all(dir.join("sub")).unwrap();
        fs::write(dir.join("a.txt"), "same").unwrap();
        fs::write(dir.join("sub").join("b.txt"), "same").unwrap();
        fs::write(dir.join("empty.pdf"), "").unwrap();
        fs::write(dir.join("~$draft.docx"), "x").unwrap();
        fs::write(dir.join("Thumbs.db"), "x").unwrap();
        fs::write(dir.join("sheet.xlsx"), "numbers").unwrap();
        let census = run(&dir, &Filters::default()).unwrap();
        let names: Vec<&str> = census.kept.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, vec!["a.txt", "sheet.xlsx"]);
        let reasons: HashMap<&str, &str> = census.dropped.iter().map(|d| (d.record.name.as_str(), d.reason.as_str())).collect();
        assert_eq!(reasons["b.txt"], "duplicate");
        assert_eq!(reasons["empty.pdf"], "empty");
        assert_eq!(reasons["~$draft.docx"], "temp");
        assert_eq!(reasons["Thumbs.db"], "temp");
        assert_eq!(census.kept[0].sha256_16.as_ref().unwrap().len(), 16);
        let _ = fs::remove_dir_all(&dir);
    }
}
