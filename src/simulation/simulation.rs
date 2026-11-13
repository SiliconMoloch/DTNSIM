use crate::models::esa::*;
use crate::models::time::*;
use std::path::PathBuf;

#[derive(Debug)]
pub struct SimEvent {
    time: Time,
    event: String,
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

#[derive(Debug)]
pub struct SimEngine {
    pub sim_params: SimParams,
    pub start_time: Time,
    end_time: Time,
    events: Vec<SimEvent>,
    pub scenarios_path: PathBuf,
}

impl SimEngine {
    pub fn new(scenarios_path: PathBuf) -> Self {
        Self {
            sim_params: SimParams {
                esa_nodes: Vec::new(),
                esa_traffic: Vec::new(),
                esa_policy: Vec::new(),
                esa_pcontact: Vec::new(),
                esa_acontact: Vec::new(),
                esa_visibility: Vec::new(),
            },
            start_time: Time::new(1),
            end_time: Time::new(0),
            events: Vec::new(),
            scenarios_path,
        }
    }
    pub fn scenarios_path(&self) -> &PathBuf {
        &self.scenarios_path
    }
}
