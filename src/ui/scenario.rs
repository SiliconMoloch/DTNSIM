use std::fs;
use std::io;
use std::path::PathBuf;

pub fn get_scenarios(path: PathBuf) -> io::Result<Vec<String>> {
    let mut scenarios = Vec::new();

    if !path.exists() {
        return Ok(scenarios);
    }

    for entry in fs::read_dir(path)? {
        let entry = entry?;

        if entry.path().is_dir() {
            if let Some(name) = entry.file_name().to_str() {
                scenarios.push(name.to_string());
            }
        }
    }

    scenarios.sort();

    Ok(scenarios)
}

pub fn choose_scenario(path: &mut PathBuf) -> io::Result<u8> {
    // Already points to a scenario directory
    if path.join("nodes.json").exists() {
        return Ok(0);
    }

    let candidates = [
        path.join("low-earth-orbit").join("v1.0"),
        path.join("low-earth-orbit_v1.0"),
    ];

    for candidate in candidates {
        if candidate.join("nodes.json").exists() {
            *path = candidate;
            return Ok(0);
        }
    }

    Err(io::Error::new(
        io::ErrorKind::NotFound,
        format!(
            "ESA scenario low-earth-orbit/v1.0 not found in {}",
            path.display()
        ),
    ))
}
