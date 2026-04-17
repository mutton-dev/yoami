use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

const DEDUP_WINDOW: Duration = Duration::from_secs(24 * 60 * 60);

pub struct DaemonState {
    seen_messages: HashMap<String, Instant>,
}

impl DaemonState {
    pub fn new() -> Arc<Mutex<Self>> {
        Arc::new(Mutex::new(Self {
            seen_messages: HashMap::new(),
        }))
    }

    /// Returns true if new, false if duplicate within DEDUP_WINDOW.
    pub fn record_if_new(&mut self, message_id: &str) -> bool {
        let now = Instant::now();
        self.seen_messages
            .retain(|_, t| now.duration_since(*t) < DEDUP_WINDOW);

        if self.seen_messages.contains_key(message_id) {
            false
        } else {
            self.seen_messages.insert(message_id.to_string(), now);
            true
        }
    }
}

/// Outbox tracks pending messages waiting for Ack (at-least-once delivery).
#[derive(Default)]
pub struct Outbox {
    // peer_id → queue of (message_id, remaining_retries)
    pending: HashMap<String, VecDeque<(String, u32)>>,
}

impl Outbox {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, peer_id: String, message_id: String, max_retry: u32) {
        self.pending
            .entry(peer_id)
            .or_default()
            .push_back((message_id, max_retry));
    }

    pub fn has_pending(&self, peer_id: &str) -> bool {
        self.pending
            .get(peer_id)
            .map(|q| !q.is_empty())
            .unwrap_or(false)
    }

    pub fn ack(&mut self, message_id: &str) {
        for queue in self.pending.values_mut() {
            queue.retain(|(id, _)| id != message_id);
        }
    }
}
