// Copies the viewer page next to the build so the binary can embed it.
// Looks for cli/viewer-template.html first, then ../viewer/columns.html.
// With neither, a debug build writes an empty file and `--html` is skipped at run time;
// a release build stops, so a shipped program always carries the viewer.
// Paths hang off CARGO_MANIFEST_DIR, so the working directory does not matter.
use std::{env, fs, path::PathBuf};

fn main() {
    let here = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let candidates = [here.join("viewer-template.html"), here.join("../viewer/columns.html")];
    let mut page = String::new();
    for path in &candidates {
        println!("cargo:rerun-if-changed={}", path.display());
        if page.is_empty() {
            if let Ok(text) = fs::read_to_string(path) {
                page = text;
            }
        }
    }
    println!("cargo:rerun-if-changed=build.rs");
    if page.is_empty() && env::var("PROFILE").is_ok_and(|p| p == "release") {
        panic!("viewer/columns.html was not found next to cli/, so the release build has no viewer page.");
    }
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("viewer.html");
    fs::write(out, page).unwrap();
}
