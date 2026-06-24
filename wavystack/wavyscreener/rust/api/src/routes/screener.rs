use std::sync::Arc;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use futures_util::{SinkExt, StreamExt};
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};

use crate::AppState;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/rankings", get(get_rankings))
        .route("/ws", get(ws_handler))
}

#[derive(Debug, Deserialize)]
pub struct RankingQuery {
    #[serde(default = "default_rank_key")]
    pub rank: String,
    #[serde(default = "default_limit")]
    pub limit: isize,
}

fn default_rank_key() -> String {
    "rank:catalyst_quality".to_string()
}

fn default_limit() -> isize {
    50
}

#[derive(Debug, Serialize)]
pub struct RankingEntry {
    pub symbol: String,
    pub score: f64,
    pub price: Option<f64>,
    pub change_pct: Option<f64>,
    pub volume: Option<u64>,
    pub relative_volume: Option<f64>,
    pub vwap: Option<f64>,
    pub catalyst_headline: Option<String>,
}

async fn get_rankings(
    State(state): State<Arc<AppState>>,
    Query(query): Query<RankingQuery>,
) -> impl IntoResponse {
    let mut conn = match state.redis.get_multiplexed_async_connection().await {
        Ok(c) => c,
        Err(e) => {
            tracing::error!(error = %e, "redis connection failed");
            return Json(Vec::<RankingEntry>::new());
        }
    };

    let results: Vec<(String, f64)> = conn
        .zrevrange_withscores(&query.rank, 0, query.limit - 1)
        .await
        .unwrap_or_default();

    let mut entries = Vec::with_capacity(results.len());

    for (symbol, score) in results {
        let snapshot_key = wavyscreener_common::redis::keys::ticker_snapshot(&symbol);
        let snapshot: HashMap<String, String> = conn
            .hgetall(&snapshot_key)
            .await
            .unwrap_or_default();

        entries.push(RankingEntry {
            symbol,
            score,
            price: snapshot.get("price").and_then(|v| v.parse().ok()),
            change_pct: snapshot.get("change_pct").and_then(|v| v.parse().ok()),
            volume: snapshot.get("volume").and_then(|v| v.parse().ok()),
            relative_volume: snapshot.get("relative_volume").and_then(|v| v.parse().ok()),
            vwap: snapshot.get("vwap").and_then(|v| v.parse().ok()),
            catalyst_headline: snapshot.get("catalyst_headline").cloned(),
        });
    }

    Json(entries)
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ws(socket, state))
}

async fn handle_ws(socket: WebSocket, state: Arc<AppState>) {
    let (mut sender, mut receiver) = socket.split();

    let redis = state.redis.clone();
    let send_task = tokio::spawn(async move {
        let mut conn = match redis.get_multiplexed_async_connection().await {
            Ok(c) => c,
            Err(e) => {
                tracing::error!(error = %e, "ws redis connection failed");
                return;
            }
        };

        loop {
            let results: Vec<(String, f64)> = conn
                .zrevrange_withscores(
                    wavyscreener_common::redis::keys::RANK_VOLUME_ACCELERATION,
                    0,
                    49,
                )
                .await
                .unwrap_or_default();

            let mut entries = Vec::new();
            for (symbol, score) in &results {
                let snapshot_key = wavyscreener_common::redis::keys::ticker_snapshot(symbol);
                let snapshot: HashMap<String, String> =
                    conn.hgetall(&snapshot_key).await.unwrap_or_default();

                entries.push(RankingEntry {
                    symbol: symbol.clone(),
                    score: *score,
                    price: snapshot.get("price").and_then(|v| v.parse().ok()),
                    change_pct: snapshot.get("change_pct").and_then(|v| v.parse().ok()),
                    volume: snapshot.get("volume").and_then(|v| v.parse().ok()),
                    relative_volume: snapshot.get("relative_volume").and_then(|v| v.parse().ok()),
                    vwap: snapshot.get("vwap").and_then(|v| v.parse().ok()),
                    catalyst_headline: snapshot.get("catalyst_headline").cloned(),
                });
            }

            let json = serde_json::to_string(&entries).unwrap_or_default();
            if sender.send(Message::Text(json.into())).await.is_err() {
                break;
            }

            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        }
    });

    // Keep reading client messages to detect disconnect
    while let Some(Ok(_)) = receiver.next().await {}
    send_task.abort();
}

use std::collections::HashMap;
