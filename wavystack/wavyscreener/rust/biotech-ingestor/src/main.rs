mod clinicaltrials;
mod openfda;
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

    tracing::info!("biotech ingestor starting");

    let config = AppConfig::load()?;
    let kafka_producer = wavyscreener_common::kafka::create_producer(&config.kafka.brokers)?;

    let producer_ct = kafka_producer.clone();
    let ct_handle = tokio::spawn(async move {
        if let Err(e) = clinicaltrials::poll_clinical_trials(&producer_ct).await {
            tracing::error!(error = %e, "clinical trials poller exited with error");
        }
    });

    let producer_fda = kafka_producer.clone();
    let fda_handle = tokio::spawn(async move {
        if let Err(e) = openfda::poll_openfda_approvals(&producer_fda).await {
            tracing::error!(error = %e, "openfda poller exited with error");
        }
    });

    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            tracing::info!("shutting down biotech ingestor");
        }
        r = ct_handle => {
            tracing::warn!("clinical trials task ended: {:?}", r);
        }
        r = fda_handle => {
            tracing::warn!("openfda task ended: {:?}", r);
        }
    }

    Ok(())
}
