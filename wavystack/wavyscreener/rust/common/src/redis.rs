use anyhow::Result;
use redis::Client;

pub mod keys {
    pub const RANK_CATALYST_QUALITY: &str = "rank:catalyst_quality";
    pub const RANK_PREMARKET_MOMENTUM: &str = "rank:premarket_momentum";
    pub const RANK_VOLUME_ACCELERATION: &str = "rank:volume_acceleration";
    pub const RANK_FILING_RISK: &str = "rank:filing_risk";
    pub const RANK_LOW_FLOAT_WATCH: &str = "rank:low_float_watch";
    pub const ALERTS_STREAM: &str = "alerts:stream";

    pub fn ticker_snapshot(symbol: &str) -> String {
        format!("ticker:{}:snapshot", symbol)
    }

    pub fn ticker_signals(symbol: &str) -> String {
        format!("ticker:{}:signals", symbol)
    }
}

pub fn create_client(url: &str) -> Result<Client> {
    let client = Client::open(url)?;
    Ok(client)
}
