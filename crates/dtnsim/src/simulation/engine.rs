use crate::esa::*;
use crate::node::Node;
use crate::time::{SimTime, Time};
use crate::types::NodeId;

use crate::parse::ParsedFiles;
use crate::parse::csv::CsvData;
use crate::parse::json::JsonData;

use crate::simulation::bundle_agent::BundleAgent;

use std::collections::HashMap;
use std::error::Error;
use std::io;
use std::path::PathBuf;

use crate::simulation::event::{EventType, Link, SimEvent};
use crate::simulation::event_scheduler::EventScheduler;
use crate::time::duration_ms;

use bpv7::block::CanonicalBlock;
use bpv7::bundle::{Bpv7, BundleBlocks};

const DEFAULT_STORAGE_CAPACITY: usize = 1_000_000_000;
const MAX_BUNDLES_PER_TRAFFIC: u64 = 1;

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

#[derive(Debug, Default)]
pub struct Metrics {
    pub generated: usize,
    pub transferred: usize,
    pub delivered: usize,
    pub expired: usize,
    pub dropped: usize,
}

impl Metrics {
    pub fn summary(&self) -> String {
        format!(
            "Generated: {} | Transferred: {} | Delivered: {} | Expired: {} | Dropped: {}",
            self.generated, self.transferred, self.delivered, self.expired, self.dropped
        )
    }
}

#[derive(Debug)]
pub struct SimEngine {
    pub sim_params: SimParams,

    pub agents: HashMap<NodeId, BundleAgent>,

    // ESA node_id -> internal NodeId
    pub node_mapping: HashMap<String, NodeId>,

    pub active_contacts: HashMap<(NodeId, NodeId), Link>,

    pub start_time: Time,
    pub current_time: SimTime,
    pub end_time: SimTime,

    events: EventScheduler,

    pub scenarios_path: PathBuf,

    pub next_bundle_id: u64,

    pub final_destinations: HashMap<NodeId, NodeId>,

    pub metrics: Metrics,
}

impl SimEngine {
    pub fn new(scenarios_path: PathBuf) -> Self {
        Self {
            sim_params: SimParams::new(),
            agents: HashMap::new(),
            node_mapping: HashMap::new(),
            active_contacts: HashMap::new(),

            start_time: Time::new(1),
            current_time: SimTime::new(1),
            end_time: SimTime::new(0),

            events: EventScheduler::new(),
            scenarios_path,
            next_bundle_id: 0,
            final_destinations: HashMap::new(),
            metrics: Metrics::default(),
        }
    }

    pub fn scenarios_path(&self) -> &PathBuf {
        &self.scenarios_path
    }

    pub fn initialize(&mut self, sim_data: ParsedFiles) -> Result<(), Box<dyn Error>> {
        let ParsedFiles {
            json_data,
            csv_data,
            simulation_start,
        } = sim_data;

        self.start_time = Time::from_real_time(simulation_start)?;
        self.current_time = self.start_time.sim_time;

        self.load_json_data(json_data);
        self.load_csv_data(csv_data);
        self.end_time = self.compute_end_time()?;

        self.create_agents();
        self.schedule_contacts();
        self.schedule_traffic();
        self.print_load_summary();

        Ok(())
    }

    fn load_json_data(&mut self, items: Vec<JsonData>) {
        for item in items {
            match item {
                JsonData::Nodes(nodes) => self.sim_params.esa_nodes = nodes,
                JsonData::Traffic(traffic) => self.sim_params.esa_traffic = traffic,
                JsonData::Policy(policy) => self.sim_params.esa_policy = policy,
            }
        }
    }

    fn load_csv_data(&mut self, items: Vec<CsvData>) {
        for item in items {
            match item {
                CsvData::Visibility(visibility) => self.sim_params.esa_visibility = visibility,
                CsvData::PContacts(contacts) => self.sim_params.esa_pcontact = contacts,
                CsvData::AContacts(contacts) => self.sim_params.esa_acontact = contacts,
            }
        }
    }

    fn compute_end_time(&self) -> Result<SimTime, Box<dyn Error>> {
        let last_end = self
            .sim_params
            .esa_acontact
            .iter()
            .map(|contact| contact.0.contact_end)
            .filter(|end| *end >= 0.0)
            .fold(f64::NEG_INFINITY, f64::max);

        if last_end == f64::NEG_INFINITY {
            return Err(Box::new(io::Error::new(
                io::ErrorKind::InvalidData,
                "actual_contacts.csv has no positive contact end",
            )));
        }

        Ok(self.abs_time(last_end))
    }

