//! Discover guide pages so every Rust example is checked by rustdoc.

use std::{env, fs, io, path::Path};

fn guides(directory: &Path, output: &mut String, count: &mut usize) -> io::Result<()> {
    let mut entries = fs::read_dir(directory)?.collect::<io::Result<Vec<_>>>()?;
    entries.sort_by_key(std::fs::DirEntry::path);
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            guides(&path, output, count)?;
        } else if path.extension().is_some_and(|extension| extension == "md") {
            output.push_str(&format!(
                "#[doc = include_str!({:?})] mod guide_{} {{}}\n",
                path, count
            ));
            *count += 1;
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=docs");
    let root = env::var("CARGO_MANIFEST_DIR")?;
    let mut output = String::new();
    guides(&Path::new(&root).join("docs"), &mut output, &mut 0)?;
    fs::write(Path::new(&env::var("OUT_DIR")?).join("guides.rs"), output)?;
    Ok(())
}
