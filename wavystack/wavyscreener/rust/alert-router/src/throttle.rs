use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const THROTTLE_WINDOW: Duration = Duration::from_secs(300); // 5 minutes

/// Deduplicates alerts: same symbol within 5 minutes gets suppressed.
pub struct AlertThrottle {
    last_sent: Mutex<HashMap<String, Instant>>,
}

impl AlertThrottle {
    pub fn new() -> Self {
        Self {
            last_sent: Mutex::new(HashMap::new()),
        }
    }

    /// Returns true if the symbol has been alerted within the throttle window.
    pub fn is_throttled(&self, symbol: &str) -> bool {
        let map = self.last_sent.lock().unwrap();
        if let Some(last) = map.get(symbol) {
            last.elapsed() < THROTTLE_WINDOW
        } else {
            false
        }
    }

    /// Records that an alert was sent for this symbol.
    pub fn record(&self, symbol: &str) {
        let mut map = self.last_sent.lock().unwrap();
        map.insert(symbol.to_string(), Instant::now());

        // Periodic cleanup of old entries
        if map.len() > 1000 {
            map.retain(|_, v| v.elapsed() < THROTTLE_WINDOW);
        }
    }
}
