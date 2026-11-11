use std::env;
use std::path::PathBuf;

pub fn parse_args() -> Result<PathBuf, String> {
    let args: Vec<String> = env::args().collect();
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    match args.len() {
        1 => path.push("scenarios/"),
        2 => path.push(&args[1]),
        _ => return Err(String::from("too many args")),
    }
    Ok(path)
}
