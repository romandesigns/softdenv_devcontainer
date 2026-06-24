use anyhow::Result;
use redis::AsyncCommands;
use wavyscreener_common::models::ScoredAlert;
use wavyscreener_common::redis::keys;

use crate::SymbolState;

pub async fn update_rankings(
    client: &redis::Client,
    symbol: &str,
    alert: &ScoredAlert,
    state: &SymbolState,
) -> Result<()> {
    let mut conn = client.get_multiplexed_async_connection().await?;

    // Update catalyst quality ranking
    let _: () = conn
        .zadd(keys::RANK_CATALYST_QUALITY, symbol, alert.score as f64)
        .await?;

    // Update premarket momentum ranking (based on move_pct)
    let _: () = conn
        .zadd(
            keys::RANK_PREMARKET_MOMENTUM,
            symbol,
            alert.move_pct as f64,
        )
        .await?;

    // Update volume acceleration ranking
    let _: () = conn
        .zadd(
            keys::RANK_VOLUME_ACCELERATION,
            symbol,
            alert.relative_volume as f64,
        )
        .await?;

    // Update ticker snapshot with catalyst info
    let snapshot_key = keys::ticker_snapshot(symbol);

    let mut fields: Vec<(String, String)> = vec![
        ("catalyst_score".to_string(), alert.score.to_string()),
        ("price".to_string(), alert.price.to_string()),
        ("move_pct".to_string(), alert.move_pct.to_string()),
        (
            "relative_volume".to_string(),
            alert.relative_volume.to_string(),
        ),
        (
            "alert_type".to_string(),
            format!("{:?}", alert.alert_type),
        ),
        (
            "updated_at".to_string(),
            alert.timestamp.to_string(),
        ),
    ];

    if let Some(ref headline) = alert.catalyst_headline {
        fields.push(("catalyst_headline".to_string(), headline.clone()));
    }

    if let Some(ref cat) = alert.catalyst_category {
        fields.push(("catalyst_category".to_string(), format!("{:?}", cat)));
    }

    if !alert.risk_flags.is_empty() {
        fields.push((
            "risk_flags".to_string(),
            alert.risk_flags.join(","),
        ));
    }

    if let Some(ref signal) = state.latest_signal {
        fields.push(("volume".to_string(), signal.volume.to_string()));
        fields.push(("vwap".to_string(), signal.vwap.to_string()));
    }

    let _: () = conn.hset_multiple(&snapshot_key, &fields).await?;
    // Expire snapshot after 1 hour
    let _: () = conn.expire(&snapshot_key, 3600).await?;

    tracing::debug!(
        symbol = %symbol,
        score = alert.score,
        "updated redis rankings"
    );

    Ok(())
}
