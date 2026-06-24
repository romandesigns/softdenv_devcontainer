use uuid::Uuid;
use time::OffsetDateTime;
use wavyscreener_common::models::{AlertType, ScoreComponents, ScoredAlert};

use crate::{catalyst_score, momentum_score, risk_score, SymbolState};

/// Computes the composite score for a symbol and returns a ScoredAlert if score >= 60.
pub fn compute_score(state: &SymbolState) -> Option<ScoredAlert> {
    // Need at least a momentum signal to score
    let signal = state.latest_signal.as_ref()?;

    let catalyst = state.latest_catalyst.as_ref();

    // Catalyst scores
    let news_strength = catalyst
        .map(|c| catalyst_score::news_strength_score(c))
        .unwrap_or(0.0);

    let freshness = catalyst
        .map(|c| catalyst_score::freshness_score(c))
        .unwrap_or(0.0);

    // Momentum scores
    let relative_volume = momentum_score::relative_volume_score(signal);
    let price_momentum = momentum_score::price_momentum_score(signal);

    // Risk scores
    let dilution_risk = risk_score::dilution_risk(catalyst);
    let spread_risk = risk_score::spread_risk(Some(signal));
    let halt_risk = risk_score::halt_risk(Some(signal));
    let no_news_penalty = risk_score::no_news_penalty(Some(signal), catalyst);

    let mut risk_flags = Vec::new();
    if dilution_risk > 0.0 {
        risk_flags.push("dilution_risk".to_string());
    }
    if halt_risk > 0.0 {
        risk_flags.push("halted".to_string());
    }
    if no_news_penalty > 0.0 {
        risk_flags.push("no_catalyst".to_string());
    }

    let components = ScoreComponents {
        news_strength,
        freshness,
        relative_volume,
        price_momentum,
        float_score: 0.0,    // TODO: integrate float data
        liquidity: 0.0,      // TODO: integrate liquidity data
        daily_chart: 0.0,    // TODO: integrate chart pattern data
        dilution_risk,
        spread_risk,
        halt_risk,
        no_news_penalty,
    };

    let total = components.total();

    if total < 60.0 {
        return None;
    }

    let alert_type = if total >= 80.0 {
        AlertType::HighQualityCatalyst
    } else {
        AlertType::Ignition
    };

    Some(ScoredAlert {
        id: Uuid::new_v4(),
        symbol: signal.symbol.clone(),
        score: total,
        catalyst_category: catalyst.map(|c| c.category),
        catalyst_headline: catalyst.map(|c| c.headline.clone()),
        price: signal.price,
        move_pct: signal.change_pct as f32,
        relative_volume: signal.relative_volume as f32,
        float_shares: None,
        risk_flags,
        alert_type,
        timestamp: OffsetDateTime::now_utc(),
    })
}
