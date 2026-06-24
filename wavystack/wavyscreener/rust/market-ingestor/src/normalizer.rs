use anyhow::Result;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use wavyscreener_common::models::{Bar, DataSource, Trade};

use crate::alpaca::AlpacaEvent;
use crate::producer::MarketProducer;

pub async fn process_event(event: &AlpacaEvent, producer: &MarketProducer) -> Result<()> {
    match event.msg_type.as_str() {
        "t" => {
            if let Some(trade) = normalize_trade(event)? {
                producer.send_trade(&trade).await?;
            }
        }
        "b" => {
            if let Some(bar) = normalize_bar(event)? {
                producer.send_bar(&bar).await?;
            }
        }
        "success" | "subscription" => {}
        "error" => {
            tracing::error!(msg = ?event.msg, "alpaca error");
        }
        other => {
            tracing::debug!(msg_type = other, "unhandled message type");
        }
    }
    Ok(())
}

fn normalize_trade(event: &AlpacaEvent) -> Result<Option<Trade>> {
    let (Some(symbol), Some(price), Some(size), Some(ts)) =
        (&event.symbol, event.price, event.size, &event.timestamp)
    else {
        return Ok(None);
    };

    let timestamp = OffsetDateTime::parse(ts, &Rfc3339)?;

    Ok(Some(Trade {
        symbol: symbol.clone(),
        price,
        size,
        timestamp,
        conditions: event.conditions.clone().unwrap_or_default(),
        source: DataSource::Alpaca,
    }))
}

fn normalize_bar(event: &AlpacaEvent) -> Result<Option<Bar>> {
    let (Some(symbol), Some(open), Some(high), Some(low), Some(price), Some(volume), Some(ts)) = (
        &event.symbol,
        event.open,
        event.high,
        event.low,
        event.price,
        event.volume,
        &event.timestamp,
    ) else {
        return Ok(None);
    };

    let timestamp = OffsetDateTime::parse(ts, &Rfc3339)?;

    Ok(Some(Bar {
        symbol: symbol.clone(),
        open,
        high,
        low,
        close: price,
        volume,
        vwap: event.vwap.unwrap_or(0.0),
        trade_count: event.trade_count.unwrap_or(0),
        timestamp,
        source: DataSource::Alpaca,
    }))
}
