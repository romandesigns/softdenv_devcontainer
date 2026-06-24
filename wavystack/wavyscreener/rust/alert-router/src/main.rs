mod discord;
mod telegram;
mod throttle;
mod websocket;

use anyhow::Result;
use futures_util::StreamExt;
use rdkafka::consumer::StreamConsumer;
use rdkafka::Message;
use std::sync::Arc;
use tokio::sync::broadcast;
use tracing_subscriber::EnvFilter;
use wavyscreener_common::kafka::topics;
use wavyscreener_common::models::ScoredAlert;
use wavyscreener_common::AppConfig;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .json()
        .init();

    tracing::info!("alert router starting");

    let config = AppConfig::load()?;

    let telegram_token = std::env::var("TELEGRAM_BOT_TOKEN").unwrap_or_default();
    let telegram_chat_id = std::env::var("TELEGRAM_CHAT_ID").unwrap_or_default();
    let discord_webhook_url = std::env::var("DISCORD_WEBHOOK_URL").unwrap_or_default();

    // Broadcast channel for WebSocket clients
    let (ws_tx, _) = broadcast::channel::<String>(256);
    let ws_tx = Arc::new(ws_tx);

    // Start WebSocket server
    let ws_tx_server = ws_tx.clone();
    let ws_handle = tokio::spawn(async move {
        if let Err(e) = websocket::run_websocket_server(ws_tx_server).await {
            tracing::error!(error = %e, "websocket server exited with error");
        }
    });

    // Create throttle state
    let throttle = Arc::new(throttle::AlertThrottle::new());

    // Consume from alerts.high_priority
    let consumer: StreamConsumer = wavyscreener_common::kafka::create_consumer(
        &config.kafka.brokers,
        "alert-router",
        &[topics::ALERTS_HIGH_PRIORITY],
    )?;

    let http_client = reqwest::Client::new();

    let consumer_handle = tokio::spawn(async move {
        let mut stream = consumer.stream();
        while let Some(result) = stream.next().await {
            match result {
                Ok(msg) => {
                    if let Some(payload) = msg.payload() {
                        match serde_json::from_slice::<ScoredAlert>(payload) {
                            Ok(alert) => {
                                // Check throttle
                                if throttle.is_throttled(&alert.symbol) {
                                    tracing::debug!(
                                        symbol = %alert.symbol,
                                        "alert throttled (duplicate within 5 min)"
                                    );
                                    continue;
                                }
                                throttle.record(&alert.symbol);

                                tracing::info!(
                                    symbol = %alert.symbol,
                                    score = alert.score,
                                    alert_type = ?alert.alert_type,
                                    "routing alert"
                                );

                                // Fan out to WebSocket clients
                                if let Ok(json) = serde_json::to_string(&alert) {
                                    let _ = ws_tx.send(json);
                                }

                                // Send to Telegram
                                if !telegram_token.is_empty() && !telegram_chat_id.is_empty() {
                                    let client = http_client.clone();
                                    let token = telegram_token.clone();
                                    let chat_id = telegram_chat_id.clone();
                                    let alert_clone = alert.clone();
                                    tokio::spawn(async move {
                                        if let Err(e) = telegram::send_alert(
                                            &client,
                                            &token,
                                            &chat_id,
                                            &alert_clone,
                                        )
                                        .await
                                        {
                                            tracing::error!(error = %e, "telegram send failed");
                                        }
                                    });
                                }

                                // Send to Discord
                                if !discord_webhook_url.is_empty() {
                                    let client = http_client.clone();
                                    let webhook = discord_webhook_url.clone();
                                    let alert_clone = alert.clone();
                                    tokio::spawn(async move {
                                        if let Err(e) =
                                            discord::send_alert(&client, &webhook, &alert_clone)
                                                .await
                                        {
                                            tracing::error!(error = %e, "discord send failed");
                                        }
                                    });
                                }
                            }
                            Err(e) => {
                                tracing::debug!(error = %e, "failed to parse scored alert");
                            }
                        }
                    }
                }
                Err(e) => {
                    tracing::error!(error = %e, "kafka consumer error");
                }
            }
        }
    });

    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            tracing::info!("shutting down alert router");
        }
        r = ws_handle => {
            tracing::warn!("websocket server ended: {:?}", r);
        }
        r = consumer_handle => {
            tracing::warn!("consumer ended: {:?}", r);
        }
    }

    Ok(())
}
