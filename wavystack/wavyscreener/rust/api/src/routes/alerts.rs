use std::collections::HashMap;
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
        .route("/", get(get_alerts))
        .route("/ws", get(alerts_ws_handler))
}

#[derive(Debug, Deserialize)]
pub struct AlertQuery {
    #[serde(default = "default_limit")]
    pub limit: usize,
}

fn default_limit() -> usize {
    50
}

async fn get_alerts(
    State(state): State<Arc<AppState>>,
    Query(query): Query<AlertQuery>,
) -> impl IntoResponse {
    let mut conn = match state.redis.get_multiplexed_async_connection().await {
        Ok(c) => c,
        Err(_) => return Json(serde_json::json!({"alerts": []})),
    };

    let results: Vec<HashMap<String, String>> = conn
        .xrevrange_count("alerts:stream", "+", "-", query.limit)
        .await
        .unwrap_or_default();

    let alerts: Vec<serde_json::Value> = results
        .iter()
        .filter_map(|entry| {
            entry.get("data").and_then(|d| serde_json::from_str(d).ok())
        })
        .collect();

    Json(serde_json::json!({"alerts": alerts}))
}

async fn alerts_ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_alerts_ws(socket, state))
}

async fn handle_alerts_ws(socket: WebSocket, state: Arc<AppState>) {
    let (mut sender, mut receiver) = socket.split();

    let redis = state.redis.clone();
    let send_task = tokio::spawn(async move {
        let mut conn = match redis.get_multiplexed_async_connection().await {
            Ok(c) => c,
            Err(e) => {
                tracing::error!(error = %e, "alerts ws redis connection failed");
                return;
            }
        };

        let mut last_id = "$".to_string();

        loop {
            let results: redis::RedisResult<Vec<redis::streams::StreamReadReply>> = redis::cmd("XREAD")
                .arg("COUNT").arg(10)
                .arg("BLOCK").arg(2000)
                .arg("STREAMS").arg("alerts:stream").arg(&last_id)
                .query_async(&mut conn)
                .await;

            match results {
                Ok(replies) => {
                    for reply in &replies {
                        for key in &reply.keys {
                            for entry in &key.ids {
                                last_id = entry.id.clone();
                                if let Some(data) = entry.map.get("data") {
                                    if let redis::Value::BulkString(bytes) = data {
                                        let text = String::from_utf8_lossy(bytes);
                                        if sender.send(Message::Text(text.to_string().into())).await.is_err() {
                                            return;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                Err(_) => {
                    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                }
            }
        }
    });

    while let Some(Ok(_)) = receiver.next().await {}
    send_task.abort();
}
