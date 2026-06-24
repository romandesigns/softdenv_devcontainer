mod benzinga;
mod categorizer;
mod finnhub;
mod rss;

use anyhow::Result;
use tracing_subscriber::EnvFilter;
use wavyscreener_common::AppConfig;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .json()
        .init();

    tracing::info!("news ingestor starting");

    let config = AppConfig::load()?;
    let producer = wavyscreener_common::kafka::create_producer(&config.kafka.brokers)?;

    let benzinga_api_key = std::env::var("BENZINGA_API_KEY").unwrap_or_default();
    let finnhub_api_key = std::env::var("FINNHUB_API_KEY").unwrap_or_default();

    // Benzinga — primary news source (every 15s)
    let producer_bz = producer.clone();
    let bz_key = benzinga_api_key.clone();
    let benzinga_handle = tokio::spawn(async move {
        if let Err(e) = benzinga::poll_benzinga_news(&producer_bz, &bz_key).await {
            tracing::error!(error = %e, "benzinga poller exited with error");
        }
    });

    // Finnhub — secondary news source (every 30s)
    let producer_finnhub = producer.clone();
    let fh_key = finnhub_api_key.clone();
    let finnhub_handle = tokio::spawn(async move {
        if let Err(e) = finnhub::poll_finnhub_news(&producer_finnhub, &fh_key).await {
            tracing::error!(error = %e, "finnhub poller exited with error");
        }
    });

    // RSS feeds — tertiary source (every 60s)
    let producer_rss = producer.clone();
    let rss_handle = tokio::spawn(async move {
        if let Err(e) = rss::poll_rss_feeds(&producer_rss).await {
            tracing::error!(error = %e, "rss monitor exited with error");
        }
    });

    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            tracing::info!("shutting down news ingestor");
        }
        r = benzinga_handle => {
            tracing::warn!("benzinga task ended: {:?}", r);
        }
        r = finnhub_handle => {
            tracing::warn!("finnhub task ended: {:?}", r);
        }
        r = rss_handle => {
            tracing::warn!("rss task ended: {:?}", r);
        }
    }

    Ok(())
}
