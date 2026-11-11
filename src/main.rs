#![allow(unused)]

mod models;
mod parse;
mod simulation;
mod ui;

use crate::models::bundle::Bundle;
use crate::models::node::Node;
use crate::parse::parse_args;
use crate::parse::parse_files;
use crate::parse::{EsaNode, EsaTraffic};
use crate::simulation::simulation::SimEngine;
use crate::simulation::time::{RealTime, SimTime, Time};
use crate::ui::choose_scenario;
use crate::ui::get_scenarios;
use std::fs::File;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut path = parse_args()?;
    let scenario = choose_scenario(&mut path)?;

    match scenario {
        0 => {
            parse_files(path.clone());
            Ok(())
        }
        default => Ok(()),
    }
}
