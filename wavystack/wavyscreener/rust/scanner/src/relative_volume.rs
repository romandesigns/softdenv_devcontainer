use std::collections::HashMap;
use time::OffsetDateTime;
use wavyscreener_common::models::{MomentumSignal, Trade};

use crate::price_momentum::MomentumTracker;

const RVOL_ALERT_THRESHOLD: f64 = 3.0;
const WINDOW_SECONDS: i64 = 300; // 5-minute rolling window

struct SymbolVolume {
    current_volume: u64,
    baseline_volume: u64,
    trade_count: u32,
    window_start: OffsetDateTime,
    last_update: OffsetDateTime,
}

pub struct VolumeTracker {
    symbols: HashMap<String, SymbolVolume>,
}

impl VolumeTracker {
    pub fn new() -> Self {
        Self {
            symbols: HashMap::new(),
        }
    }

    pub fn update(&mut self, trade: &Trade) {
        let entry = self.symbols.entry(trade.symbol.clone()).or_insert_with(|| {
            SymbolVolume {
                current_volume: 0,
                baseline_volume: 1,
                trade_count: 0,
                window_start: trade.timestamp,
                last_update: trade.timestamp,
            }
        });

        let elapsed = (trade.timestamp - entry.window_start).whole_seconds();
        if elapsed >= WINDOW_SECONDS {
            entry.baseline_volume = entry.current_volume.max(1);
            entry.current_volume = 0;
            entry.trade_count = 0;
            entry.window_start = trade.timestamp;
        }

        entry.current_volume += trade.size as u64;
        entry.trade_count += 1;
        entry.last_update = trade.timestamp;
    }

    pub fn check_signal(
        &self,
        symbol: &str,
        momentum: &MomentumTracker,
    ) -> Option<MomentumSignal> {
        let vol = self.symbols.get(symbol)?;
        let rvol = vol.current_volume as f64 / vol.baseline_volume.max(1) as f64;

        if rvol < RVOL_ALERT_THRESHOLD || vol.trade_count < 10 {
            return None;
        }

        let (price, change_pct, vwap) = momentum.get_stats(symbol)?;

        Some(MomentumSignal {
            symbol: symbol.to_string(),
            price,
            change_pct,
            volume: vol.current_volume,
            relative_volume: rvol,
            vwap,
            gap_pct: None,
            premarket_high: None,
            is_halted: false,
            timestamp: vol.last_update,
        })
    }
}
