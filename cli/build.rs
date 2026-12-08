// Copies the viewer page next to the build so the binary can embed it.
// Looks for cli/viewer-template.html first, then ../viewer/columns.html.
// With neither, an empty file is written and `--html` is skipped at run time.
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
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("viewer.html");
    fs::write(out, page).unwrap();
}
