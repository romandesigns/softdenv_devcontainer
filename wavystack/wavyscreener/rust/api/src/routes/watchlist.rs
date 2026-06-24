use std::sync::Arc;

use axum::extract::State;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;

use crate::AppState;

pub fn router() -> Router<Arc<AppState>> {
    Router::new().route("/", get(get_watchlists))
}

#[derive(Debug, Serialize)]
pub struct WatchlistResponse {
    pub watchlists: Vec<serde_json::Value>,
}

async fn get_watchlists(State(_state): State<Arc<AppState>>) -> impl IntoResponse {
    // Phase 3: query PostgreSQL watchlists table
    Json(WatchlistResponse {
        watchlists: vec![],
    })
}
