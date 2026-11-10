use super::{EsaContact, EsaVisibility};
use std::fs::File;

macro_rules! external_path {
    ($path:literal) => {
        concat!(env!("CARGO_MANIFEST_DIR"), "/external", $path)
    };
}

const PATHS: [&str; 9] = [
    external_path!("/low-earth-orbit/v1.0/planned_contacts.csv"),
    external_path!("/low-earth-orbit/v1.0/actual_contacts.csv"),
    external_path!("/low-earth-orbit/v1.0/visibility.csv"),
    external_path!("/lunar-communication/v1.0/planned_contacts.csv"),
    external_path!("/lunar-communication/v1.0/actual_contacts.csv"),
    external_path!("/lunar-communication/v1.0/visibility.csv"),
    external_path!("/mars-communication/v1.0/planned_contacts.csv"),
    external_path!("/mars-communication/v1.0/actual_contacts.csv"),
    external_path!("/mars-communication/v1.0/visibility.csv"),
];

pub fn parse_csv_files(scenario: u8) -> Result<(), Box<dyn std::error::Error>> {
    let mut file: File;
    let mut reader;
    let mut i: usize = 5;

    while i < 3 {
        let path = String::from(PATHS[i]);
        file = File::open(path)?;
        reader = csv::Reader::from_reader(file);
        if i + 1 % 3 != 0 {
            for result in reader.deserialize::<EsaContact>() {
                let contact: EsaContact = result?;
                println!("{:?}", contact);
            }
        } else {
            for result in reader.deserialize::<EsaVisibility>() {
                let contact: EsaVisibility = result?;
                println!("{:?}", contact);
            }
        }
        i += 1;
    }
    Ok(())
}
