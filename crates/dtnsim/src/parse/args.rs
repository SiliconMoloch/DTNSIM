//! Command-line handling for the simulator.

use std::env;
use std::io;
use std::path::PathBuf;

/// Returns the workspace `scenarios` directory by default, or the single
/// path supplied on the command line.
pub fn parse_args() -> io::Result<PathBuf> {
    let args: Vec<String> = env::args().collect();
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    // Go up from crates/dtnsim to the workspace root
    path.pop();
    path.pop();
    match args.len() {
        1 => path.push("scenarios"),
        2 => path.push(&args[1]),
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Too many arguments",
            ));
        }
    }

    Ok(path)
}
