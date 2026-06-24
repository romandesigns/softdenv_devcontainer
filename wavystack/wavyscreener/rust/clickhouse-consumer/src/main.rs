use anyhow::Result;
use clickhouse::Row;
use futures_util::StreamExt;
use rdkafka::consumer::StreamConsumer;
use rdkafka::Message as KafkaMessage;
use serde::Serialize;
use tracing_subscriber::EnvFilter;
use wavyscreener_common::kafka::topics;
use wavyscreener_common::models::{Bar, CatalystEvent, MomentumSignal, Trade};
use wavyscreener_common::AppConfig;

#[derive(Row, Serialize)]
struct ChTrade {
    symbol: String,
    price: f64,
    size: u32,
    #[serde(with = "clickhouse::serde::time::datetime64::millis")]
    timestamp: time::OffsetDateTime,
    conditions: Vec<String>,
    source: String,
}

#[derive(Row, Serialize)]
struct ChBar {
    symbol: String,
    open: f64,
    high: f64,
    low: f64,
    close: f64,
    volume: u64,
    vwap: f64,
    trade_count: u32,
    #[serde(with = "clickhouse::serde::time::datetime64::millis")]
    timestamp: time::OffsetDateTime,
    source: String,
}

#[derive(Row, Serialize)]
struct ChCatalystEvent {
    id: uuid::Uuid,
    symbol: String,
    category: String,
    headline: String,
    source: String,
    confidence: f32,
    raw_url: Option<String>,
    #[serde(with = "clickhouse::serde::time::datetime64::millis")]
    timestamp: time::OffsetDateTime,
}

#[derive(Row, Serialize)]
struct ChMomentumSignal {
    symbol: String,
    price: f64,
    change_pct: f64,
    volume: u64,
    relative_volume: f64,
    vwap: f64,
    gap_pct: Option<f64>,
    premarket_high: Option<f64>,
    is_halted: u8,
    #[serde(with = "clickhouse::serde::time::datetime64::millis")]
    timestamp: time::OffsetDateTime,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .json()
        .init();

    tracing::info!("starting ClickHouse consumer");

    let config = AppConfig::load()?;
    let ch = wavyscreener_common::clickhouse::create_client(&config.clickhouse.url, &config.clickhouse.db)?;

    let consumer: StreamConsumer = wavyscreener_common::kafka::create_consumer(
        &config.kafka.brokers,
        "clickhouse-consumer-group",
        &[
            topics::RAW_MARKET_TRADES,
            topics::RAW_MARKET_BARS_1M,
            topics::SIGNALS_MOMENTUM,
            topics::SIGNALS_CATALYST,
        ],
    )?;

    let mut trade_buf: Vec<ChTrade> = Vec::with_capacity(1000);
    let mut bar_buf: Vec<ChBar> = Vec::with_capacity(100);
    let mut signal_buf: Vec<ChMomentumSignal> = Vec::with_capacity(100);
    let mut catalyst_buf: Vec<ChCatalystEvent> = Vec::with_capacity(50);
    let mut last_flush = std::time::Instant::now();

    let mut stream = consumer.stream();
    tracing::info!("consuming from market + signal topics");

