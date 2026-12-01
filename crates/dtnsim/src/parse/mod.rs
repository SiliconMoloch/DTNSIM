//! Deserialization of ESA JSON and CSV scenario files.

pub mod args;
pub mod csv;
pub mod files;
pub mod json;

use std::error::Error;
use std::path::Path;

use self::csv::{CsvData, parse_csv, parse_visibility_csv_header};
use self::files::read_files;
use self::json::{JsonData, parse_json};

/// Typed contents of one scenario directory.
#[derive(Debug)]
pub struct ParsedFiles {
    pub csv_data: Vec<CsvData>,
    pub simulation_start: String,
    pub json_data: Vec<JsonData>,
}

/// Reads and parses the six files that make up an ESA scenario.
pub fn parse_files(path: &Path) -> Result<ParsedFiles, Box<dyn Error>> {
    let json_paths = vec![
        path.join("traffic.json"),
        path.join("nodes.json"),
        path.join("policy.json"),
    ];

    let json_files = read_files(&json_paths)?;

    let csv_paths = vec![
        path.join("planned_contacts.csv"),
        path.join("actual_contacts.csv"),
        path.join("visibility.csv"),
    ];

    let mut csv_files = read_files(&csv_paths)?;

    // visibility.csv carries the simulation start date in a leading header comment.
    let (simulation_start, clean_header) = parse_visibility_csv_header(&csv_files[2].content);

    csv_files[2].content = clean_header;

    let json_data = json_files
        .iter()
        .map(parse_json)
        .collect::<Result<Vec<_>, _>>()?;

    let csv_data = csv_files
        .iter()
        .map(parse_csv)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(ParsedFiles {
        csv_data,
        simulation_start,
        json_data,
    })
}
