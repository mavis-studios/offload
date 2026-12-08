mod census;
mod check;
mod compact;
mod kitcheck;
mod find;
mod items;
mod model;
mod sort;

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use serde_json::{Value, json};

const VIEWER: &str = include_str!(concat!(env!("OUT_DIR"), "/viewer.html"));

#[derive(Parser)]
#[command(name = "offload", about = "Moves routine work off Claude onto a small local decision model.", disable_version_flag = true)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List a folder's files as plain records. No model is used.
    Census {
        folder: PathBuf,
        /// Keep only these extensions (comma separated, e.g. pdf,docx).
        #[arg(long, value_delimiter = ',')]
        include_ext: Vec<String>,
        /// Drop these extensions.
        #[arg(long, value_delimiter = ',')]
        exclude_ext: Vec<String>,
        #[arg(long)]
        min_bytes: Option<u64>,
        #[arg(long)]
        max_bytes: Option<u64>,
        /// Keep files modified on or after this date (YYYY-MM-DD, UTC).
        #[arg(long)]
        newer: Option<String>,
        /// Keep files modified before this date (YYYY-MM-DD, UTC).
        #[arg(long)]
        older: Option<String>,
        /// Where to write the kept records (JSON Lines). Dropped records go to <out>.dropped.jsonl.
        #[arg(long)]
        out: PathBuf,
    },
    /// Sort items into a category tree, one walk down the tree per item.
    Sort {
        #[arg(long)]
        items: PathBuf,
        /// One path per line with " > " between levels, or a nested JSON object.
        #[arg(long)]
        tree: PathBuf,
        /// The field of each item to sort by.
        #[arg(long, default_value = "name")]
        field: String,
        #[arg(long)]
        out: Option<PathBuf>,
        /// Also write a self-contained HTML viewer.
        #[arg(long)]
        html: Option<PathBuf>,
        /// Follow every category at least this fraction as likely as the likeliest.
        #[arg(long, default_value_t = 0.5)]
        follow: f64,
        /// Follow at most this many categories at each level.
        #[arg(long, default_value_t = 3)]
        branch: usize,
        /// Keep a placement only if the model agrees at least this strongly that the item belongs there.
        #[arg(long, default_value_t = 0.5)]
        accept: f64,
        /// Stop at the parent when "none of these" is at least this many times as likely as the best category. Higher sorts more items, lower makes fewer mistakes.
        #[arg(long, default_value_t = 1.5)]
        abstain: f64,
        /// Check at most this many placements per item.
        #[arg(long, default_value_t = 4)]
        max_paths: usize,
    },
    /// Find the smallest passage of a text file that answers a question.
    Find {
        #[arg(long)]
        text: PathBuf,
        #[arg(long)]
        question: String,
        /// Stop cutting a passage in half at this many lines.
        #[arg(long, default_value_t = 1)]
        min_lines: usize,
        /// Give up after this many model calls.
        #[arg(long, default_value_t = 300)]
        max_calls: usize,
    },
    /// Check each item against a rule written in plain words: pass, fail or unsure.
    Check {
        #[arg(long)]
        items: PathBuf,
        #[arg(long, default_value = "name")]
        field: String,
        #[arg(long)]
        rule: String,
        /// Pass at or above this probability, fail at or below one minus it, unsure between.
        #[arg(long, default_value_t = 0.7)]
        threshold: f64,
    },
    /// Hooks that keep every user order across Claude Code's auto-compaction.
    Compact {
        #[command(subcommand)]
        step: Step,
    },
    /// Report whether a managed-settings policy blocks user hooks (allowManagedHooksOnly).
    KitCheck,
    /// Print the version.
    Version,
}

#[derive(Subcommand)]
enum Step {
    /// PreCompact hook: reads the hook JSON on stdin, writes the pins file, prints summary instructions.
    Pre,
    /// SessionStart hook (matcher "compact"): prints the saved orders as additionalContext JSON.
    Restore,
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("offload: {message}");
            ExitCode::from(2)
        }
    }
}

fn print(value: &Value) {
    println!("{}", serde_json::to_string_pretty(value).unwrap());
}

fn write(path: &PathBuf, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|e| format!("Cannot write {}: {e}", path.display()))
}

fn run(cli: Cli) -> Result<(), String> {
    match cli.command {
        Command::Version => {
            println!("offload {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Command::Census { folder, include_ext, exclude_ext, min_bytes, max_bytes, newer, older, out } => {
            let filters = census::Filters {
                include_ext: census::parse_exts(&include_ext),
                exclude_ext: census::parse_exts(&exclude_ext),
                min_bytes,
                max_bytes,
                newer: newer.as_deref().map(census::parse_date).transpose()?,
                older: older.as_deref().map(census::parse_date).transpose()?,
            };
            let result = census::run(&folder, &filters)?;
            let kept: String = result.kept.iter().map(|r| format!("{}\n", r.to_json())).collect();
            let dropped: String = result.dropped.iter().map(|d| format!("{}\n", census::dropped_json(d))).collect();
            let mut dropped_path = out.clone().into_os_string();
            dropped_path.push(".dropped.jsonl");
            let dropped_path = PathBuf::from(dropped_path);
            write(&out, &kept)?;
            write(&dropped_path, &dropped)?;
            let mut summary = census::summary(&result);
            summary["out"] = json!(out.display().to_string());
            summary["dropped_out"] = json!(dropped_path.display().to_string());
            eprintln!(
                "{} files: {} kept, {} dropped. Kept records: {}. Dropped records: {}.",
                summary["scanned"], summary["kept"], summary["dropped"], out.display(), dropped_path.display()
            );
            print(&summary);
            Ok(())
        }
        Command::Compact { step } => {
            match step {
                Step::Pre => compact::pre(),
                Step::Restore => compact::restore(),
            }
            Ok(())
        }
        Command::KitCheck => {
            print(&kitcheck::run());
            Ok(())
        }
        Command::Sort { items, tree, field, out, html, follow, branch, accept, abstain, max_paths } => {
            let list = items::read(&items, &field)?;
            let tree = sort::read_tree(&tree)?;
            let model = model::Model::from_env();
            eprintln!("Sorting {} items into {} categories with {} at {}.", list.len(), tree.size(), model.name, model.url);
            let sorted = sort::run(&model, &tree, &list, &sort::Options { follow, branch, accept, abstain, max_paths })?;
            if let Some(path) = html {
                if VIEWER.is_empty() {
                    eprintln!("offload: this build has no viewer page, so --html was skipped.");
                } else {
                    write(&path, &sort::html(VIEWER, &sorted)?)?;
                    eprintln!("Viewer written to {}.", path.display());
                }
            }
            match out {
                Some(path) => {
                    write(&path, &serde_json::to_string_pretty(&sorted).unwrap())?;
                    let mut summary = sorted["summary"].clone();
                    summary["out"] = json!(path.display().to_string());
                    print(&summary);
                }
                None => print(&sorted),
            }
            Ok(())
        }
        Command::Find { text, question, min_lines, max_calls } => {
            let body = fs::read_to_string(&text).map_err(|e| format!("Cannot read {}: {e}", text.display()))?;
            let model = model::Model::from_env();
            print(&find::run(&model, &body, &question, min_lines, max_calls)?);
            Ok(())
        }
        Command::Check { items, field, rule, threshold } => {
            if !(0.5..=1.0).contains(&threshold) {
                return Err("--threshold must be between 0.5 and 1.".into());
            }
            let list = items::read(&items, &field)?;
            let model = model::Model::from_env();
            print(&check::run(&model, &list, &rule, threshold)?);
            Ok(())
        }
    }
}