    while let Some(result) = stream.next().await {
        match result {
            Ok(msg) => {
                let topic = msg.topic();
                if let Some(payload) = msg.payload() {
                    match topic {
                        t if t == topics::RAW_MARKET_TRADES => {
                            if let Ok(trade) = serde_json::from_slice::<Trade>(payload) {
                                trade_buf.push(ChTrade {
                                    symbol: trade.symbol,
                                    price: trade.price,
                                    size: trade.size,
                                    timestamp: trade.timestamp,
                                    conditions: trade.conditions,
                                    source: format!("{:?}", trade.source),
                                });
                            }
                        }
                        t if t == topics::RAW_MARKET_BARS_1M => {
                            if let Ok(bar) = serde_json::from_slice::<Bar>(payload) {
                                bar_buf.push(ChBar {
                                    symbol: bar.symbol,
                                    open: bar.open,
                                    high: bar.high,
                                    low: bar.low,
                                    close: bar.close,
                                    volume: bar.volume,
                                    vwap: bar.vwap,
                                    trade_count: bar.trade_count,
                                    timestamp: bar.timestamp,
                                    source: format!("{:?}", bar.source),
                                });
                            }
                        }
                        t if t == topics::SIGNALS_MOMENTUM => {
                            if let Ok(sig) = serde_json::from_slice::<MomentumSignal>(payload) {
                                signal_buf.push(ChMomentumSignal {
                                    symbol: sig.symbol,
                                    price: sig.price,
                                    change_pct: sig.change_pct,
                                    volume: sig.volume,
                                    relative_volume: sig.relative_volume,
                                    vwap: sig.vwap,
                                    gap_pct: sig.gap_pct,
                                    premarket_high: sig.premarket_high,
                                    is_halted: sig.is_halted as u8,
                                    timestamp: sig.timestamp,
                                });
                            }
                        }
                        t if t == topics::SIGNALS_CATALYST => {
                            if let Ok(evt) = serde_json::from_slice::<CatalystEvent>(payload) {
                                catalyst_buf.push(ChCatalystEvent {
                                    id: evt.id,
                                    symbol: evt.symbol,
                                    category: format!("{:?}", evt.category),
                                    headline: evt.headline,
                                    source: format!("{:?}", evt.source),
                                    confidence: evt.confidence,
                                    raw_url: evt.raw_url,
                                    timestamp: evt.timestamp,
                                });
                            }
                        }
                        _ => {}
                    }
                }
            }
            Err(e) => tracing::error!(error = %e, "kafka consume error"),
        }

        if last_flush.elapsed() >= std::time::Duration::from_secs(2)
            || trade_buf.len() >= 1000
        {
            flush_trades(&ch, &mut trade_buf).await;
            flush_bars(&ch, &mut bar_buf).await;
            flush_signals(&ch, &mut signal_buf).await;
            flush_catalysts(&ch, &mut catalyst_buf).await;
            last_flush = std::time::Instant::now();
        }
    }

    Ok(())
}

async fn flush_trades(ch: &clickhouse::Client, buf: &mut Vec<ChTrade>) {
    if buf.is_empty() {
        return;
    }
    let mut insert = ch.insert("trades").expect("insert trades");
    for row in buf.drain(..) {
        if let Err(e) = insert.write(&row).await {
            tracing::warn!(error = %e, "failed to write trade");
        }
    }
    if let Err(e) = insert.end().await {
        tracing::error!(error = %e, "failed to flush trades");
    } else {
        tracing::debug!("flushed trades to ClickHouse");
    }
}

async fn flush_bars(ch: &clickhouse::Client, buf: &mut Vec<ChBar>) {
    if buf.is_empty() {
        return;
    }
    let mut insert = ch.insert("bars_1m").expect("insert bars");
    for row in buf.drain(..) {
        if let Err(e) = insert.write(&row).await {
            tracing::warn!(error = %e, "failed to write bar");
        }
    }
    if let Err(e) = insert.end().await {
        tracing::error!(error = %e, "failed to flush bars");
    }
}

async fn flush_signals(ch: &clickhouse::Client, buf: &mut Vec<ChMomentumSignal>) {
    if buf.is_empty() {
        return;
    }
    let mut insert = ch.insert("momentum_signals").expect("insert signals");
    for row in buf.drain(..) {
        if let Err(e) = insert.write(&row).await {
            tracing::warn!(error = %e, "failed to write signal");
        }
    }
    if let Err(e) = insert.end().await {
        tracing::error!(error = %e, "failed to flush signals");
    }
}

async fn flush_catalysts(ch: &clickhouse::Client, buf: &mut Vec<ChCatalystEvent>) {
    if buf.is_empty() {
        return;
    }
    let mut insert = ch.insert("catalyst_events").expect("insert catalysts");
    for row in buf.drain(..) {
        if let Err(e) = insert.write(&row).await {
            tracing::warn!(error = %e, "failed to write catalyst");
        }
    }
    if let Err(e) = insert.end().await {
        tracing::error!(error = %e, "failed to flush catalysts");
    }
}
