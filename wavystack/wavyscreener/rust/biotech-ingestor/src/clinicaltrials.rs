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
struct CtResponse {
    #[serde(default)]
    studies: Vec<CtStudy>,
}

#[derive(Debug, Deserialize)]
struct CtStudy {
    #[serde(rename = "protocolSection")]
    protocol_section: Option<CtProtocolSection>,
}

#[derive(Debug, Deserialize)]
struct CtProtocolSection {
    #[serde(rename = "identificationModule")]
    identification_module: Option<CtIdentification>,
    #[serde(rename = "statusModule")]
    status_module: Option<CtStatus>,
    #[serde(rename = "sponsorCollaboratorsModule")]
    sponsor_module: Option<CtSponsorModule>,
    #[serde(rename = "conditionsModule")]
    conditions_module: Option<CtConditionsModule>,
    #[serde(rename = "designModule")]
    design_module: Option<CtDesignModule>,
    #[serde(rename = "armsInterventionsModule")]
    arms_module: Option<CtArmsModule>,
}

#[derive(Debug, Deserialize)]
struct CtIdentification {
    #[serde(rename = "nctId")]
    nct_id: Option<String>,
    #[serde(rename = "briefTitle")]
    brief_title: Option<String>,
    #[serde(rename = "officialTitle")]
    official_title: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CtStatus {
    #[serde(rename = "overallStatus")]
    overall_status: Option<String>,
    #[serde(rename = "lastKnownStatus")]
    last_known_status: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CtSponsorModule {
    #[serde(rename = "leadSponsor")]
    lead_sponsor: Option<CtSponsor>,
}

#[derive(Debug, Deserialize)]
struct CtSponsor {
    name: Option<String>,
    class: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CtConditionsModule {
    #[serde(default)]
    conditions: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct CtDesignModule {
    phases: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct CtArmsModule {
    #[serde(default)]
    interventions: Vec<CtIntervention>,
}

#[derive(Debug, Deserialize)]
struct CtIntervention {
    name: Option<String>,
    #[serde(rename = "type")]
    intervention_type: Option<String>,
}

/// Known biotech company name -> ticker mappings (subset for matching)
fn sponsor_to_ticker(sponsor: &str) -> Option<String> {
    let s = sponsor.to_uppercase();
    // Common major pharma/biotech companies
    let mappings: &[(&str, &str)] = &[
        ("PFIZER", "PFE"),
        ("MODERNA", "MRNA"),
        ("JOHNSON & JOHNSON", "JNJ"),
        ("JANSSEN", "JNJ"),
        ("MERCK", "MRK"),
        ("ELI LILLY", "LLY"),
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
        ("SANOFI", "SNY"),
        ("NOVO NORDISK", "NVO"),
        ("TAKEDA", "TAK"),
        ("BAYER", "BAYRY"),
        ("GSK", "GSK"),
        ("GLAXOSMITHKLINE", "GSK"),
    ];

    for (name, ticker) in mappings {
        if s.contains(name) {
            return Some(ticker.to_string());
        }
    }
    None
}

pub async fn poll_clinical_trials(producer: &FutureProducer) -> Result<()> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()?;

    let mut seen_ids: HashSet<String> = HashSet::new();

    tracing::info!("starting ClinicalTrials.gov poller");

    loop {
        let url = "https://clinicaltrials.gov/api/v2/studies?filter.overallStatus=COMPLETED&sort=LastUpdatePostDate:desc&pageSize=20";

        match fetch_studies(&client, url).await {
            Ok(response) => {
                let mut published = 0u32;
                for study in response.studies {
                    let proto = match &study.protocol_section {
                        Some(p) => p,
                        None => continue,
                    };

                    let ident = match &proto.identification_module {
                        Some(i) => i,
                        None => continue,
                    };

                    let nct_id = ident.nct_id.clone().unwrap_or_default();
                    if nct_id.is_empty() || seen_ids.contains(&nct_id) {
                        continue;
                    }
                    seen_ids.insert(nct_id.clone());

                    let title = ident
                        .brief_title
                        .clone()
                        .or_else(|| ident.official_title.clone())
                        .unwrap_or_default();

                    let sponsor_name = proto
                        .sponsor_module
                        .as_ref()
                        .and_then(|s| s.lead_sponsor.as_ref())
                        .and_then(|s| s.name.clone())
                        .unwrap_or_default();

                    let ticker = match sponsor_to_ticker(&sponsor_name) {
                        Some(t) => t,
                        None => continue, // Skip studies we can't match to a ticker
                    };

                    let phase = proto
                        .design_module
                        .as_ref()
                        .and_then(|d| d.phases.as_ref())
                        .map(|p| p.join(", "))
                        .unwrap_or_default();

                    let conditions = proto
                        .conditions_module
                        .as_ref()
                        .map(|c| c.conditions.join(", "))
                        .unwrap_or_default();

                    let interventions: Vec<String> = proto
                        .arms_module
                        .as_ref()
                        .map(|a| {
                            a.interventions
                                .iter()
                                .filter_map(|i| i.name.clone())
                                .collect()
                        })
                        .unwrap_or_default();

                    let headline = format!(
                        "Clinical trial completed: {} | {} | Phase: {} | Conditions: {}",
                        title,
                        sponsor_name,
                        if phase.is_empty() { "N/A" } else { &phase },
                        if conditions.is_empty() {
                            "N/A"
                        } else {
                            &conditions
                        }
                    );

                    let event = CatalystEvent {
                        id: Uuid::new_v4(),
                        symbol: ticker.clone(),
                        category: CatalystCategory::ClinicalTrial,
                        headline,
                        source: CatalystSource::ClinicalTrials,
                        confidence: 0.75,
                        raw_url: Some(format!(
                            "https://clinicaltrials.gov/study/{}",
                            nct_id
                        )),
                        timestamp: OffsetDateTime::now_utc(),
                    };

                    if let Err(e) = producer::publish_biotech_event(
                        producer,
                        &event,
                        wavyscreener_common::kafka::topics::RAW_BIOTECH_TRIALS,
                    )
                    .await
                    {
                        tracing::error!(error = %e, "failed to publish clinical trial event");
                    } else {
                        published += 1;
                    }

                    let _ = &interventions; // used for headline context above
                }
                if published > 0 {
                    tracing::info!(count = published, "published clinical trial events");
                }
            }
            Err(e) => {
                tracing::error!(error = %e, "failed to fetch clinical trials");
            }
        }

        // Trim seen set
        if seen_ids.len() > 5_000 {
            seen_ids.clear();
        }

        tokio::time::sleep(Duration::from_secs(300)).await; // 5 minutes
    }
}

async fn fetch_studies(client: &reqwest::Client, url: &str) -> Result<CtResponse> {
    let resp = client.get(url).send().await?;
    if !resp.status().is_success() {
        anyhow::bail!("ClinicalTrials.gov returned status {}", resp.status());
    }
    let data: CtResponse = resp.json().await?;
    Ok(data)
}
