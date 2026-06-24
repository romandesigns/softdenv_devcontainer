use anyhow::Result;
use wavyscreener_common::models::ScoredAlert;

pub async fn send_alert(
    client: &reqwest::Client,
    bot_token: &str,
    chat_id: &str,
    alert: &ScoredAlert,
) -> Result<()> {
    let url = format!(
        "https://api.telegram.org/bot{}/sendMessage",
        bot_token
    );

    let emoji = match alert.alert_type {
        wavyscreener_common::models::AlertType::HighQualityCatalyst => "\u{1f525}",
        wavyscreener_common::models::AlertType::Ignition => "\u{26a1}",
        wavyscreener_common::models::AlertType::PreMomentumWatch => "\u{1f440}",
        wavyscreener_common::models::AlertType::RiskWarning => "\u{26a0}",
    };

    let catalyst_line = match &alert.catalyst_headline {
        Some(h) => format!("<b>Catalyst:</b> {}", h),
        None => "No catalyst identified".to_string(),
    };

    let risk_line = if alert.risk_flags.is_empty() {
        String::new()
    } else {
        format!("\n<b>Risks:</b> {}", alert.risk_flags.join(", "))
    };

    let text = format!(
        "{emoji} <b>${symbol}</b> | Score: {score:.0} | {alert_type:?}\n\
         Price: ${price:.2} | Move: {move_pct:+.1}%\n\
         RelVol: {rvol:.1}x\n\
         {catalyst}{risk}",
        emoji = emoji,
        symbol = alert.symbol,
        score = alert.score,
        alert_type = alert.alert_type,
        price = alert.price,
        move_pct = alert.move_pct,
        rvol = alert.relative_volume,
        catalyst = catalyst_line,
        risk = risk_line,
    );

    let params = serde_json::json!({
        "chat_id": chat_id,
        "text": text,
        "parse_mode": "HTML",
        "disable_web_page_preview": true,
    });

    let resp = client.post(&url).json(&params).send().await?;

    if !resp.status().is_success() {
        let body = resp.text().await.unwrap_or_default();
        anyhow::bail!("telegram API error: {}", body);
    }

    tracing::debug!(symbol = %alert.symbol, "sent telegram alert");
    Ok(())
}
