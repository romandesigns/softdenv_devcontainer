use anyhow::Result;
use regex::Regex;
use std::sync::LazyLock;
use time::OffsetDateTime;
use uuid::Uuid;
use wavyscreener_common::models::{CatalystCategory, CatalystEvent, CatalystSource};

static OFFERING_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(registered\s+direct\s+offering|public\s+offering|prices?\s+offering|at[\-\s]the[\-\s]market|atm\s+agreement|shelf\s+registration|securities\s+purchase\s+agreement)").unwrap()
});

static REVERSE_SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(reverse\s+(stock\s+)?split|share\s+consolidation|ratio.*reverse)").unwrap()
});

static MERGER_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(merger\s+agreement|acquisition|definitive\s+agreement|business\s+combination|tender\s+offer|going\s+private)").unwrap()
});

static MATERIAL_AGREEMENT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(material\s+definitive\s+agreement|material\s+agreement|license\s+agreement|collaboration\s+agreement|supply\s+agreement|distribution\s+agreement)").unwrap()
});

static EARNINGS_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(results\s+of\s+operations|financial\s+results|quarterly\s+report|earnings)").unwrap()
});

static ITEM_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)Item\s+(\d+\.\d+)").unwrap()
});

pub async fn parse_filing(
    client: &reqwest::Client,
    url: &str,
    form_type: &str,
    entity_name: &str,
    tickers: &[String],
) -> Result<Vec<CatalystEvent>> {
    // Fetch filing text (limit body size)
    let full_url = if url.starts_with("http") {
        url.to_string()
    } else {
        format!("https://www.sec.gov/Archives/{}", url)
    };

    let resp = client
        .get(&full_url)
        .header("User-Agent", "WavyScreener/1.0 (contact@wavyscreener.com)")
        .send()
        .await?;

    if !resp.status().is_success() {
        anyhow::bail!("filing fetch returned status {}", resp.status());
    }

    // Only read first 50KB to avoid huge filings
    let body = resp.text().await?;
    let text = if body.len() > 50_000 {
        &body[..50_000]
    } else {
        &body
    };

    let mut events = Vec::new();
    let symbols = if tickers.is_empty() {
        // Try to extract ticker from entity name (fallback)
        vec![entity_name.to_uppercase()]
    } else {
        tickers.to_vec()
    };

    let primary_symbol = symbols.first().cloned().unwrap_or_default();
    if primary_symbol.is_empty() {
        return Ok(events);
    }

    match form_type.to_uppercase().as_str() {
        f if f.starts_with("8-K") => {
            events.extend(parse_8k(text, &primary_symbol, &full_url));
        }
        f if f.starts_with("S-1") || f.starts_with("424B") || f == "EFFECT" => {
            // These are offering-related filings
            let event = CatalystEvent {
                id: Uuid::new_v4(),
                symbol: primary_symbol.clone(),
                category: CatalystCategory::Offering,
                headline: format!("{} filed {} - {}", primary_symbol, form_type, entity_name),
                source: CatalystSource::SecEdgar,
                confidence: 0.8,
                raw_url: Some(full_url.clone()),
                timestamp: OffsetDateTime::now_utc(),
            };
            events.push(event);
        }
        _ => {
            // Generic filing - check content for keywords
            if let Some(event) = detect_from_content(text, &primary_symbol, &full_url) {
                events.push(event);
            }
        }
    }

    Ok(events)
}

