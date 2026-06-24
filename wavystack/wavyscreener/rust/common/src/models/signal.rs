use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use super::CatalystCategory;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MomentumSignal {
    pub symbol: String,
    pub price: f64,
    pub change_pct: f64,
    pub volume: u64,
    pub relative_volume: f64,
    pub vwap: f64,
    pub gap_pct: Option<f64>,
    pub premarket_high: Option<f64>,
    pub is_halted: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub timestamp: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoredAlert {
    pub id: uuid::Uuid,
    pub symbol: String,
    pub score: f32,
    pub catalyst_category: Option<CatalystCategory>,
    pub catalyst_headline: Option<String>,
    pub price: f64,
    pub move_pct: f32,
    pub relative_volume: f32,
    pub float_shares: Option<f64>,
    pub risk_flags: Vec<String>,
    pub alert_type: AlertType,
    #[serde(with = "time::serde::rfc3339")]
    pub timestamp: OffsetDateTime,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AlertType {
    HighQualityCatalyst,
    Ignition,
    PreMomentumWatch,
    RiskWarning,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoreComponents {
    pub news_strength: f32,
    pub freshness: f32,
    pub relative_volume: f32,
    pub price_momentum: f32,
    pub float_score: f32,
    pub liquidity: f32,
    pub daily_chart: f32,
    pub dilution_risk: f32,
    pub spread_risk: f32,
    pub halt_risk: f32,
    pub no_news_penalty: f32,
}

impl ScoreComponents {
    pub fn total(&self) -> f32 {
        let raw = self.news_strength
            + self.freshness
            + self.relative_volume
            + self.price_momentum
            + self.float_score
            + self.liquidity
            + self.daily_chart
            - self.dilution_risk
            - self.spread_risk
            - self.halt_risk
            - self.no_news_penalty;
        raw.clamp(0.0, 100.0)
    }
}
