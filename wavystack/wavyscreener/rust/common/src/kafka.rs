use anyhow::Result;
use rdkafka::config::ClientConfig;
use rdkafka::consumer::{Consumer, StreamConsumer};
use rdkafka::producer::FutureProducer;

pub mod topics {
    pub const RAW_MARKET_TRADES: &str = "raw.market.trades";
    pub const RAW_MARKET_QUOTES: &str = "raw.market.quotes";
    pub const RAW_MARKET_BARS_1M: &str = "raw.market.bars.1m";
    pub const RAW_NEWS: &str = "raw.news";
    pub const RAW_SEC_FILINGS: &str = "raw.sec.filings";
    pub const RAW_PRESS_RELEASES: &str = "raw.news.press_releases";
    pub const RAW_BIOTECH_FDA: &str = "raw.biotech.fda";
    pub const RAW_BIOTECH_TRIALS: &str = "raw.biotech.trials";
    pub const NORMALIZED_EVENTS: &str = "normalized.events";
    pub const SIGNALS_MOMENTUM: &str = "signals.momentum";
    pub const SIGNALS_CATALYST: &str = "signals.catalyst";
    pub const SIGNALS_RISK: &str = "signals.risk";
    pub const SCORES_COMPOSITE: &str = "scores.composite";
    pub const ALERTS_HIGH_PRIORITY: &str = "alerts.high_priority";
    pub const ALERTS_WATCH: &str = "alerts.watch";
}

pub fn create_producer(brokers: &str) -> Result<FutureProducer> {
    let producer: FutureProducer = ClientConfig::new()
        .set("bootstrap.servers", brokers)
        .set("message.timeout.ms", "5000")
        .set("queue.buffering.max.messages", "100000")
        .set("queue.buffering.max.ms", "5")
        .set("batch.num.messages", "1000")
        .set("compression.type", "lz4")
        .create()?;
    Ok(producer)
}

pub fn create_consumer(brokers: &str, group_id: &str, topics: &[&str]) -> Result<StreamConsumer> {
    let consumer: StreamConsumer = ClientConfig::new()
        .set("bootstrap.servers", brokers)
        .set("group.id", group_id)
        .set("auto.offset.reset", "latest")
        .set("enable.auto.commit", "true")
        .set("auto.commit.interval.ms", "1000")
        .create()?;

    consumer.subscribe(topics)?;
    Ok(consumer)
}