fn parse_8k(text: &str, symbol: &str, url: &str) -> Vec<CatalystEvent> {
    let mut events = Vec::new();

    // Detect 8-K items
    let items: Vec<String> = ITEM_RE
        .find_iter(text)
        .map(|m| m.as_str().to_string())
        .collect();

    // Check for specific content patterns
    if OFFERING_RE.is_match(text) {
        let category = if text.contains("at-the-market") || text.contains("ATM") {
            CatalystCategory::AtmAgreement
        } else {
            CatalystCategory::Offering
        };
        events.push(CatalystEvent {
            id: Uuid::new_v4(),
            symbol: symbol.to_string(),
            category,
            headline: format!("{} 8-K: Offering/dilution detected", symbol),
            source: CatalystSource::SecEdgar,
            confidence: 0.85,
            raw_url: Some(url.to_string()),
            timestamp: OffsetDateTime::now_utc(),
        });
    }

    if REVERSE_SPLIT_RE.is_match(text) {
        events.push(CatalystEvent {
            id: Uuid::new_v4(),
            symbol: symbol.to_string(),
            category: CatalystCategory::ReverseSplit,
            headline: format!("{} 8-K: Reverse stock split", symbol),
            source: CatalystSource::SecEdgar,
            confidence: 0.9,
            raw_url: Some(url.to_string()),
            timestamp: OffsetDateTime::now_utc(),
        });
    }

    if MERGER_RE.is_match(text) {
        events.push(CatalystEvent {
            id: Uuid::new_v4(),
            symbol: symbol.to_string(),
            category: CatalystCategory::MergerAcquisition,
            headline: format!("{} 8-K: Merger/acquisition activity", symbol),
            source: CatalystSource::SecEdgar,
            confidence: 0.85,
            raw_url: Some(url.to_string()),
            timestamp: OffsetDateTime::now_utc(),
        });
    }

    if MATERIAL_AGREEMENT_RE.is_match(text) && !OFFERING_RE.is_match(text) && !MERGER_RE.is_match(text) {
        events.push(CatalystEvent {
            id: Uuid::new_v4(),
            symbol: symbol.to_string(),
            category: CatalystCategory::MaterialAgreement,
            headline: format!("{} 8-K: Material agreement entered", symbol),
            source: CatalystSource::SecEdgar,
            confidence: 0.75,
            raw_url: Some(url.to_string()),
            timestamp: OffsetDateTime::now_utc(),
        });
    }

    if EARNINGS_RE.is_match(text) && items.iter().any(|i| i.contains("2.02")) {
        events.push(CatalystEvent {
            id: Uuid::new_v4(),
            symbol: symbol.to_string(),
            category: CatalystCategory::EarningsBeat, // default to beat; can't tell from filing alone
            headline: format!("{} 8-K: Results of operations (Item 2.02)", symbol),
            source: CatalystSource::SecEdgar,
            confidence: 0.6,
            raw_url: Some(url.to_string()),
            timestamp: OffsetDateTime::now_utc(),
        });
    }

    // If no specific content detected but we have items, create a generic event
    if events.is_empty() && !items.is_empty() {
        let items_str = items.join(", ");
        events.push(CatalystEvent {
            id: Uuid::new_v4(),
            symbol: symbol.to_string(),
            category: CatalystCategory::Unknown,
            headline: format!("{} filed 8-K: {}", symbol, items_str),
            source: CatalystSource::SecEdgar,
            confidence: 0.5,
            raw_url: Some(url.to_string()),
            timestamp: OffsetDateTime::now_utc(),
        });
    }

    events
}

fn detect_from_content(text: &str, symbol: &str, url: &str) -> Option<CatalystEvent> {
    if OFFERING_RE.is_match(text) {
        return Some(CatalystEvent {
            id: Uuid::new_v4(),
            symbol: symbol.to_string(),
            category: CatalystCategory::Offering,
            headline: format!("{}: Offering language detected in filing", symbol),
            source: CatalystSource::SecEdgar,
            confidence: 0.7,
            raw_url: Some(url.to_string()),
            timestamp: OffsetDateTime::now_utc(),
        });
    }
    if MERGER_RE.is_match(text) {
        return Some(CatalystEvent {
            id: Uuid::new_v4(),
            symbol: symbol.to_string(),
            category: CatalystCategory::MergerAcquisition,
            headline: format!("{}: M&A language detected in filing", symbol),
            source: CatalystSource::SecEdgar,
            confidence: 0.7,
            raw_url: Some(url.to_string()),
            timestamp: OffsetDateTime::now_utc(),
        });
    }
    None
}
