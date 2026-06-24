mod edgar;
mod parser;
mod producer;

use anyhow::Result;
use tracing_subscriber::EnvFilter;
use wavyscreener_common::AppConfig;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .json()
        .init();

    tracing::info!("SEC filing ingestor starting");

    let config = AppConfig::load()?;
    let kafka_producer = wavyscreener_common::kafka::create_producer(&config.kafka.brokers)?;

    let producer_edgar = kafka_producer.clone();
    let edgar_handle = tokio::spawn(async move {
        if let Err(e) = edgar::poll_edgar_filings(&producer_edgar).await {
            tracing::error!(error = %e, "edgar poller exited with error");
        }
    });

    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            tracing::info!("shutting down filing ingestor");
        }
        r = edgar_handle => {
            tracing::warn!("edgar task ended: {:?}", r);
        }
    }

    Ok(())
}
