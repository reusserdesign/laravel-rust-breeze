//! Embeds the files in `stubs/` that the installer writes into applications.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    println!("cargo::rerun-if-changed=stubs");

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("stubs");
    let mut files = Vec::new();
    collect(&root, &mut files);
    files.sort();

    let mut out = String::from("&[\n");
    for file in files {
        let name = file.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
        writeln!(out, "    ({name:?}, include_bytes!({:?})),", file.display().to_string()).unwrap();
    }
    out.push(']');

    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("stubs.rs"), out).unwrap();
}

fn collect(directory: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        println!("cargo::rerun-if-changed={}", path.display());
        if path.is_dir() {
            collect(&path, files);
        } else {
            files.push(path);
        }
    }
}
