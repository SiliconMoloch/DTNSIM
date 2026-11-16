use crate::models::esa::*;
use crate::models::node::Node;
use crate::models::time::{SimTime, Time};
use crate::models::types::NodeId;

use crate::parse::ParsedFiles;
use crate::parse::csv::CsvData;
use crate::parse::json::JsonData;

use crate::simulation::bundle_agent::BundleAgent;

use std::collections::HashMap;
use std::error::Error;
use std::path::PathBuf;

const DEFAULT_STORAGE_CAPACITY: usize = 1_000_000_000;

#[derive(Debug)]
pub struct SimEvent {
    pub time: SimTime,
    pub event: String,
}

#[derive(Debug)]
pub struct SimParams {
    pub esa_nodes: Vec<EsaNode>,
    pub esa_traffic: Vec<EsaTraffic>,
    pub esa_policy: Vec<EsaPolicy>,
    pub esa_pcontact: Vec<EsaPContact>,
    pub esa_acontact: Vec<EsaAContact>,
    pub esa_visibility: Vec<EsaVisibility>,
}

impl SimParams {
    pub fn new() -> Self {
        Self {
            esa_nodes: Vec::new(),
            esa_traffic: Vec::new(),
            esa_policy: Vec::new(),
            esa_pcontact: Vec::new(),
            esa_acontact: Vec::new(),
            esa_visibility: Vec::new(),
        }
    }
}

#[derive(Debug)]
pub struct SimEngine {
    pub sim_params: SimParams,

    pub agents: HashMap<NodeId, BundleAgent>,

    // ESA node_id -> internal NodeId
    pub node_mapping: HashMap<String, NodeId>,

    pub start_time: Time,
    pub current_time: SimTime,
    pub end_time: SimTime,

    events: Vec<SimEvent>,

    pub scenarios_path: PathBuf,
}

impl SimEngine {
    pub fn new(scenarios_path: PathBuf) -> Self {
        Self {
            sim_params: SimParams::new(),
            agents: HashMap::new(),
            node_mapping: HashMap::new(),

            start_time: Time::new(1),
            current_time: SimTime::new(1),
            end_time: SimTime::new(0),

            events: Vec::new(),
            scenarios_path,
        }
    }

    pub fn scenarios_path(&self) -> &PathBuf {
        &self.scenarios_path
    }

    pub fn initialize(&mut self, sim_data: ParsedFiles) -> Result<(), Box<dyn Error>> {
        // 1. Initialize simulation time
        self.start_time = Time::from_real_time(sim_data.simulation_start)?;

        self.current_time = self.start_time.sim_time;

        // 2. Load JSON data
        for item in sim_data.json_data {
            match item {
                JsonData::Nodes(nodes) => {
                    self.sim_params.esa_nodes = nodes;
                }

                JsonData::Traffic(traffic) => {
                    self.sim_params.esa_traffic = traffic;
                }

                JsonData::Policy(policy) => {
                    self.sim_params.esa_policy = policy;
                }
            }
        }

        // 3. Load CSV data
        for item in sim_data.csv_data {
            match item {
                CsvData::Visibility(visibility) => {
                    self.sim_params.esa_visibility = visibility;
                }

                CsvData::PContacts(contacts) => {
                    self.sim_params.esa_pcontact = contacts;
                }

                CsvData::AContacts(contacts) => {
                    self.sim_params.esa_acontact = contacts;
                }
            }
        }

        self.end_time = SimTime::new(self.sim_params.esa_acontact.last().unwrap().0.contact_end as u64);

        // 4. Create BundleAgents
        for (index, esa_node) in self.sim_params.esa_nodes.iter().enumerate() {
            let node_id = index as NodeId;

            let node = Node::new(node_id, DEFAULT_STORAGE_CAPACITY);

            let agent = BundleAgent::new(node);

            self.node_mapping.insert(esa_node.node_id.clone(), node_id);

            self.agents.insert(node_id, agent);
        }

        println!("Initialized {} BundleAgents", self.agents.len());

        println!(
            "Loaded {} traffic definitions",
            self.sim_params.esa_traffic.len()
        );

        println!(
            "Loaded {} planned contacts",
            self.sim_params.esa_pcontact.len()
        );

        println!(
            "Loaded {} actual contacts",
            self.sim_params.esa_acontact.len()
        );

        Ok(())
    }

    pub fn run(&mut self) {
        println!("Starting DTN simulation...");

        // Temporary event loop.
        // Event scheduling and processing will be implemented next.

        while !self.events.is_empty() {
            // TODO: retrieve the next chronological event
            // TODO: update current_time
            // TODO: dispatch event to the concerned BundleAgent
        }

        println!("Simulation finished.");
    }
}
