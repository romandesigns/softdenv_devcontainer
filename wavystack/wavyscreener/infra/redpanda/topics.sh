#!/usr/bin/env bash
set -euo pipefail

BROKER="localhost:19092"

topics=(
  "raw.market.trades"
  "raw.market.quotes"
  "raw.market.bars.1m"
  "raw.news"
  "raw.news.press_releases"
  "raw.sec.filings"
  "raw.biotech.fda"
  "raw.biotech.trials"
  "normalized.events"
  "signals.momentum"
  "signals.catalyst"
  "signals.risk"
  "scores.composite"
  "alerts.high_priority"
  "alerts.watch"
)

for topic in "${topics[@]}"; do
  echo "Creating topic: $topic"
  rpk topic create "$topic" \
    --brokers "$BROKER" \
    --partitions 6 \
    --replicas 1 \
    2>/dev/null || echo "  (already exists)"
done

echo "Done. Topics:"
rpk topic list --brokers "$BROKER"
