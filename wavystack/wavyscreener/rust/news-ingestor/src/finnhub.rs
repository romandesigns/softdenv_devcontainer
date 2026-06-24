use anyhow::Result;
use rdkafka::producer::{FutureProducer, FutureRecord};
use serde::Deserialize;
use std::collections::HashSet;
use std::time::Duration;
use time::OffsetDateTime;
use uuid::Uuid;
use wavyscreener_common::kafka::topics;
use wavyscreener_common::models::{CatalystEvent, CatalystSource};

use crate::categorizer;

#[derive(Debug, Deserialize)]
struct FinnhubNewsItem {
    headline: String,
    source: Option<String>,
    url: Option<String>,
    #[serde(default)]
    related: String,
    #[allow(dead_code)]
    datetime: Option<i64>,
    #[allow(dead_code)]
    id: Option<u64>,
}

pub async fn poll_finnhub_news(producer: &FutureProducer, api_key: &str) -> Result<()> {
    let client = reqwest::Client::new();
    let mut seen_headlines: HashSet<String> = HashSet::new();

    tracing::info!("starting finnhub news poller");

    loop {
        match fetch_news(&client, api_key).await {
            Ok(items) => {
                let mut published = 0u32;
                for item in items {
                    if seen_headlines.contains(&item.headline) {
                        continue;
                    }
                    seen_headlines.insert(item.headline.clone());

                    let tickers = extract_tickers_from_item(&item);
                    if tickers.is_empty() {
                        continue;
                    }

                    let category = categorizer::categorize_headline(&item.headline);

                    for symbol in &tickers {
                        let event = CatalystEvent {
                            id: Uuid::new_v4(),
                            symbol: symbol.clone(),
                            category,
                            headline: item.headline.clone(),
                            source: CatalystSource::Finnhub,
                            confidence: 0.7,
                            raw_url: item.url.clone(),
                            timestamp: OffsetDateTime::now_utc(),
                        };

                        let payload = serde_json::to_string(&event)?;
                        let record = FutureRecord::to(topics::RAW_NEWS)
                            .key(symbol.as_str())
                            .payload(&payload);

                        if let Err((e, _)) = producer.send(record, Duration::from_secs(5)).await {
                            tracing::error!(error = %e, symbol = %symbol, "failed to publish news event");
                        } else {
                            published += 1;
                        }
                    }
                }
                if published > 0 {
                    tracing::info!(count = published, "published finnhub news events");
                }
            }
            Err(e) => {
                tracing::error!(error = %e, "failed to fetch finnhub news");
            }
        }

        // Trim seen set to prevent unbounded growth
        if seen_headlines.len() > 10_000 {
            seen_headlines.clear();
        }

        tokio::time::sleep(Duration::from_secs(5)).await;
    }
}

async fn fetch_news(client: &reqwest::Client, api_key: &str) -> Result<Vec<FinnhubNewsItem>> {
    let url = format!(
        "https://finnhub.io/api/v1/news?category=general&token={}",
        api_key
    );
    let resp = client
        .get(&url)
        .timeout(Duration::from_secs(15))
        .send()
        .await?;

    if !resp.status().is_success() {
        anyhow::bail!("finnhub returned status {}", resp.status());
    }

    let items: Vec<FinnhubNewsItem> = resp.json().await?;
    Ok(items)
}

fn extract_tickers_from_item(item: &FinnhubNewsItem) -> Vec<String> {
    // Finnhub provides a "related" field with comma-separated tickers
    if !item.related.is_empty() {
        return item
            .related
            .split(',')
            .map(|s| s.trim().to_uppercase())
            .filter(|s| !s.is_empty() && s.len() <= 5)
            .collect();
    }

    // Fallback: extract from headline
    let tickers = categorizer::extract_tickers(&item.headline);
    // Only return if we got a small number (more likely to be actual tickers)
    if tickers.len() <= 3 {
        tickers
    } else {
        Vec::new()
    }
}
