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
        let now = event.time;

        match event.kind {
            EventType::ContactStart {
                source,
                destination,
                data_rate_bps,
                delay_ms,
                end_time,
            } => self.handle_contact_start(
                now,
                source,
                destination,
                data_rate_bps,
                delay_ms,
                end_time,
            ),
            EventType::ContactEnd {
                source,
                destination,
            } => self.handle_contact_end(now, source, destination),
            EventType::BundleGeneration {
                source,
                destination,
                size,
            } => self.handle_bundle_generation(now, source, destination, size),
            EventType::BundleExpiration { node, bundle_id } => {
                self.handle_bundle_expiration(now, node, bundle_id)
            }
            EventType::TransferComplete {
                source,
                destination,
                bundle_id,
            } => self.handle_transfer_complete(now, source, destination, bundle_id),
        }
    }

    /// Opens a contact and schedules one transfer completion per stored bundle.
    fn handle_contact_start(
        &mut self,
        now: SimTime,
        source: NodeId,
        destination: NodeId,
        data_rate_bps: f64,
        delay_ms: u64,
        end_time: SimTime,
    ) {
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
            now.value, source, destination
        );

        let bundles = self.stored_bundles(source);
        let rate = data_rate_bps.max(1.0);

        for (bundle_id, size) in bundles {
            let duration_ms = (size as f64 * 8.0 / rate * 1000.0).round() as u64 + delay_ms;

            self.schedule_event(SimEvent::new(
                SimTime::new(now.value + duration_ms),
                EventType::TransferComplete {
                    source,
                    destination,
                    bundle_id,
                },
            ));
        }
    }

    /// Closes a contact.
    ///
    /// Contacts are keyed by node pair, so overlapping contacts on the same
    /// pair are not distinguished yet.
    fn handle_contact_end(&mut self, now: SimTime, source: NodeId, destination: NodeId) {
        println!(
            "[{:?}] Contact ended: {} -> {}",
            now.value, source, destination
        );
        self.active_contacts.remove(&(source, destination));
    }

    /// Creates a bundle and remembers its final node for the simplified router.
    fn handle_bundle_generation(
        &mut self,
        now: SimTime,
        source: NodeId,
        destination: NodeId,
        size: usize,
    ) {
        println!(
            "[{:?}] Bundle generated: {} -> {}, size: {}",
            now.value, source, destination, size
        );

        let bundle_id = self.next_bundle_id;
        self.next_bundle_id = self
            .next_bundle_id
            .checked_add(1)
            .expect("Bundle id overflow");

        let bundle = Bpv7 {
            bundle_blocks: BundleBlocks {
                primary: bpv7::block::PrimaryBlock::new(now.value, bundle_id),
                canonical_blocks: vec![CanonicalBlock::new_payload(vec![0u8; size])],
            },
        };

        let mut stored = false;

        if let Some(agent) = self.agents.get_mut(&source) {
            match agent.receive_bundle(bundle) {
                Ok(()) => {
                    stored = true;
                    println!(
                        "[{:?}] Bundle #{} stored at node {}",
                        now.value, bundle_id, source
                    );
                }
                Err(_) => println!(
                    "[{:?}] Bundle #{} dropped: no storage",
                    now.value, bundle_id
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

    /// Removes an expired bundle by id; storage indices shift on every removal.
    fn handle_bundle_expiration(&mut self, now: SimTime, node: NodeId, bundle_id: u64) {
        let index = self.find_bundle_index(node, bundle_id);

        if let Some(agent) = self.agents.get_mut(&node)
            && let Some(index) = index
        {
            agent.delete_bundle(index);
            self.metrics.expired += 1;
            self.final_destinations.remove(&bundle_id);
        }

        println!(
            "[{:?}] Bundle expired: {} at node {}",
            now.value, bundle_id, node
        );
    }

    /// Delivers a bundle at its final node or stores it at the next hop.
    fn handle_transfer_complete(
        &mut self,
        now: SimTime,
        source: NodeId,
        destination: NodeId,
        bundle_id: u64,
    ) {
        let final_destination = self.final_destinations.get(&bundle_id).copied();

        let Some(index) = self.find_bundle_index(source, bundle_id) else {
            println!(
                "[{:?}] Transfer skipped: bundle {} not found at {}",
                now.value, bundle_id, source
            );
            return;
        };

        if !self.agents.contains_key(&destination) {
            println!(
                "[{:?}] Transfer skipped: receiver {} unknown",
                now.value, destination
            );
            return;
        }

        let bundle = self.take_bundle(source, index);

        if final_destination == Some(destination) {
            self.metrics.transferred += 1;
            self.metrics.delivered += 1;
            self.final_destinations.remove(&bundle_id);
            println!(
                "[{:?}] Bundle delivered: {} at node {}",
                now.value, bundle_id, destination
            );
        } else {
            let receiver = self
                .agents
                .get_mut(&destination)
                .expect("receiver existence checked above");
            let stored = receiver.receive_bundle(bundle).is_ok();

            if stored {
                self.metrics.transferred += 1;
                println!(
                    "[{:?}] Transfer completed: {} -> {}, bundle {}",
                    now.value, source, destination, bundle_id
                );
            } else {
                self.metrics.dropped += 1;
                self.final_destinations.remove(&bundle_id);
                println!(
                    "[{:?}] Transfer dropped: {} -> {}, bundle {} (no storage)",
                    now.value, source, destination, bundle_id
                );
            }
        }
    }

    /// Returns `(bundle_id, payload_size)` for every bundle stored at a node.
    fn stored_bundles(&self, node: NodeId) -> Vec<(u64, usize)> {
        self.agents
            .get(&node)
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
                            bundle.bundle_blocks.payload_block().len(),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Locates a bundle by its BPv7 sequence number rather than by index.
    fn find_bundle_index(&self, node: NodeId, bundle_id: u64) -> Option<usize> {
        self.agents
            .get(&node)?
            .node
            .storage
            .iter()
            .position(|bundle| {
                bundle
                    .bundle_blocks
                    .primary
                    .creation_timestamp
                    .sequence_number()
                    == bundle_id
            })
    }

    /// Removes a stored bundle and keeps `storage_used` consistent.
    fn take_bundle(&mut self, node: NodeId, index: usize) -> Bpv7 {
        let agent = self
            .agents
            .get_mut(&node)
            .expect("node existence checked by caller");
        let size = agent.node.storage[index]
            .bundle_blocks
            .payload_block()
            .len();
        let bundle = agent.node.storage.remove(index);
        agent.node.storage_used = agent.node.storage_used.saturating_sub(size);
        bundle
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
