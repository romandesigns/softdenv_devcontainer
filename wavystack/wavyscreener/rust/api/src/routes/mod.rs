pub mod screener;
pub mod alerts;
pub mod watchlist;
pub mod market;

use std::sync::Arc;
use axum::Router;
use crate::AppState;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .nest("/screener", screener::router())
        .nest("/alerts", alerts::router())
        .nest("/watchlist", watchlist::router())
        .nest("/market", market::router())
}
