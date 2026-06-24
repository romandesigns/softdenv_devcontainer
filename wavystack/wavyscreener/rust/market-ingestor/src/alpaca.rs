use anyhow::Result;
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use tokio_tungstenite::{connect_async, tungstenite::Message};
use wavyscreener_common::config::AlpacaConfig;

use crate::normalizer;
use crate::producer::MarketProducer;

fn active_symbols() -> Vec<String> {
    // Starter watchlist — kept small for Alpaca free tier limits
    // Phase 2: dynamic subscription based on premarket scanners
    [
        "AAPL", "MSFT", "NVDA", "TSLA", "AMD", "AMZN", "META",
        "SPY", "QQQ", "SOFI", "PLTR", "COIN", "SMCI", "ARM",
        "IONQ", "RGTI", "SOUN", "RKLB", "GME", "NIO",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

pub struct AlpacaClient {
    ws_url: String,
    api_key: String,
    api_secret: String,
}

#[derive(Debug, Serialize)]
struct AuthMessage {
    action: String,
    key: String,
    secret: String,
}

#[derive(Debug, Serialize)]
struct SubscribeMessage {
    action: String,
    trades: Vec<String>,
    quotes: Vec<String>,
    bars: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum AlpacaMessage {
    Array(Vec<AlpacaEvent>),
}

#[derive(Debug, Deserialize)]
pub struct AlpacaEvent {
    #[serde(rename = "T")]
    pub msg_type: String,
    #[serde(rename = "S")]
    pub symbol: Option<String>,
    #[serde(rename = "p")]
    pub price: Option<f64>,
    #[serde(rename = "s")]
    pub size: Option<u32>,
    #[serde(rename = "t")]
    pub timestamp: Option<String>,
    #[serde(rename = "c")]
    pub conditions: Option<Vec<String>>,
    // Quote fields
    #[serde(rename = "bp")]
    pub bid_price: Option<f64>,
    #[serde(rename = "bs")]
    pub bid_size: Option<u32>,
    #[serde(rename = "ap")]
    pub ask_price: Option<f64>,
    #[serde(rename = "as")]
    pub ask_size: Option<u32>,
    // Bar fields
    #[serde(rename = "o")]
    pub open: Option<f64>,
    #[serde(rename = "h")]
    pub high: Option<f64>,
    #[serde(rename = "l")]
    pub low: Option<f64>,
    #[serde(rename = "v")]
    pub volume: Option<u64>,
    #[serde(rename = "vw")]
    pub vwap: Option<f64>,
    #[serde(rename = "n")]
    pub trade_count: Option<u32>,
    // Auth/status fields
    pub msg: Option<String>,
}

impl AlpacaClient {
    pub fn new(config: &AlpacaConfig) -> Self {
        Self {
            ws_url: config.data_ws_url.clone(),
            api_key: config.api_key.clone(),
            api_secret: config.api_secret.clone(),
        }
    }

    pub async fn connect_and_stream(&mut self, producer: MarketProducer) -> Result<()> {
        loop {
            match self.run_connection(&producer).await {
                Ok(()) => tracing::warn!("websocket closed, reconnecting in 5s"),
                Err(e) => tracing::error!(error = %e, "websocket error, reconnecting in 5s"),
            }
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        }
    }

    async fn run_connection(&self, producer: &MarketProducer) -> Result<()> {
        tracing::info!(url = %self.ws_url, "connecting to Alpaca WebSocket");

        let (ws_stream, _) = connect_async(&self.ws_url).await?;
        let (mut write, mut read) = ws_stream.split();

        // Wait for welcome
        if let Some(msg) = read.next().await {
            let msg = msg?;
            tracing::info!(msg = %msg, "received welcome");
        }

        // Authenticate
        let auth = AuthMessage {
            action: "auth".to_string(),
            key: self.api_key.clone(),
            secret: self.api_secret.clone(),
        };
        write.send(Message::Text(serde_json::to_string(&auth)?.into())).await?;

        if let Some(msg) = read.next().await {
            let msg = msg?;
            tracing::info!(msg = %msg, "auth response");
        }

        // Subscribe to active tickers — trades only to stay within free tier limits
        let symbols = active_symbols();
        let subscribe = SubscribeMessage {
            action: "subscribe".to_string(),
            trades: symbols,
            quotes: vec![],
            bars: vec![],
        };
        write.send(Message::Text(serde_json::to_string(&subscribe)?.into())).await?;

        if let Some(msg) = read.next().await {
            let msg = msg?;
            tracing::info!(msg = %msg, "subscribe response");
        }

        tracing::info!("streaming market data");
        let mut count: u64 = 0;

        while let Some(msg) = read.next().await {
            let msg = msg?;
            if let Message::Text(text) = msg {
                match serde_json::from_str::<AlpacaMessage>(&text) {
                    Ok(AlpacaMessage::Array(events)) => {
                        for event in events {
                            if let Err(e) = normalizer::process_event(&event, producer).await {
                                tracing::warn!(error = %e, "failed to process event");
                            }
                            count += 1;
                            if count % 10_000 == 0 {
                                tracing::info!(count, "events processed");
                            }
                        }
                    }
                    Err(e) => {
                        tracing::warn!(error = %e, raw = %text, "failed to parse message");
                    }
                }
            }
        }

        Ok(())
    }
}
