use anyhow::Result;
use rdkafka::producer::{FutureProducer, FutureRecord};
use std::time::Duration;
use wavyscreener_common::kafka::topics;
use wavyscreener_common::models::{Bar, Trade};

pub struct MarketProducer {
    producer: FutureProducer,
}

impl MarketProducer {
    pub fn new(producer: FutureProducer) -> Self {
        Self { producer }
    }

    pub async fn send_trade(&self, trade: &Trade) -> Result<()> {
        let payload = serde_json::to_string(trade)?;
        let record = FutureRecord::to(topics::RAW_MARKET_TRADES)
            .key(&trade.symbol)
            .payload(&payload);

        self.producer
            .send(record, Duration::from_secs(1))
            .await
            .map_err(|(e, _)| anyhow::anyhow!("kafka send error: {}", e))?;

        Ok(())
    }

    pub async fn send_bar(&self, bar: &Bar) -> Result<()> {
        let payload = serde_json::to_string(bar)?;
        let record = FutureRecord::to(topics::RAW_MARKET_BARS_1M)
            .key(&bar.symbol)
            .payload(&payload);

        self.producer
            .send(record, Duration::from_secs(1))
            .await
            .map_err(|(e, _)| anyhow::anyhow!("kafka send error: {}", e))?;

        Ok(())
    }
}
