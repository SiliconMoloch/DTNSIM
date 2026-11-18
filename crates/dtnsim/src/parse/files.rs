use std::fs;
use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub struct RawFile {
    pub path: PathBuf,
    pub content: String,
}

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
