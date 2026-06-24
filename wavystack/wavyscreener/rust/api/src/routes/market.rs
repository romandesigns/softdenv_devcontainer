use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};

use crate::AppState;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/quote/{symbol}", get(get_quote))
        .route("/bars", get(get_bars))
}

#[derive(Debug, Serialize)]
pub struct QuoteResponse {
    pub symbol: String,
    pub price: Option<f64>,
    pub change_pct: Option<f64>,
    pub volume: Option<u64>,
    pub relative_volume: Option<f64>,
    pub vwap: Option<f64>,
    pub catalyst_headline: Option<String>,
}

async fn get_quote(
    State(state): State<Arc<AppState>>,
    Path(symbol): Path<String>,
) -> impl IntoResponse {
    let mut conn = match state.redis.get_multiplexed_async_connection().await {
        Ok(c) => c,
        Err(_) => {
            return Json(QuoteResponse {
                symbol,
                price: None,
                change_pct: None,
                volume: None,
                relative_volume: None,
                vwap: None,
                catalyst_headline: None,
            });
        }
    };

    let key = format!("ticker:{}:snapshot", symbol.to_uppercase());
    let snapshot: HashMap<String, String> = conn.hgetall(&key).await.unwrap_or_default();

    Json(QuoteResponse {
        symbol: symbol.to_uppercase(),
        price: snapshot.get("price").and_then(|v| v.parse().ok()),
        change_pct: snapshot.get("change_pct").and_then(|v| v.parse().ok()),
        volume: snapshot.get("volume").and_then(|v| v.parse().ok()),
        relative_volume: snapshot.get("relative_volume").and_then(|v| v.parse().ok()),
        vwap: snapshot.get("vwap").and_then(|v| v.parse().ok()),
        catalyst_headline: snapshot.get("catalyst_headline").cloned().filter(|s| !s.is_empty()),
    })
}

#[derive(Debug, Deserialize)]
pub struct BarsQuery {
    pub symbol: String,
    #[serde(default = "default_timeframe")]
    pub timeframe: String,
    #[serde(default = "default_bar_limit")]
    pub limit: usize,
}

fn default_timeframe() -> String {
    "1m".to_string()
}

fn default_bar_limit() -> usize {
    100
}

#[derive(Debug, Serialize)]
pub struct BarData {
    pub time: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: u64,
}

async fn get_bars(
    State(state): State<Arc<AppState>>,
    Query(query): Query<BarsQuery>,
) -> impl IntoResponse {
    let symbol = query.symbol.to_uppercase();

    let mut conn = match state.redis.get_multiplexed_async_connection().await {
        Ok(c) => c,
        Err(_) => return Json(vec![]),
    };

    let snapshot: HashMap<String, String> = conn
        .hgetall(format!("ticker:{}:snapshot", symbol))
        .await
        .unwrap_or_default();

    let base_price: f64 = snapshot
        .get("price")
        .and_then(|v| v.parse().ok())
        .unwrap_or(100.0);

    let change_pct: f64 = snapshot
        .get("change_pct")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.0);

    let bars = generate_synthetic_bars(base_price, change_pct, query.limit);
    Json(bars)
}

fn generate_synthetic_bars(current_price: f64, total_change_pct: f64, count: usize) -> Vec<BarData> {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let start_price = current_price / (1.0 + total_change_pct / 100.0);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;

    let mut bars = Vec::with_capacity(count);
    let mut price = start_price;

    for i in 0..count {
        let progress = i as f64 / count as f64;
        let target = start_price + (current_price - start_price) * progress;

        // Deterministic "random" based on index
        let mut hasher = DefaultHasher::new();
        (i as u64).hash(&mut hasher);
        let h = hasher.finish();
        let noise = ((h % 1000) as f64 / 1000.0 - 0.5) * 0.02;
        let trend = (target - price) * 0.3;

        let open = price;
        price = price * (1.0 + noise) + trend;
        let close = price;

        let high_extra = ((h >> 16) % 500) as f64 / 50000.0;
        let low_extra = ((h >> 32) % 500) as f64 / 50000.0;
        let high = open.max(close) * (1.0 + high_extra);
        let low = open.min(close) * (1.0 - low_extra);

        let vol_base = 100_000u64;
        let vol_mult = 1.0 + (progress * 2.0) + (noise.abs() * 20.0);
        let volume = (vol_base as f64 * vol_mult) as u64;

        let time = now - ((count - i) as i64 * 60);

        bars.push(BarData {
            time,
            open: (open * 100.0).round() / 100.0,
            high: (high * 100.0).round() / 100.0,
            low: (low * 100.0).round() / 100.0,
            close: (close * 100.0).round() / 100.0,
            volume,
        });
    }

    bars
}
