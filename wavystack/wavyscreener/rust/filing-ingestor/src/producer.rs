use anyhow::Result;
use rdkafka::producer::{FutureProducer, FutureRecord};
use std::time::Duration;
use wavyscreener_common::kafka::topics;
use wavyscreener_common::models::CatalystEvent;

pub async fn publish_filing_event(producer: &FutureProducer, event: &CatalystEvent) -> Result<()> {
    let payload = serde_json::to_string(event)?;
    let record = FutureRecord::to(topics::RAW_SEC_FILINGS)
        .key(event.symbol.as_str())
        .payload(&payload);

    producer
        .send(record, Duration::from_secs(5))
        .await
        .map_err(|(e, _)| anyhow::anyhow!("kafka send failed: {}", e))?;

    tracing::debug!(
        symbol = %event.symbol,
        category = ?event.category,
        "published filing event"
    );

    Ok(())
}
