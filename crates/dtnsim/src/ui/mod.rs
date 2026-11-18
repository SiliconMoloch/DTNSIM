use std::fs;
use std::path::Path;
use std::path::PathBuf;

pub fn get_scenarios(path: PathBuf) -> std::io::Result<Vec<String>> {
    let mut scenarios = Vec::new();

    if path.exists() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let entry_path = entry.path();

            if entry_path.is_dir() {
                if let Some(folder_name) = entry_path.file_name().and_then(|n| n.to_str()) {
                    scenarios.push(folder_name.to_string());
                }
            }
        }
    }
    Ok(scenarios)
}

pub fn choose_scenario(path: &mut PathBuf) -> std::io::Result<u8> {
    let scenarios = get_scenarios(path.clone())?;

    for scenario in scenarios {
        //println!("{}", scenario)
    }
    path.push("low-earth-orbit_v1.0");
    Ok(0)
}
