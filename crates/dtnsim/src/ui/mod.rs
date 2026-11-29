use dialoguer::{Select, console::Term, theme::ColorfulTheme};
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

    if scenarios.is_empty() {
        return Ok(0);
    }

    let theme = ColorfulTheme {
        active_item_prefix: console::style(("[x]").to_string()),
        inactive_item_prefix: console::style(("[ ]").to_string()),
        ..ColorfulTheme::default()
    };

    let result = Select::with_theme(&theme)
        .with_prompt("Choose scenario from {:?}:")
        .items(&scenarios)
        .default(0)
        .clear(false)
        .interact_opt();

    Term::stderr()
        .show_cursor()
        .map_err(|e| std::io::Error::other(e.to_string()))?;

    match result {
        Ok(Some(selection)) => {
            path.push(&scenarios[selection]);
            println!("Choosen scenario: {:?}", path);
            Ok(1)
        }
        Ok(None) => Ok(0),
        Err(e) => Err(std::io::Error::other(e.to_string())),
    }
}
