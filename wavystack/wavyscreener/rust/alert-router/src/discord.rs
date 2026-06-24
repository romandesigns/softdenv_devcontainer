use anyhow::Result;
use wavyscreener_common::models::ScoredAlert;

pub async fn send_alert(
    client: &reqwest::Client,
    webhook_url: &str,
    alert: &ScoredAlert,
) -> Result<()> {
    let color = match alert.alert_type {
        wavyscreener_common::models::AlertType::HighQualityCatalyst => 0x00FF00, // green
        wavyscreener_common::models::AlertType::Ignition => 0xFFA500,            // orange
        wavyscreener_common::models::AlertType::PreMomentumWatch => 0x0099FF,    // blue
        wavyscreener_common::models::AlertType::RiskWarning => 0xFF0000,         // red
    };

    let catalyst_value = alert
        .catalyst_headline
        .clone()
        .unwrap_or_else(|| "No catalyst identified".to_string());

    let risk_value = if alert.risk_flags.is_empty() {
        "None".to_string()
    } else {
        alert.risk_flags.join(", ")
    };

    let payload = serde_json::json!({
        "embeds": [{
            "title": format!("${} | Score: {:.0}", alert.symbol, alert.score),
            "description": format!("{:?}", alert.alert_type),
            "color": color,
            "fields": [
                {
                    "name": "Price",
                    "value": format!("${:.2}", alert.price),
                    "inline": true
                },
                {
                    "name": "Move",
                    "value": format!("{:+.1}%", alert.move_pct),
                    "inline": true
                },
                {
                    "name": "Rel. Volume",
                    "value": format!("{:.1}x", alert.relative_volume),
                    "inline": true
                },
                {
                    "name": "Catalyst",
                    "value": catalyst_value,
                    "inline": false
                },
                {
                    "name": "Risk Flags",
                    "value": risk_value,
                    "inline": false
                }
            ],
            "timestamp": alert.timestamp.format(&time::format_description::well_known::Rfc3339).unwrap_or_default()
        }]
    });

    let resp = client.post(webhook_url).json(&payload).send().await?;

    if !resp.status().is_success() {
        let body = resp.text().await.unwrap_or_default();
        anyhow::bail!("discord webhook error: {}", body);
    }

    tracing::debug!(symbol = %alert.symbol, "sent discord alert");
    Ok(())
}
