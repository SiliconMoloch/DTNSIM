use crate::models::esa::{EsaAContact, EsaContact, EsaPContact, EsaVisibility};
use crate::parse::files::RawFile;
use std::error::Error;
use std::io::Cursor;

#[derive(Debug)]
pub enum CsvData {
    Visibility(Vec<EsaVisibility>),
    PContacts(Vec<EsaPContact>),
    AContacts(Vec<EsaAContact>),
}

pub fn parse_csv(file: &RawFile) -> Result<CsvData, Box<dyn Error>> {
    let mut reader = csv::ReaderBuilder::new().from_reader(Cursor::new(file.content.as_bytes()));

    let records = reader
        .deserialize::<EsaContact>()
        .collect::<Result<Vec<_>, _>>()?;

    let filename = file.path.file_name().unwrap();

    if filename == "planned_contacts.csv" {
        Ok(CsvData::PContacts(
            records.into_iter().map(EsaPContact).collect(),
        ))
    } else if filename == "actual_contacts.csv" {
        Ok(CsvData::AContacts(
            records.into_iter().map(EsaAContact).collect(),
        ))
    } else {
        Ok(CsvData::Visibility(
            records.into_iter().map(EsaVisibility).collect(),
        ))
    }
}

pub fn parse_visibility_csv_header(content: &str) -> (String, String) {
    let sim_start = if let Some(start_pos) = content.find("Simulation starting time: ") {
        let after_label = &content[start_pos + "Simulation starting time: ".len()..];
        let date_str = match after_label.find('\n') {
            Some(offset) => &after_label[..offset],
            None => after_label,
        };
        let final_date_str = date_str.replace(" UTC", "Z");
        String::from(final_date_str)
    } else {
        String::from("2026-01-01T00:00:00Z")
    };

    let clean_content = if let Some((first_line, rest)) = content.split_once('\n') {
        let clean_header = match first_line.split_once('#') {
            Some((left, _)) => left,
            None => first_line,
        };
        format!("{}\n{}", clean_header, rest)
    } else {
        content.to_string()
    };
    (sim_start, clean_content)
}
