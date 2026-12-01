//! Min-heap of simulation events, ordered by time then insertion sequence.
//!
//! `peek_next`, `is_empty` and `len` are kept as small inspection helpers.
#![allow(dead_code)]

use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

use super::event::SimEvent;

#[derive(Debug)]
struct ScheduledEvent {
    sequence: u64,
    event: SimEvent,
}

impl PartialEq for ScheduledEvent {
    fn eq(&self, other: &Self) -> bool {
        self.event.time.value == other.event.time.value && self.sequence == other.sequence
    }
}

impl Eq for ScheduledEvent {}

impl PartialOrd for ScheduledEvent {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ScheduledEvent {
    fn cmp(&self, other: &Self) -> Ordering {
        self.event
            .time
            .value
            .cmp(&other.event.time.value)
            .then_with(|| self.sequence.cmp(&other.sequence))
    }
}

#[derive(Debug)]
pub struct EventScheduler {
    events: BinaryHeap<Reverse<ScheduledEvent>>,
    next_sequence: u64,
}

impl EventScheduler {
    pub fn new() -> Self {
        Self {
            events: BinaryHeap::new(),
            next_sequence: 0,
        }
    }

    pub fn schedule(&mut self, event: SimEvent) {
        let scheduled = ScheduledEvent {
            sequence: self.next_sequence,
            event,
        };

        self.next_sequence = self
            .next_sequence
            .checked_add(1)
            .expect("Event sequence overflow");

        self.events.push(Reverse(scheduled));
    }

    pub fn pop_next(&mut self) -> Option<SimEvent> {
        self.events.pop().map(|Reverse(scheduled)| scheduled.event)
    }

    pub fn peek_next(&self) -> Option<&SimEvent> {
        self.events
            .peek()
            .map(|Reverse(scheduled)| &scheduled.event)
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }
}

impl Default for EventScheduler {
    fn default() -> Self {
        Self::new()
    }
}
