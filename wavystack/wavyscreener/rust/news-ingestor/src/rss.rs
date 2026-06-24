use anyhow::Result;
use quick_xml::events::Event;
use quick_xml::Reader;
use rdkafka::producer::{FutureProducer, FutureRecord};
use std::collections::HashSet;
use std::time::Duration;
use time::OffsetDateTime;
use uuid::Uuid;
use wavyscreener_common::kafka::topics;
use wavyscreener_common::models::{CatalystEvent, CatalystSource};

use crate::categorizer;

struct RssFeed {
    url: &'static str,
    source: CatalystSource,
}

const RSS_FEEDS: &[RssFeed] = &[
    RssFeed {
        url: "https://www.globenewswire.com/RssFeed/subjectcode/01-BUS/feedTitle/GlobeNewswire%20-%20Business",
        source: CatalystSource::GlobeNewswire,
    },
    RssFeed {
        url: "https://www.prnewswire.com/rss/news-releases-list.rss",
        source: CatalystSource::PrNewswire,
    },
    RssFeed {
        url: "https://feed.businesswire.com/rss/home/?rss=G1QFDERJXkJeEFpRWA==",
        source: CatalystSource::BusinessWire,
    },
];

#[derive(Debug)]
struct RssItem {
    title: String,
    link: Option<String>,
}

pub async fn poll_rss_feeds(producer: &FutureProducer) -> Result<()> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()?;
    let mut seen_titles: HashSet<String> = HashSet::new();

    tracing::info!("starting RSS feed poller");

    loop {
        for feed in RSS_FEEDS {
            match fetch_and_parse_rss(&client, feed.url).await {
                Ok(items) => {
                    let mut published = 0u32;
                    for item in items {
                        if seen_titles.contains(&item.title) {
                            continue;
                        }
                        seen_titles.insert(item.title.clone());

                        let tickers = categorizer::extract_tickers(&item.title);
                        if tickers.is_empty() {
                            continue;
                        }

                        let category = categorizer::categorize_headline(&item.title);

                        for symbol in &tickers {
                            let event = CatalystEvent {
                                id: Uuid::new_v4(),
                                symbol: symbol.clone(),
                                category,
                                headline: item.title.clone(),
                                source: feed.source,
                                confidence: 0.6,
                                raw_url: item.link.clone(),
                                timestamp: OffsetDateTime::now_utc(),
                            };

                            let payload = serde_json::to_string(&event)?;
                            let record = FutureRecord::to(topics::RAW_PRESS_RELEASES)
                                .key(symbol.as_str())
                                .payload(&payload);

                            if let Err((e, _)) =
                                producer.send(record, Duration::from_secs(5)).await
                            {
                                tracing::error!(error = %e, symbol = %symbol, "failed to publish rss event");
                            } else {
                                published += 1;
                            }
                        }
                    }
                    if published > 0 {
                        tracing::info!(
                            count = published,
                            source = ?feed.source,
                            "published rss press release events"
                        );
                    }
                }
                Err(e) => {
                    tracing::error!(error = %e, url = feed.url, "failed to fetch/parse rss feed");
                }
            }
        }

        // Trim seen set to prevent unbounded growth
        if seen_titles.len() > 20_000 {
            seen_titles.clear();
        }

        tokio::time::sleep(Duration::from_secs(10)).await;
    }
}

async fn fetch_and_parse_rss(client: &reqwest::Client, url: &str) -> Result<Vec<RssItem>> {
    let resp = client.get(url).send().await?;
    if !resp.status().is_success() {
        anyhow::bail!("RSS feed returned status {}", resp.status());
    }
    let body = resp.text().await?;
    parse_rss_xml(&body)
}

fn parse_rss_xml(xml: &str) -> Result<Vec<RssItem>> {
    let mut reader = Reader::from_str(xml);
    let mut items = Vec::new();

    let mut in_item = false;
    let mut in_title = false;
    let mut in_link = false;
    let mut current_title = String::new();
    let mut current_link = String::new();

    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                let name = e.name();
                let local = name.as_ref();
                match local {
                    b"item" | b"entry" => {
                        in_item = true;
                        current_title.clear();
                        current_link.clear();
                    }
                    b"title" if in_item => {
                        in_title = true;
                    }
                    b"link" if in_item => {
                        in_link = true;
                        // Atom feeds use href attribute on link element
                        if let Ok(Event::Empty(_)) = reader.read_event_into(&mut Vec::new()) {
                            // Skip; already consumed
                        }
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref() == b"href" {
                                current_link =
                                    String::from_utf8_lossy(&attr.value).to_string();
                            }
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::Text(ref e)) => {
                if in_title {
                    current_title
                        .push_str(&e.unescape().unwrap_or_default());
                } else if in_link {
                    current_link
                        .push_str(&e.unescape().unwrap_or_default());
                }
            }
            Ok(Event::End(ref e)) => {
                let name = e.name();
                let local = name.as_ref();
                match local {
                    b"item" | b"entry" => {
                        if in_item && !current_title.is_empty() {
                            items.push(RssItem {
                                title: current_title.clone(),
                                link: if current_link.is_empty() {
                                    None
                                } else {
                                    Some(current_link.clone())
                                },
                            });
                        }
                        in_item = false;
                    }
                    b"title" => {
                        in_title = false;
                    }
                    b"link" => {
                        in_link = false;
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => {
                tracing::warn!(error = %e, "xml parse error, stopping");
                break;
            }
            _ => {}
        }
        buf.clear();
    }

    Ok(items)
}
