use wavyscreener_common::models::{CatalystCategory, CatalystEvent, MomentumSignal};

/// Scores dilution risk (0-15).
/// If a recent offering/ATM catalyst is detected, apply penalty.
pub fn dilution_risk(catalyst: Option<&CatalystEvent>) -> f32 {
    match catalyst {
        Some(event) => match event.category {
            CatalystCategory::Offering => 12.0,
            CatalystCategory::AtmAgreement => 15.0,
            CatalystCategory::ReverseSplit => 10.0,
            CatalystCategory::DelistingNotice => 10.0,
            CatalystCategory::Bankruptcy => 15.0,
            _ => 0.0,
        },
        None => 0.0,
    }
}

/// Scores spread risk (0-5).
/// Currently a placeholder since we don't have live spread data in the signal.
pub fn spread_risk(_signal: Option<&MomentumSignal>) -> f32 {
    // Would use bid/ask spread from quote data; for now return 0
    0.0
}

/// Scores halt risk (0-5).
/// If the ticker is halted, apply penalty.
pub fn halt_risk(signal: Option<&MomentumSignal>) -> f32 {
    match signal {
        Some(s) if s.is_halted => 5.0,
        _ => 0.0,
    }
}

/// Penalty for high volume with no catalyst explanation (0-10).
pub fn no_news_penalty(signal: Option<&MomentumSignal>, catalyst: Option<&CatalystEvent>) -> f32 {
    match (signal, catalyst) {
        (Some(s), None) if s.relative_volume > 5.0 => 10.0,
        (Some(s), None) if s.relative_volume > 2.0 => 5.0,
        _ => 0.0,
    }
}
