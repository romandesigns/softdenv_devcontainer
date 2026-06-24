use anyhow::Result;
use rdkafka::producer::FutureProducer;
use serde::Deserialize;
use std::collections::HashSet;
use std::time::Duration;
use time::OffsetDateTime;

use crate::parser;
use crate::producer;

const USER_AGENT: &str = "WavyScreener/1.0 (contact@wavyscreener.com)";

#[derive(Debug, Deserialize)]
struct EdgarSearchResponse {
    hits: EdgarHits,
}

#[derive(Debug, Deserialize)]
struct EdgarHits {
    #[serde(default)]
    hits: Vec<EdgarHit>,
}

#[derive(Debug, Deserialize)]
struct EdgarHit {
    #[serde(rename = "_source")]
    source: EdgarSource,
}

#[derive(Debug, Deserialize)]
struct EdgarSource {
    #[serde(default)]
    file_num: Option<String>,
    #[serde(default)]
    display_names: Vec<String>,
    #[serde(default)]
    entity_name: Option<String>,
    #[serde(default)]
    file_date: Option<String>,
    #[serde(default)]
    form_type: Option<String>,
    #[serde(default)]
    file_url: Option<String>,
    #[serde(default)]
    tickers: Vec<String>,
}

pub async fn poll_edgar_filings(producer: &FutureProducer) -> Result<()> {
    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(30))
        .build()?;

    let mut seen_urls: HashSet<String> = HashSet::new();

    tracing::info!("starting EDGAR filing poller");

    loop {
        let today = OffsetDateTime::now_utc().date();
        let today_str = format!(
            "{}-{:02}-{:02}",
            today.year(),
            today.month() as u8,
            today.day()
        );

        // Poll for 8-K filings (most time-sensitive)
        let url_8k = format!(
            "https://efts.sec.gov/LATEST/search-index?q=%228-K%22&dateRange=custom&startdt={}&enddt={}&forms=8-K",
            today_str, today_str
        );

        // Poll for other filing types
        let url_all = format!(
            "https://efts.sec.gov/LATEST/search-index?q=*&forms=8-K,S-1,424B,EFFECT&dateRange=custom&startdt={}",
            today_str
        );

        for url in [&url_8k, &url_all] {
            match fetch_edgar_search(&client, url).await {
                Ok(response) => {
                    for hit in response.hits.hits {
                        let file_url = hit.source.file_url.clone().unwrap_or_default();
                        if file_url.is_empty() || seen_urls.contains(&file_url) {
                            continue;
                        }
                        seen_urls.insert(file_url.clone());

                        let tickers = hit.source.tickers.clone();
                        let entity_name = hit.source.entity_name.clone().unwrap_or_default();
                        let form_type = hit.source.form_type.clone().unwrap_or_default();

                        // Attempt to parse the filing for catalyst events
                        match parser::parse_filing(
                            &client,
                            &file_url,
                            &form_type,
                            &entity_name,
                            &tickers,
                        )
                        .await
                        {
                            Ok(events) => {
                                for event in events {
                                    if let Err(e) =
                                        producer::publish_filing_event(producer, &event).await
                                    {
                                        tracing::error!(error = %e, "failed to publish filing event");
                                    }
                                }
                            }
                            Err(e) => {
                                tracing::debug!(error = %e, url = %file_url, "failed to parse filing");
                            }
                        }
                    }
                }
                Err(e) => {
                    tracing::error!(error = %e, url = %url, "failed to fetch EDGAR search");
                }
            }
        }

        // Trim seen set to prevent unbounded growth
        if seen_urls.len() > 10_000 {
            seen_urls.clear();
        }

        // SEC rate limit: 10 req/sec — 10s is aggressive but within limits
        tokio::time::sleep(Duration::from_secs(10)).await;
    }
}

async fn fetch_edgar_search(
    client: &reqwest::Client,
    url: &str,
) -> Result<EdgarSearchResponse> {
    let resp = client.get(url).send().await?;

    if !resp.status().is_success() {
        anyhow::bail!("EDGAR returned status {}", resp.status());
    }

    let data: EdgarSearchResponse = resp.json().await?;
    Ok(data)
}
