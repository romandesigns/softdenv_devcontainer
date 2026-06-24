use std::collections::HashMap;

pub struct PremarketTracker {
    highs: HashMap<String, f64>,
}

impl PremarketTracker {
    pub fn new() -> Self {
        Self {
            highs: HashMap::new(),
        }
    }

    pub fn update(&mut self, symbol: &str, price: f64) {
        let high = self.highs.entry(symbol.to_string()).or_insert(price);
        if price > *high {
            *high = price;
        }
    }

    pub fn get_high(&self, symbol: &str) -> Option<f64> {
        self.highs.get(symbol).copied()
    }

    pub fn clear(&mut self) {
        self.highs.clear();
    }
}
