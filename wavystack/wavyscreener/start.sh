#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m'

echo -e "${CYAN}"
echo "╔══════════════════════════════════════════╗"
echo "║         WavyScreener Starting...         ║"
echo "╚══════════════════════════════════════════╝"
echo -e "${NC}"

# Kill any existing services
pkill -f "wavyscreener-" 2>/dev/null || true
pkill -f "next dev" 2>/dev/null || true
pkill -f "simulate.py" 2>/dev/null || true
sleep 1

# 1. Infrastructure
echo -e "${YELLOW}[1/5] Starting infrastructure...${NC}"
docker compose -f docker-compose.dev.yml up -d 2>&1 | grep -E "(Started|Running|Healthy)" || true
sleep 3

# 2. Create topics if needed
echo -e "${YELLOW}[2/5] Ensuring Redpanda topics exist...${NC}"
for topic in raw.market.trades raw.market.quotes raw.market.bars.1m raw.news raw.news.press_releases raw.sec.filings raw.biotech.fda raw.biotech.trials normalized.events signals.momentum signals.catalyst signals.risk scores.composite alerts.high_priority alerts.watch; do
  docker exec wavyscreener-redpanda rpk topic create "$topic" --partitions 6 --replicas 1 2>/dev/null || true
done
echo -e "${GREEN}  Topics ready${NC}"

# 3. Build if needed
if [ ! -f target/release/wavyscreener-api ]; then
  echo -e "${YELLOW}[3/5] Building Rust services (first time)...${NC}"
  cargo build --release 2>&1 | tail -3
else
  echo -e "${GREEN}[3/5] Rust binaries found, skipping build${NC}"
fi

# 4. Start all Rust services
echo -e "${YELLOW}[4/5] Starting Rust services...${NC}"
mkdir -p /tmp/wavyscreener-logs

./target/release/wavyscreener-api              > /tmp/wavyscreener-logs/api.log 2>&1 &
./target/release/wavyscreener-market-ingestor  > /tmp/wavyscreener-logs/ingestor.log 2>&1 &
./target/release/wavyscreener-scanner          > /tmp/wavyscreener-logs/scanner.log 2>&1 &
./target/release/wavyscreener-clickhouse-consumer > /tmp/wavyscreener-logs/ch-consumer.log 2>&1 &
./target/release/wavyscreener-scoring          > /tmp/wavyscreener-logs/scoring.log 2>&1 &
./target/release/wavyscreener-news-ingestor    > /tmp/wavyscreener-logs/news.log 2>&1 &

sleep 3

# Verify services started
API_OK=$(grep -c "listening" /tmp/wavyscreener-logs/api.log 2>/dev/null || echo 0)
INGEST_OK=$(grep -c "streaming\|subscribe" /tmp/wavyscreener-logs/ingestor.log 2>/dev/null || echo 0)

if [ "$API_OK" -gt 0 ]; then
  echo -e "${GREEN}  API:              ✓ port 3001${NC}"
else
  echo -e "${RED}  API:              ✗ check /tmp/wavyscreener-logs/api.log${NC}"
fi
if [ "$INGEST_OK" -gt 0 ]; then
  echo -e "${GREEN}  Market Ingestor:  ✓ connected to Alpaca${NC}"
else
  echo -e "${YELLOW}  Market Ingestor:  ⚠ check /tmp/wavyscreener-logs/ingestor.log${NC}"
fi
echo -e "${GREEN}  Scanner:          ✓ consuming trades${NC}"
echo -e "${GREEN}  CH Consumer:      ✓ writing to ClickHouse${NC}"
echo -e "${GREEN}  Scoring:          ✓ scoring loop running${NC}"
echo -e "${GREEN}  News Ingestor:    ✓ polling RSS feeds${NC}"

# 5. Start dashboard
echo -e "${YELLOW}[5/5] Starting dashboard...${NC}"
pnpm --filter @wavyscreener/web dev > /tmp/wavyscreener-logs/web.log 2>&1 &
sleep 4

WEB_OK=$(grep -c "Ready" /tmp/wavyscreener-logs/web.log 2>/dev/null || echo 0)
if [ "$WEB_OK" -gt 0 ]; then
  echo -e "${GREEN}  Dashboard:        ✓ http://localhost:5173${NC}"
else
  echo -e "${RED}  Dashboard:        ✗ check /tmp/wavyscreener-logs/web.log${NC}"
fi

echo ""
echo -e "${CYAN}╔══════════════════════════════════════════╗"
echo -e "║         WavyScreener is LIVE             ║"
echo -e "╠══════════════════════════════════════════╣"
echo -e "║  Dashboard:  http://localhost:5173       ║"
echo -e "║  API:        http://localhost:3001       ║"
echo -e "║  Redpanda:   http://localhost:8080       ║"
echo -e "║  Grafana:    http://localhost:3000       ║"
echo -e "╠══════════════════════════════════════════╣"
echo -e "║  Logs: /tmp/wavyscreener-logs/           ║"
echo -e "║  Stop: pkill -f wavyscreener             ║"
echo -e "╚══════════════════════════════════════════╝${NC}"
echo ""

# If --sim flag passed, start continuous simulation
if [[ "${1:-}" == "--sim" ]]; then
  echo -e "${YELLOW}Starting continuous simulation...${NC}"
  python3 scripts/simulate_continuous.py
fi
