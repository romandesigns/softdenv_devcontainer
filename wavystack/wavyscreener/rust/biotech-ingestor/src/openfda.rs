use anyhow::Result;
use rdkafka::producer::FutureProducer;
use serde::Deserialize;
use std::collections::HashSet;
use std::time::Duration;
use time::OffsetDateTime;
use uuid::Uuid;
use wavyscreener_common::models::{CatalystCategory, CatalystEvent, CatalystSource};

use crate::producer;

#[derive(Debug, Deserialize)]
struct FdaResponse {
    #[serde(default)]
    results: Vec<FdaDrugResult>,
}

#[derive(Debug, Deserialize)]
struct FdaDrugResult {
    #[serde(default)]
    sponsor_name: Option<String>,
    #[serde(default)]
    products: Vec<FdaProduct>,
    #[serde(default)]
    submissions: Vec<FdaSubmission>,
    #[serde(default)]
    application_number: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FdaProduct {
    #[serde(default)]
    brand_name: Option<String>,
    #[serde(default)]
    active_ingredients: Vec<FdaIngredient>,
}

#[derive(Debug, Deserialize)]
struct FdaIngredient {
    #[serde(default)]
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FdaSubmission {
    #[serde(default)]
    submission_type: Option<String>,
    #[serde(default)]
    submission_status: Option<String>,
    #[serde(default)]
    submission_status_date: Option<String>,
}

/// Known pharma company -> ticker mappings
fn sponsor_to_ticker(sponsor: &str) -> Option<String> {
    let s = sponsor.to_uppercase();
    let mappings: &[(&str, &str)] = &[
        ("PFIZER", "PFE"),
        ("MODERNA", "MRNA"),
        ("JOHNSON", "JNJ"),
        ("JANSSEN", "JNJ"),
        ("MERCK", "MRK"),
        ("ELI LILLY", "LLY"),
        ("LILLY", "LLY"),
        ("ABBVIE", "ABBV"),
        ("AMGEN", "AMGN"),
        ("GILEAD", "GILD"),
        ("REGENERON", "REGN"),
        ("BIOGEN", "BIIB"),
        ("VERTEX", "VRTX"),
        ("BRISTOL-MYERS", "BMY"),
        ("BRISTOL MYERS", "BMY"),
        ("ASTRAZENECA", "AZN"),
        ("NOVARTIS", "NVS"),
        ("ROCHE", "RHHBY"),
        ("GENENTECH", "RHHBY"),
        ("SANOFI", "SNY"),
        ("NOVO NORDISK", "NVO"),
        ("TAKEDA", "TAK"),
        ("BAYER", "BAYRY"),
        ("GSK", "GSK"),
        ("GLAXOSMITHKLINE", "GSK"),
        ("TEVA", "TEVA"),
        ("MYLAN", "VTRS"),
        ("VIATRIS", "VTRS"),
        ("JAZZ", "JAZZ"),
        ("ALEXION", "AZN"),
        ("INCYTE", "INCY"),
        ("SEAGEN", "PFE"),
        ("ALNYLAM", "ALNY"),
        ("BIOMARIN", "BMRN"),
        ("BLUEBIRD", "BLUE"),
        ("IONIS", "IONS"),
        ("NEUROCRINE", "NBIX"),
        ("SAREPTA", "SRPT"),
        ("ULTRAGENYX", "RARE"),
    ];

    for (name, ticker) in mappings {
        if s.contains(name) {
            return Some(ticker.to_string());
        }
    }
    None
}

pub async fn poll_openfda_approvals(producer: &FutureProducer) -> Result<()> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()?;

    let mut seen_apps: HashSet<String> = HashSet::new();

    tracing::info!("starting openFDA drug approvals poller");

    loop {
        let now = OffsetDateTime::now_utc();
        let yesterday = now - time::Duration::days(1);
        let today_str = format!(
            "{}{:02}{:02}",
            now.date().year(),
            now.date().month() as u8,
            now.date().day()
        );
        let yesterday_str = format!(
            "{}{:02}{:02}",
            yesterday.date().year(),
            yesterday.date().month() as u8,
            yesterday.date().day()
        );

        let url = format!(
            "https://api.fda.gov/drug/drugsfda.json?search=submissions.submission_status_date:[{}+TO+{}]&limit=20",
            yesterday_str, today_str
        );

        match fetch_fda_data(&client, &url).await {
            Ok(response) => {
                let mut published = 0u32;
                for result in response.results {
                    let app_num = result.application_number.clone().unwrap_or_default();
                    if app_num.is_empty() || seen_apps.contains(&app_num) {
                        continue;
                    }
                    seen_apps.insert(app_num.clone());

                    let sponsor = result.sponsor_name.clone().unwrap_or_default();
                    let ticker = match sponsor_to_ticker(&sponsor) {
                        Some(t) => t,
                        None => continue,
                    };

                    let drug_name = result
                        .products
                        .first()
                        .and_then(|p| p.brand_name.clone())
                        .unwrap_or_else(|| "Unknown drug".to_string());

                    let approval_type = result
                        .submissions
                        .last()
                        .and_then(|s| s.submission_type.clone())
                        .unwrap_or_default();

                    let headline = format!(
                        "FDA drug approval: {} ({}) by {} | Type: {}",
                        drug_name, app_num, sponsor, approval_type
                    );

                    let event = CatalystEvent {
                        id: Uuid::new_v4(),
                        symbol: ticker.clone(),
                        category: CatalystCategory::FdaApproval,
                        headline,
                        source: CatalystSource::OpenFda,
                        confidence: 0.9,
                        raw_url: Some(format!(
                            "https://api.fda.gov/drug/drugsfda.json?search=application_number:\"{}\"",
                            app_num
                        )),
                        timestamp: OffsetDateTime::now_utc(),
                    };

                    if let Err(e) = producer::publish_biotech_event(
                        producer,
                        &event,
                        wavyscreener_common::kafka::topics::RAW_BIOTECH_FDA,
                    )
                    .await
                    {
                        tracing::error!(error = %e, "failed to publish FDA approval event");
                    } else {
                        published += 1;
                    }
                }
                if published > 0 {
                    tracing::info!(count = published, "published FDA approval events");
                }
            }
            Err(e) => {
                tracing::error!(error = %e, "failed to fetch openFDA data");
            }
        }

        // Trim seen set
        if seen_apps.len() > 5_000 {
            seen_apps.clear();
        }

        tokio::time::sleep(Duration::from_secs(300)).await; // 5 minutes
    }
}

async fn fetch_fda_data(client: &reqwest::Client, url: &str) -> Result<FdaResponse> {
    let resp = client.get(url).send().await?;
    if !resp.status().is_success() {
        anyhow::bail!("openFDA returned status {}", resp.status());
    }
    let data: FdaResponse = resp.json().await?;
    Ok(data)
}