    fn create_agents(&mut self) {
        for (index, esa_node) in self.sim_params.esa_nodes.iter().enumerate() {
            let node_id = index as NodeId;
            let node = Node::new(node_id, DEFAULT_STORAGE_CAPACITY);

            self.node_mapping.insert(esa_node.node_id.clone(), node_id);
            self.node_mapping
                .insert(esa_node.node_label.clone(), node_id);
            if let Some(prefix) = esa_node.node_id.split('.').next() {
                self.node_mapping.insert(prefix.to_string(), node_id);
            }

            self.agents.insert(node_id, BundleAgent::new(node));
        }
    }

    fn resolve_nodes(&self, source: &str, destination: &str) -> Option<(NodeId, NodeId)> {
        match (self.resolve_node(source), self.resolve_node(destination)) {
            (Some(source), Some(destination)) => Some((source, destination)),
            _ => {
                eprintln!("Unresolved node pair: {source} -> {destination}");
                None
            }
        }
    }

    fn schedule_contacts(&mut self) {
        let contacts = self.sim_params.esa_acontact.clone();

        for contact in contacts {
            let c = &contact.0;
            let Some((source, destination)) = self.resolve_nodes(&c.source, &c.destination) else {
                continue;
            };

            let start = self.abs_time(c.contact_start);
            let end = if c.contact_end < 0.0 {
                self.end_time
            } else {
                self.abs_time(c.contact_end)
            };

            self.schedule_event(SimEvent::new(
                start,
                EventType::ContactStart {
                    source,
                    destination,
                    data_rate_bps: c.data_rate,
                    delay_ms: duration_ms(c.delay),
                    end_time: end,
                },
            ));
            self.schedule_event(SimEvent::new(
                end,
                EventType::ContactEnd {
                    source,
                    destination,
                },
            ));
        }
    }

    fn schedule_traffic(&mut self) {
        let traffic = self.sim_params.esa_traffic.clone();

        for flow in traffic {
            let Some((source, destination)) = self.resolve_nodes(&flow.src, &flow.dst) else {
                continue;
            };

            let interval = flow.interval.max(1);
            let mut t = flow.start_time;
            let mut count = 0;

            while count < MAX_BUNDLES_PER_TRAFFIC {
                if flow.end_time >= 0 && t > flow.end_time as u64 {
                    break;
                }

                let time = self.abs_time(t as f64);
                if time.value > self.end_time.value {
                    break;
                }

                self.schedule_event(SimEvent::new(
                    time,
                    EventType::BundleGeneration {
                        source,
                        destination,
                        size: flow.adu_size,
                    },
                ));

                count += 1;
                t = t.saturating_add(interval);
            }
        }
    }

