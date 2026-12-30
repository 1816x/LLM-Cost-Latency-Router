use super::{Request, TOKENS};
use sha2::{Digest, Sha256};
use std::{
    collections::VecDeque,
    sync::Mutex,
    time::{Duration, Instant},
};
type Key = [u8; 32];
type Parts = [&'static str; TOKENS.len()];
pub struct Cache {
    capacity: usize,
    ttl: Duration,
    entries: Mutex<VecDeque<(Instant, Key, Parts)>>,
}
impl Cache {
    pub fn new(capacity: usize, ttl_ms: u64) -> Self {
        Self {
            capacity,
            ttl: Duration::from_millis(ttl_ms),
            entries: Mutex::default(),
        }
    }
    pub fn key(&self, tenant: &str, r: &Request, model: &str) -> Option<Key> {
        (self.capacity > 0 && !r.bypass_cache && r.temperature == 0.).then(|| {
            // Eligibility fixes temperature at zero. Canonicalize the sign bit.
            let bytes =
                serde_json::to_vec(&(tenant, model, &r.messages, 0.0_f64, r.stream)).unwrap();
            Sha256::digest(bytes).into()
        })
    }
    pub fn get(&self, key: Key) -> Option<Parts> {
        let mut entries = self.entries.lock().unwrap();
        while entries.front().is_some_and(|e| e.0.elapsed() >= self.ttl) {
            entries.pop_front();
        }
        entries.iter().find(|e| e.1 == key).map(|e| e.2)
    }
    pub fn insert(&self, key: Option<Key>, parts: Parts) {
        if let Some(k) = key {
            let mut entries = self.entries.lock().unwrap();
            entries.retain(|e| e.1 != k);
            if entries.len() >= self.capacity {
                entries.pop_front();
            }
            entries.push_back((Instant::now(), k, parts));
        }
    }
}
