use crate::models::esa::{EsaContact, EsaVisibility, EsaPContact, EsaAContact};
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
    let mut reader = csv::ReaderBuilder::new()
        .from_reader(Cursor::new(file.content.as_bytes()));

    let records = reader
        .deserialize::<EsaContact>()
        .collect::<Result<Vec<_>, _>>()?;

    let filename = file.path.file_name().unwrap();

    if filename == "planned_contacts.csv" {
        Ok(CsvData::PContacts(
            records.into_iter().map(EsaPContact).collect()
        ))
    } else if filename == "actual_contacts.csv" {
        Ok(CsvData::AContacts(
            records.into_iter().map(EsaAContact).collect()
        ))
    } else {
        Ok(CsvData::Visibility(
            records.into_iter().map(EsaVisibility).collect()
        ))
    }
}