    fn print_load_summary(&self) {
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
    }
    fn process_event(&mut self, event: SimEvent) {
        match event.kind {
            EventType::ContactStart {
                source,
                destination,
                data_rate_bps,
                delay_ms,
                end_time,
            } => {
                self.active_contacts.insert(
                    (source, destination),
                    Link {
                        rate_bps: data_rate_bps,
                        delay_ms,
                        end_time,
                    },
                );
                println!(
                    "[{:?}] Contact started: {} -> {}",
                    event.time.value, source, destination
                );
                let bundles: Vec<(u64, usize)> = self
                    .agents
                    .get(&source)
                    .map(|agent| {
                        agent
                            .node
                            .storage
                            .iter()
                            .map(|bundle| {
                                (
                                    bundle
                                        .bundle_blocks
                                        .primary
                                        .creation_timestamp
                                        .sequence_number(),
                                    bundle.bundle_blocks.payload.len(),
                                )
                            })
                            .collect()
                    })
                    .unwrap_or_default();

                let rate = data_rate_bps.max(1.0);

                for (bundle_id, size) in bundles {
                    let duration_ms = (size as f64 * 8.0 / rate * 1000.0).round() as u64 + delay_ms;

                    self.schedule_event(SimEvent::new(
                        SimTime::new(event.time.value + duration_ms),
                        EventType::TransferComplete {
                            source,
                            destination,
                            bundle_id,
                        },
                    ));
                }
            }

            EventType::ContactEnd {
                source,
                destination,
            } => {
                println!(
                    "[{:?}] Contact ended: {} -> {}",
                    event.time.value, source, destination
                );
                self.active_contacts.remove(&(source, destination));
                // could remove wrong contact if overlap TODO
            }

            EventType::BundleGeneration {
                source,
                destination,
                size,
            } => {
                println!(
                    "[{:?}] Bundle generated: {} -> {}, size: {}",
                    event.time.value, source, destination, size
                );

                let bundle_id = self.next_bundle_id;
                self.next_bundle_id = self
                    .next_bundle_id
                    .checked_add(1)
                    .expect("Bundle id overflow");

                let bundle = Bpv7 {
                    bundle_blocks: BundleBlocks {
                        primary: bpv7::block::PrimaryBlock::new(event.time.value, bundle_id),
                        extensions: Vec::new(),
                        payload: CanonicalBlock::new_payload(vec![0u8; size]),
                    },
                };

                let mut stored = false;

                if let Some(agent) = self.agents.get_mut(&source) {
                    match agent.receive_bundle(bundle) {
                        Ok(()) => {
                            stored = true;
                            println!(
                                "[{:?}] Bundle #{} stored at node {}",
                                event.time.value, bundle_id, source
                            );
                        }
                        Err(_) => println!(
                            "[{:?}] Bundle #{} dropped: no storage",
                            event.time.value, bundle_id
                        ),
                    }
                }

                if stored {
                    self.metrics.generated += 1;
                    self.final_destinations.insert(bundle_id, destination);
                } else {
                    self.metrics.dropped += 1;
                }
            }

            EventType::BundleExpiration { node, bundle_id } => {
                let mut deleted = false;

                if let Some(agent) = self.agents.get_mut(&node)
                    && let Some(index) = agent.node.storage.iter().position(|bundle| {
                        bundle
                            .bundle_blocks
                            .primary
                            .creation_timestamp
                            .sequence_number()
                            == bundle_id
                    })
                {
                    agent.delete_bundle(index);
                    deleted = true;
                }

                if deleted {
                    self.metrics.expired += 1;
                    self.final_destinations.remove(&bundle_id);
                }

                println!(
                    "[{:?}] Bundle expired: {} at node {}",
                    event.time.value, bundle_id, node
                );
            }

            EventType::TransferComplete {
                source,
                destination,
                bundle_id,
            } => {
                let final_destination = self.final_destinations.get(&bundle_id).copied();

                let Some(index) = self.agents.get(&source).and_then(|sender| {
                    sender.node.storage.iter().position(|bundle| {
                        bundle
                            .bundle_blocks
                            .primary
                            .creation_timestamp
                            .sequence_number()
                            == bundle_id
                    })
                }) else {
                    println!(
                        "[{:?}] Transfer skipped: bundle {} not found at {}",
                        event.time.value, bundle_id, source
                    );
                    return;
                };

                if !self.agents.contains_key(&destination) {
                    println!(
                        "[{:?}] Transfer skipped: receiver {} unknown",
                        event.time.value, destination
                    );
                    return;
                }

                let size = self.agents[&source].node.storage[index]
                    .bundle_blocks
                    .payload
                    .len();

                let bundle = {
                    let sender = self.agents.get_mut(&source).unwrap();
                    let bundle = sender.node.storage.remove(index);
                    sender.node.storage_used = sender.node.storage_used.saturating_sub(size);
                    bundle
                };

                if final_destination == Some(destination) {
                    self.metrics.transferred += 1;
                    self.metrics.delivered += 1;
                    self.final_destinations.remove(&bundle_id);
                    println!(
                        "[{:?}] Bundle delivered: {} at node {}",
                        event.time.value, bundle_id, destination
                    );
                } else {
                    let stored = match self.agents.get_mut(&destination) {
                        Some(receiver) => receiver.receive_bundle(bundle).is_ok(),
                        None => {
                            println!(
                                "[{:?}] Transfer skipped: receiver {} unknown",
                                event.time.value, destination
                            );
                            return;
                        }
                    };

                    if stored {
                        self.metrics.transferred += 1;
                        println!(
                            "[{:?}] Transfer completed: {} -> {}, bundle {}",
                            event.time.value, source, destination, bundle_id
                        );
                    } else {
                        self.metrics.dropped += 1;
                        self.final_destinations.remove(&bundle_id);
                        println!(
                            "[{:?}] Transfer dropped: {} -> {}, bundle {} (no storage)",
                            event.time.value, source, destination, bundle_id
                        );
                    }
                }
            }
        }
    }

    pub fn schedule_event(&mut self, event: SimEvent) {
        self.events.schedule(event);
    }

    pub fn run(&mut self) {
        println!("Starting DTN simulation...");

        while let Some(event) = self.events.pop_next() {
            self.current_time = event.time;
            self.process_event(event);
        }

        println!("Simulation finished.");
        println!("{}", self.metrics.summary());
    }
}
