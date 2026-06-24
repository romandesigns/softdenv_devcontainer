#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"

cd "$PROJECT_DIR"

echo "==> Starting infrastructure..."
docker compose -f docker-compose.dev.yml up -d

echo "==> Waiting for services to be healthy..."
sleep 5

echo "==> Creating Redpanda topics..."
bash infra/redpanda/topics.sh

echo ""
echo "==> Infrastructure ready!"
echo ""
echo "Services:"
echo "  Redpanda Console: http://localhost:8080"
echo "  ClickHouse HTTP:  http://localhost:8123"
echo "  PostgreSQL:       localhost:5432"
echo "  Redis:            localhost:6379"
echo "  NATS:             localhost:4222"
echo "  NATS Monitor:     http://localhost:8222"
echo "  Prometheus:       http://localhost:9090"
echo "  Grafana:          http://localhost:3000 (admin/admin)"
echo ""
echo "To start Rust services:"
echo "  cargo run -p wavyscreener-market-ingestor"
echo "  cargo run -p wavyscreener-scanner"
echo "  cargo run -p wavyscreener-api"
echo ""
echo "To start the dashboard:"
echo "  pnpm dev"
