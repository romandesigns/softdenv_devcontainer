use anyhow::Result;
use rdkafka::producer::{FutureProducer, FutureRecord};
use std::collections::HashSet;
use std::time::Duration;
use uuid::Uuid;
use wavyscreener_common::kafka::topics;

use crate::categorizer;

struct ParsedArticle {
    title: String,
    tickers: Vec<String>,
    url: String,
}

pub async fn poll_benzinga_news(producer: &FutureProducer, api_key: &str) -> Result<()> {
    if api_key.is_empty() {
        tracing::warn!("BENZINGA_API_KEY not set, skipping benzinga poller");
        return Ok(());
    }

    tracing::info!("starting benzinga news poller");

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()?;

    let mut seen: HashSet<String> = HashSet::new();

    loop {
        match fetch_and_parse(&client, api_key).await {
            Ok(articles) => {
                let mut new_count = 0;
                for article in &articles {
                    if seen.contains(&article.title) {
                        continue;
                    }
                    seen.insert(article.title.clone());

                    let category = categorizer::categorize_headline(&article.title);

                    let target_tickers = if article.tickers.is_empty() {
                        vec!["MARKET".to_string()]
                    } else {
                        article.tickers.clone()
                    };

                    for ticker in &target_tickers {
                        let event = serde_json::json!({
                            "id": Uuid::new_v4().to_string(),
                            "symbol": ticker,
                            "category": format!("{:?}", category),
                            "headline": article.title,
                            "source": "Benzinga",
                            "confidence": 0.90,
                            "raw_url": article.url,
                            "timestamp": time::OffsetDateTime::now_utc()
                                .format(&time::format_description::well_known::Rfc3339)
                                .unwrap_or_default(),
                        });

                        let payload = serde_json::to_string(&event)?;
                        let record = FutureRecord::to(topics::RAW_NEWS)
                            .key(ticker.as_str())
                            .payload(&payload);

                        if let Err((e, _)) = producer.send(record, Duration::from_secs(5)).await {
                            tracing::warn!(error = %e, "failed to publish benzinga event");
                        }
                    }
                    new_count += 1;
                }

                if new_count > 0 {
                    tracing::info!(count = new_count, "published benzinga news events");
                }

                if seen.len() > 5000 {
                    seen.clear();
                }
            }
            Err(e) => {
                tracing::error!(error = %e, "failed to fetch benzinga news");
            }
        }

        tokio::time::sleep(Duration::from_secs(3)).await;
    }
}

async fn fetch_and_parse(
    client: &reqwest::Client,
    api_key: &str,
) -> Result<Vec<ParsedArticle>> {
    // Benzinga v2 news returns XML by default
    let url = format!(
        "https://api.benzinga.com/api/v2/news?token={}&pageSize=20&displayOutput=full",
        api_key
    );

    let resp = client.get(&url).send().await?;
    if !resp.status().is_success() {
        anyhow::bail!("benzinga returned status {}", resp.status());
    }

    let body = resp.text().await?;
    parse_benzinga_xml(&body)
}

fn parse_benzinga_xml(xml: &str) -> Result<Vec<ParsedArticle>> {
    let mut articles = Vec::new();
    let mut reader = quick_xml::Reader::from_str(xml);
    let mut buf = Vec::new();

    let mut in_item = false;
    let mut in_stock_item = false;
    let mut current_tag = String::new();
    let mut title = String::new();
    let mut url = String::new();
    let mut tickers: Vec<String> = Vec::new();
    let mut stock_name = String::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(quick_xml::events::Event::Start(ref e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if name == "item" {
                    if in_item {
                        // nested <item> inside <stocks> or <image>
                        in_stock_item = true;
                    } else {
                        in_item = true;
                        title.clear();
                        url.clear();
                        tickers.clear();
                    }
                }
                current_tag = name;
            }
            Ok(quick_xml::events::Event::End(ref e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if name == "item" {
                    if in_stock_item {
                        if !stock_name.is_empty() {
                            tickers.push(stock_name.clone());
                            stock_name.clear();
                        }
                        in_stock_item = false;
                    } else if in_item {
                        if !title.is_empty() {
                            articles.push(ParsedArticle {
                                title: title.clone(),
                                tickers: tickers.clone(),
                                url: url.clone(),
                            });
                        }
                        in_item = false;
                    }
                }
                current_tag.clear();
            }
            Ok(quick_xml::events::Event::Text(ref e)) => {
                if in_item {
                    let text = e.unescape().unwrap_or_default().to_string();
                    if in_stock_item && current_tag == "name" {
                        stock_name = text;
                    } else if !in_stock_item {
                        match current_tag.as_str() {
                            "title" => title = text,
                            "url" => url = text,
                            _ => {}
                        }
                    }
                }
            }
            Ok(quick_xml::events::Event::Eof) => break,
            Err(e) => {
                tracing::warn!(error = %e, "xml parse error in benzinga response");
                break;
            }
            _ => {}
        }
        buf.clear();
    }

    Ok(articles)
}
