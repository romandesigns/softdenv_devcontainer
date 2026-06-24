use wavyscreener_common::models::MomentumSignal;

/// Scores relative volume (0-15).
/// >20x = 15, >10x = 12, >5x = 8, >2x = 4, else 0
pub fn relative_volume_score(signal: &MomentumSignal) -> f32 {
    let rv = signal.relative_volume;
    if rv > 20.0 {
        15.0
    } else if rv > 10.0 {
        12.0
    } else if rv > 5.0 {
        8.0
    } else if rv > 2.0 {
        4.0
    } else {
        0.0
    }
}

/// Scores price momentum (0-15).
/// >100% = 15, >50% = 12, >20% = 8, >10% = 5, >5% = 3, else 0
pub fn price_momentum_score(signal: &MomentumSignal) -> f32 {
    let pct = signal.change_pct.abs();
    if pct > 100.0 {
        15.0
    } else if pct > 50.0 {
        12.0
    } else if pct > 20.0 {
        8.0
    } else if pct > 10.0 {
        5.0
    } else if pct > 5.0 {
        3.0
    } else {
        0.0
    }
}
