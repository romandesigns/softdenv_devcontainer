mod catalyst_score;
mod composite;
mod momentum_score;
mod rankings;
mod risk_score;

use anyhow::Result;
use futures_util::StreamExt;
use rdkafka::consumer::StreamConsumer;
use rdkafka::Message;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use time::OffsetDateTime;
use tracing_subscriber::EnvFilter;
use wavyscreener_common::kafka::topics;
use wavyscreener_common::models::{CatalystEvent, MomentumSignal};
use wavyscreener_common::AppConfig;

/// In-memory state for a tracked symbol
#[derive(Debug, Clone)]
pub struct SymbolState {
    pub latest_signal: Option<MomentumSignal>,
    pub latest_catalyst: Option<CatalystEvent>,
    pub last_scored_at: Option<OffsetDateTime>,
}

type SymbolMap = Arc<RwLock<HashMap<String, SymbolState>>>;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .json()
        .init();

    tracing::info!("scoring engine starting");

    let config = AppConfig::load()?;

    let redis_client = wavyscreener_common::redis::create_client(&config.redis.url)?;
    let producer = wavyscreener_common::kafka::create_producer(&config.kafka.brokers)?;

    let symbols: SymbolMap = Arc::new(RwLock::new(HashMap::new()));

    // Consumer for momentum signals
    let momentum_consumer: StreamConsumer = wavyscreener_common::kafka::create_consumer(
        &config.kafka.brokers,
        "scoring-momentum",
        &[topics::SIGNALS_MOMENTUM],
    )?;

    // Consumer for catalyst signals
    let catalyst_consumer: StreamConsumer = wavyscreener_common::kafka::create_consumer(
        &config.kafka.brokers,
        "scoring-catalyst",
        &[topics::SIGNALS_CATALYST, topics::RAW_NEWS, topics::RAW_SEC_FILINGS, topics::RAW_BIOTECH_FDA, topics::RAW_BIOTECH_TRIALS],
    )?;

    // Task: consume momentum signals
    let symbols_momentum = symbols.clone();
    let momentum_handle = tokio::spawn(async move {
        let mut stream = momentum_consumer.stream();
        while let Some(result) = stream.next().await {
            match result {
                Ok(msg) => {
                    if let Some(payload) = msg.payload() {
                        match serde_json::from_slice::<MomentumSignal>(payload) {
                            Ok(signal) => {
                                let sym = signal.symbol.clone();
                                let mut map = symbols_momentum.write().await;
                                let state = map.entry(sym).or_insert_with(|| SymbolState {
                                    latest_signal: None,
                                    latest_catalyst: None,
                                    last_scored_at: None,
                                });
                                state.latest_signal = Some(signal);
                            }
                            Err(e) => {
                                tracing::debug!(error = %e, "failed to parse momentum signal");
                            }
                        }
                    }
                }
                Err(e) => {
                    tracing::error!(error = %e, "kafka momentum consumer error");
                }
            }
        }
    });

    // Task: consume catalyst events
    let symbols_catalyst = symbols.clone();
    let catalyst_handle = tokio::spawn(async move {
        let mut stream = catalyst_consumer.stream();
        while let Some(result) = stream.next().await {
            match result {
                Ok(msg) => {
                    if let Some(payload) = msg.payload() {
                        match serde_json::from_slice::<CatalystEvent>(payload) {
                            Ok(event) => {
                                let sym = event.symbol.clone();
                                let mut map = symbols_catalyst.write().await;
                                let state = map.entry(sym).or_insert_with(|| SymbolState {
                                    latest_signal: None,
                                    latest_catalyst: None,
                                    last_scored_at: None,
                                });
                                state.latest_catalyst = Some(event);
                            }
                            Err(e) => {
                                tracing::debug!(error = %e, "failed to parse catalyst event");
                            }
                        }
                    }
                }
                Err(e) => {
                    tracing::error!(error = %e, "kafka catalyst consumer error");
                }
            }
        }
    });

    // Task: periodic scoring sweep
    let symbols_scoring = symbols.clone();
    let scoring_handle = tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(5));
        loop {
            interval.tick().await;

            let snapshot: Vec<(String, SymbolState)> = {
                let map = symbols_scoring.read().await;
                map.iter()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect()
            };

            for (symbol, state) in &snapshot {
                match composite::compute_score(state) {
                    Some(scored_alert) => {
                        // Publish to alerts topic
                        let payload = match serde_json::to_string(&scored_alert) {
                            Ok(p) => p,
                            Err(e) => {
                                tracing::error!(error = %e, "failed to serialize scored alert");
                                continue;
                            }
                        };

                        let record = rdkafka::producer::FutureRecord::to(
                            topics::ALERTS_HIGH_PRIORITY,
                        )
                        .key(symbol.as_str())
                        .payload(&payload);

                        if let Err((e, _)) =
                            producer.send(record, std::time::Duration::from_secs(5)).await
                        {
                            tracing::error!(error = %e, symbol = %symbol, "failed to publish scored alert");
                        }

                        // Update Redis rankings
                        if let Err(e) = rankings::update_rankings(
                            &redis_client,
                            symbol,
                            &scored_alert,
                            state,
                        )
                        .await
                        {
                            tracing::debug!(error = %e, symbol = %symbol, "failed to update redis rankings");
                        }
                    }
                    None => {
                        // Score too low or no data
                    }
                }
            }

            // Update last scored timestamp
            {
                let mut map = symbols_scoring.write().await;
                let now = OffsetDateTime::now_utc();
                for (symbol, _) in &snapshot {
                    if let Some(state) = map.get_mut(symbol) {
                        state.last_scored_at = Some(now);
                    }
                }
            }
        }
    });

    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            tracing::info!("shutting down scoring engine");
        }
        r = momentum_handle => {
            tracing::warn!("momentum consumer ended: {:?}", r);
        }
        r = catalyst_handle => {
            tracing::warn!("catalyst consumer ended: {:?}", r);
        }
        r = scoring_handle => {
            tracing::warn!("scoring sweep ended: {:?}", r);
        }
    }

    Ok(())
}
