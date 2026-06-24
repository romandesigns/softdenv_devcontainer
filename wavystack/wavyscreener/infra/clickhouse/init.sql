CREATE DATABASE IF NOT EXISTS wavyscreener;

-- Real-time trades
CREATE TABLE IF NOT EXISTS wavyscreener.trades (
    symbol String,
    price Float64,
    size UInt32,
    timestamp DateTime64(3, 'UTC'),
    conditions Array(String),
    source String
) ENGINE = MergeTree()
PARTITION BY toYYYYMMDD(timestamp)
ORDER BY (symbol, timestamp)
TTL toDateTime(timestamp) + INTERVAL 30 DAY;

-- 1-minute bars
CREATE TABLE IF NOT EXISTS wavyscreener.bars_1m (
    symbol String,
    open Float64,
    high Float64,
    low Float64,
    close Float64,
    volume UInt64,
    vwap Float64,
    trade_count UInt32,
    timestamp DateTime64(3, 'UTC'),
    source String
) ENGINE = MergeTree()
PARTITION BY toYYYYMMDD(timestamp)
ORDER BY (symbol, timestamp)
TTL toDateTime(timestamp) + INTERVAL 90 DAY;

-- Catalyst events from all sources
CREATE TABLE IF NOT EXISTS wavyscreener.catalyst_events (
    id UUID,
    symbol String,
    category String,
    headline String,
    source String,
    confidence Float32,
    raw_url Nullable(String),
    timestamp DateTime64(3, 'UTC')
) ENGINE = MergeTree()
PARTITION BY toYYYYMMDD(timestamp)
ORDER BY (symbol, timestamp);

-- Scored alerts history
CREATE TABLE IF NOT EXISTS wavyscreener.scored_alerts (
    id UUID,
    symbol String,
    score Float32,
    catalyst_category Nullable(String),
    catalyst_headline Nullable(String),
    price Float64,
    move_pct Float32,
    relative_volume Float32,
    float_shares Nullable(Float64),
    risk_flags Array(String),
    alert_type String,
    timestamp DateTime64(3, 'UTC')
) ENGINE = MergeTree()
PARTITION BY toYYYYMMDD(timestamp)
ORDER BY (timestamp, score);

-- Momentum signals for analysis
CREATE TABLE IF NOT EXISTS wavyscreener.momentum_signals (
    symbol String,
    price Float64,
    change_pct Float64,
    volume UInt64,
    relative_volume Float64,
    vwap Float64,
    gap_pct Nullable(Float64),
    premarket_high Nullable(Float64),
    is_halted UInt8,
    timestamp DateTime64(3, 'UTC')
) ENGINE = MergeTree()
PARTITION BY toYYYYMMDD(timestamp)
ORDER BY (symbol, timestamp)
TTL toDateTime(timestamp) + INTERVAL 90 DAY;

-- Materialized view: aggregate volume per symbol per minute
CREATE MATERIALIZED VIEW IF NOT EXISTS wavyscreener.volume_per_minute_mv
ENGINE = SummingMergeTree()
PARTITION BY toYYYYMMDD(minute)
ORDER BY (symbol, minute)
AS SELECT
    symbol,
    toStartOfMinute(timestamp) AS minute,
    sum(size) AS total_volume,
    count() AS trade_count,
    avg(price) AS avg_price
FROM wavyscreener.trades
GROUP BY symbol, minute;
