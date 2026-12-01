//! Raw scenario file loading, before deserialization.

use std::fs;
use std::io;
use std::path::PathBuf;

/// A file kept with its path so CSV parsing can dispatch on the filename.
#[derive(Debug)]
pub struct RawFile {
    pub path: PathBuf,
    pub content: String,
}

/// Reads every requested file, preserving order so callers can index results.
pub fn read_files(paths: &[PathBuf]) -> io::Result<Vec<RawFile>> {
    paths
        .iter()
        .map(|path| {
            let content = fs::read_to_string(path)?;

            Ok(RawFile {
                path: path.clone(),
                content,
            })
        })
        .collect()
}
