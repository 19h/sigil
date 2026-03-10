
pub mod dict_train;
pub mod markov_train;
pub mod trigram_select;

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::taxonomy::IsaId;

pub fn load_corpus_from_dir(root: impl AsRef<Path>) -> io::Result<BTreeMap<IsaId, Vec<Vec<u8>>>> {
    let root = root.as_ref();
    let mut corpus = BTreeMap::<IsaId, Vec<Vec<u8>>>::new();

    if !root.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("corpus directory does not exist: {}", root.display()),
        ));
    }

    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let Some(isa) = IsaId::from_str(name) else {
            continue;
        };

        let mut samples = Vec::new();
        walk_sample_files(&path, &mut samples)?;
        if !samples.is_empty() {
            corpus.insert(isa, samples);
        }
    }

    Ok(corpus)
}

fn walk_sample_files(dir: &Path, out: &mut Vec<Vec<u8>>) -> io::Result<()> {
    let mut stack = vec![PathBuf::from(dir)];
    while let Some(path) = stack.pop() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let child = entry.path();
            if child.is_dir() {
                stack.push(child);
                continue;
            }
            let ext = child.extension().and_then(|ext| ext.to_str()).unwrap_or_default();
            if matches!(ext, "bin" | "text" | "bytes" | "raw" | "blob") || ext.is_empty() {
                out.push(fs::read(&child)?);
            }
        }
    }
    Ok(())
}
