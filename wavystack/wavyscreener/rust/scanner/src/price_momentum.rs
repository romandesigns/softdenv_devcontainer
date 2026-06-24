use std::collections::HashMap;
use wavyscreener_common::models::Trade;

struct SymbolMomentum {
    first_price: f64,
    last_price: f64,
    high: f64,
    low: f64,
    vwap_numerator: f64,
    vwap_volume: u64,
}

pub struct MomentumTracker {
    symbols: HashMap<String, SymbolMomentum>,
}

impl MomentumTracker {
    pub fn new() -> Self {
        Self {
            symbols: HashMap::new(),
        }
    }

    pub fn update(&mut self, trade: &Trade) {
        let entry = self
            .symbols
            .entry(trade.symbol.clone())
            .or_insert_with(|| SymbolMomentum {
                first_price: trade.price,
                last_price: trade.price,
                high: trade.price,
                low: trade.price,
                vwap_numerator: 0.0,
                vwap_volume: 0,
            });

        entry.last_price = trade.price;
        if trade.price > entry.high {
            entry.high = trade.price;
        }
        if trade.price < entry.low {
            entry.low = trade.price;
        }
        entry.vwap_numerator += trade.price * trade.size as f64;
        entry.vwap_volume += trade.size as u64;
    }

    pub fn get_stats(&self, symbol: &str) -> Option<(f64, f64, f64)> {
        let m = self.symbols.get(symbol)?;
        let change_pct = if m.first_price > 0.0 {
            ((m.last_price - m.first_price) / m.first_price) * 100.0
        } else {
            0.0
        };
        let vwap = if m.vwap_volume > 0 {
            m.vwap_numerator / m.vwap_volume as f64
        } else {
            m.last_price
        };
        Some((m.last_price, change_pct, vwap))
    }
}
