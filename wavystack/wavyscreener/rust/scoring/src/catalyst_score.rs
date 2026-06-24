use time::OffsetDateTime;
use wavyscreener_common::models::CatalystEvent;

/// Scores the news strength component (0-20) based on catalyst category.
pub fn news_strength_score(catalyst: &CatalystEvent) -> f32 {
    catalyst.category.news_strength()
}

/// Scores the freshness component (0-15).
/// Decays linearly over 30 minutes from the catalyst timestamp.
/// Full score at 0 minutes elapsed, 0 at 30+ minutes.
pub fn freshness_score(catalyst: &CatalystEvent) -> f32 {
    let now = OffsetDateTime::now_utc();
    let elapsed_secs = (now - catalyst.timestamp).whole_seconds().max(0) as f64;
    let max_secs = 30.0 * 60.0; // 30 minutes

    if elapsed_secs >= max_secs {
        return 0.0;
    }

    let decay_ratio = 1.0 - (elapsed_secs / max_secs);
    (15.0 * decay_ratio) as f32
}
