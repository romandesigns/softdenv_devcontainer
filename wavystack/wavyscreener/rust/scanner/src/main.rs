mod relative_volume;
mod price_momentum;
mod premarket;

use anyhow::Result;
use futures_util::StreamExt;
use rdkafka::consumer::StreamConsumer;
use rdkafka::Message as KafkaMessage;
use tracing_subscriber::EnvFilter;
use wavyscreener_common::kafka::topics;
use wavyscreener_common::models::Trade;
use wavyscreener_common::AppConfig;

use relative_volume::VolumeTracker;
use price_momentum::MomentumTracker;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .json()
        .init();

    tracing::info!("starting momentum scanner");

    let config = AppConfig::load()?;
    let redis_client = wavyscreener_common::redis::create_client(&config.redis.url)?;
    let mut redis_conn = redis_client.get_multiplexed_async_connection().await?;
    let kafka_producer = wavyscreener_common::kafka::create_producer(&config.kafka.brokers)?;

    let consumer: StreamConsumer = wavyscreener_common::kafka::create_consumer(
        &config.kafka.brokers,
        "scanner-group",
        &[topics::RAW_MARKET_TRADES],
    )?;

    let mut volume_tracker = VolumeTracker::new();
    let mut momentum_tracker = MomentumTracker::new();

    tracing::info!("consuming from {}", topics::RAW_MARKET_TRADES);

    let mut stream = consumer.stream();
    while let Some(result) = stream.next().await {
        match result {
            Ok(msg) => {
                if let Some(payload) = msg.payload() {
                    match serde_json::from_slice::<Trade>(payload) {
                        Ok(trade) => {
                            volume_tracker.update(&trade);
                            momentum_tracker.update(&trade);

                            if let Some(signal) = volume_tracker.check_signal(
                                &trade.symbol,
                                &momentum_tracker,
                            ) {
                                if let Err(e) = publish_signal(
                                    &signal,
                                    &kafka_producer,
                                    &mut redis_conn,
                                ).await {
                                    tracing::warn!(error = %e, "failed to publish signal");
                                }
                            }
                        }
                        Err(e) => {
                            tracing::warn!(error = %e, "failed to parse trade");
                        }
                    }
                }
            }
            Err(e) => {
                tracing::error!(error = %e, "kafka consume error");
            }
        }
    }

    Ok(())
}

async fn publish_signal(
    signal: &wavyscreener_common::models::MomentumSignal,
    producer: &rdkafka::producer::FutureProducer,
    redis_conn: &mut redis::aio::MultiplexedConnection,
) -> Result<()> {
    use rdkafka::producer::FutureRecord;
    use redis::AsyncCommands;

    let payload = serde_json::to_string(signal)?;

    // Publish to Kafka
    let record = FutureRecord::to(topics::SIGNALS_MOMENTUM)
        .key(&signal.symbol)
        .payload(&payload);

    producer
        .send(record, std::time::Duration::from_secs(1))
        .await
        .map_err(|(e, _)| anyhow::anyhow!("kafka send error: {}", e))?;

    // Update Redis snapshot
    let snapshot_key = wavyscreener_common::redis::keys::ticker_snapshot(&signal.symbol);
    let _: () = redis_conn.hset_multiple(
        &snapshot_key,
        &[
            ("price", signal.price.to_string()),
            ("change_pct", signal.change_pct.to_string()),
            ("volume", signal.volume.to_string()),
            ("relative_volume", signal.relative_volume.to_string()),
            ("vwap", signal.vwap.to_string()),
        ],
    ).await?;
    let _: () = redis_conn.expire(&snapshot_key, 86400).await?;

    // Update ranked set
    let _: () = redis_conn.zadd(
        wavyscreener_common::redis::keys::RANK_VOLUME_ACCELERATION,
        &signal.symbol,
        signal.relative_volume,
    ).await?;

    tracing::info!(
        symbol = %signal.symbol,
        rvol = signal.relative_volume,
        change_pct = signal.change_pct,
        "momentum signal"
    );

    Ok(())
}
