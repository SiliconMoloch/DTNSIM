#![allow(warnings)]

mod esa;
mod node;
mod types;
mod utils;

mod parse;
mod simulation;
mod time;
mod ui;

use crate::parse::args::parse_args;
use crate::parse::parse_files;
use crate::simulation::simulation::SimEngine;
use crate::ui::choose_scenario;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Parse command-line arguments
    let scenarios_path = parse_args()?;

    // Create simulation engine
    let mut sim = SimEngine::new(scenarios_path);

    // Select ESA scenario
    choose_scenario(&mut sim.scenarios_path)?;

    // Load scenario files
    let sim_data = parse_files(sim.scenarios_path())?;

    // Initialize simulation
    sim.initialize(sim_data)?;

    // Start simulation
    sim.run();

    Ok(())
}
