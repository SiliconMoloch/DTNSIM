#![allow(unused)]

mod models;
mod parse;
mod simulation;
mod ui;

use crate::models::bundle::*;
use crate::models::esa::{EsaNode, EsaTraffic};
use crate::models::node::Node;
use crate::models::time::{RealTime, SimTime, Time};
use crate::parse::args::parse_args;
use crate::parse::csv::*;
use crate::parse::json::*;
use crate::simulation::simulation::SimEngine;
use crate::ui::choose_scenario;
use crate::ui::get_scenarios;
use std::fs::File;
use std::path::PathBuf;

use crate::models::cbor::*;
use cbor_tools::{CborType, Encode};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    /*let scenarios_path = parse_args()?;
    let mut sim = SimEngine::new(scenarios_path);

    choose_scenario(&mut sim.scenarios_path)?;
    let sim_data = parse::parse_files(sim.scenarios_path())?;

    sim.start_time = Time::from_real_time(sim_data.simulation_start)?;

    let json_data = sim_data.json_data;
    for item in &json_data {
        match item {
            JsonData::Nodes(nodes) => {
                sim.sim_params.esa_nodes = nodes.to_vec();
            }
            JsonData::Traffic(traffics) => {
                sim.sim_params.esa_traffic = traffics.to_vec();
            }
            JsonData::Policy(policies) => {
                sim.sim_params.esa_policy = policies.to_vec();
            }
        }
    }

    let csv_data = sim_data.csv_data;
    for item in &csv_data {
        match item {
            CsvData::Visibility(visibility) => {
                sim.sim_params.esa_visibility = visibility.to_vec();
            }
            CsvData::PContacts(pcontact) => {
                sim.sim_params.esa_pcontact = pcontact.to_vec();
            }
            CsvData::AContacts(acontact) => {
                sim.sim_params.esa_acontact = acontact.to_vec();
            }
        }
    }
    println!("{:?}", sim);
    Ok(())*/
    /*
    let mut test = Bpv7::new();

    test.bundle_blocks::Payload::payload_block.push(b'c');
    test.payload_block.push(b'b');
    test.payload_block.push(b'a');
    println!("{:?}", test.payload_block);

    let cbor_tree = CborType::from(test.payload_block);
    let cbor_bytes = cbor_tree.encode();
    println!("{:?}", cbor_bytes); */
    Ok(())
}
