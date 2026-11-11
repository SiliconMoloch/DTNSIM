pub mod files;
pub mod csv;
pub mod json;
pub mod args;

use std::error::Error;
use std::path::Path;

use files::read_files;
use csv::{parse_csv, CsvData};
use json::{parse_json, JsonData};

#[derive(Debug)]
pub struct ParsedFiles {
    pub csv_data: Vec<CsvData>,
    pub json_data: Vec<JsonData>,
}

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
        //path.join("visibility.csv"),
    ];
    let csv_files = read_files(&csv_paths)?;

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
        json_data,
    })
}
