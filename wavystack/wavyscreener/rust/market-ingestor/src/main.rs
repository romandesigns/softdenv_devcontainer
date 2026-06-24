mod alpaca;
mod normalizer;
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

    tracing::info!("starting market ingestor");

    let config = AppConfig::load()?;
    let kafka_producer = wavyscreener_common::kafka::create_producer(&config.kafka.brokers)?;

    let producer = producer::MarketProducer::new(kafka_producer);
    let mut client = alpaca::AlpacaClient::new(&config.alpaca);

    client.connect_and_stream(producer).await?;

    Ok(())
}
