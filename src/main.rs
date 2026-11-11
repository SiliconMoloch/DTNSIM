#![allow(unused)]

mod models;
mod parse;
mod simulation;
mod ui;

use crate::models::bundle::Bundle;
use crate::models::node::Node;
use crate::parse::args::parse_args;
use crate::models::esa::{EsaNode, EsaTraffic};
//use crate::parse::parse_files;
use crate::simulation::simulation::SimEngine;
use crate::simulation::time::{RealTime, SimTime, Time};
use crate::ui::choose_scenario;
use crate::ui::get_scenarios;
use std::fs::File;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scenarios_path = parse_args()?;
    let mut sim = SimEngine::new(scenarios_path);

    choose_scenario(&mut sim.scenarios_path)?;
    println!("{}", sim.scenarios_path().display());
    let data = parse::parse_files(sim.scenarios_path())?;

    //println!("{:?}", data);
    Ok(())
}
