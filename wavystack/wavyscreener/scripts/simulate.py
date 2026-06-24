#!/usr/bin/env python3
"""
WavyScreener simulation — pushes realistic market data through the full pipeline.

Simulates:
1. Trades for 20 tickers with varying momentum profiles
2. Catalyst events (FDA approval, earnings beat, offerings, etc.)
3. Momentum signals with relative volume spikes
4. Scored alerts with composite scores

Publishes directly to Redpanda topics so every downstream service
(scanner, scoring, clickhouse-consumer, API, dashboard) picks it up live.
"""

import json
import random
import time
import uuid
from datetime import datetime, timezone, timedelta
from confluent_kafka import Producer

KAFKA_BROKER = "localhost:19092"

# Simulated ticker universe with base prices and floats
TICKERS = {
    "NVDA": {"price": 142.50, "float": 2_400_000_000, "sector": "tech"},
    "TSLA": {"price": 248.30, "float": 2_800_000_000, "sector": "ev"},
    "AAPL": {"price": 198.70, "float": 15_200_000_000, "sector": "tech"},
    "AMD":  {"price": 165.20, "float": 1_600_000_000, "sector": "tech"},
    "PLTR": {"price": 24.80,  "float": 1_900_000_000, "sector": "tech"},
    "SMCI": {"price": 38.50,  "float": 520_000_000, "sector": "tech"},
    "IONQ": {"price": 9.40,   "float": 180_000_000, "sector": "quantum"},
    "RGTI": {"price": 2.85,   "float": 140_000_000, "sector": "quantum"},
    "SOUN": {"price": 5.60,   "float": 250_000_000, "sector": "ai"},
    "RKLB": {"price": 7.20,   "float": 420_000_000, "sector": "space"},
    "SOFI": {"price": 8.90,   "float": 900_000_000, "sector": "fintech"},
    "COIN": {"price": 225.40, "float": 160_000_000, "sector": "crypto"},
    "GME":  {"price": 22.10,  "float": 300_000_000, "sector": "meme"},
    "NIO":  {"price": 5.80,   "float": 1_700_000_000, "sector": "ev"},
    "ARM":  {"price": 135.60, "float": 100_000_000, "sector": "tech"},
    "SPY":  {"price": 545.20, "float": 900_000_000, "sector": "etf"},
    "QQQ":  {"price": 475.80, "float": 500_000_000, "sector": "etf"},
    "MSFT": {"price": 442.50, "float": 7_400_000_000, "sector": "tech"},
    "META": {"price": 505.30, "float": 2_200_000_000, "sector": "tech"},
    "AMZN": {"price": 193.60, "float": 8_400_000_000, "sector": "tech"},
}

# Hot runners — these will get big moves + catalysts
HOT_RUNNERS = ["IONQ", "RGTI", "SOUN", "SMCI", "RKLB"]

CATALYST_SCENARIOS = [
    {
        "symbol": "IONQ",
        "category": "GovernmentContract",
        "headline": "IonQ Awarded $54.5M Contract by U.S. Air Force for Quantum Computing Systems",
        "source": "GlobeNewswire",
        "move_pct": 45.0,
        "rvol": 22.5,
    },
    {
        "symbol": "RGTI",
        "category": "MaterialAgreement",
        "headline": "Rigetti Computing Announces Strategic Partnership with NVIDIA for Hybrid Quantum-Classical Computing",
        "source": "PrNewswire",
        "move_pct": 68.0,
        "rvol": 31.2,
    },
    {
        "symbol": "SOUN",
        "category": "EarningsBeat",
        "headline": "SoundHound AI Reports Q2 Revenue of $25.1M, Beating Estimates by 40%, Raises Full-Year Guidance",
        "source": "Finnhub",
        "move_pct": 32.0,
        "rvol": 15.8,
    },
    {
        "symbol": "SMCI",
        "category": "MaterialAgreement",
        "headline": "Super Micro Computer Signs $2.1B Supply Agreement with Major Cloud Provider for AI Server Infrastructure",
        "source": "Benzinga",
        "move_pct": 28.0,
        "rvol": 12.4,
    },
    {
        "symbol": "RKLB",
        "category": "GovernmentContract",
        "headline": "Rocket Lab Secures $147M NASA Contract for Neutron Rocket Lunar Payload Delivery",
        "source": "GlobeNewswire",
        "move_pct": 38.0,
        "rvol": 18.6,
    },
    {
        "symbol": "PLTR",
        "category": "SectorHype",
        "headline": "Palantir Selected as Primary AI Platform for NATO Allied Command Operations",
        "source": "Finnhub",
        "move_pct": 12.0,
        "rvol": 5.2,
    },
    {
        "symbol": "COIN",
        "category": "SectorHype",
        "headline": "Bitcoin Surges Past $110K as Coinbase Reports Record Institutional Trading Volume",
        "source": "Benzinga",
        "move_pct": 15.0,
        "rvol": 7.8,
    },
    {
        "symbol": "GME",
        "category": "Offering",
        "headline": "GameStop Announces 20M Share At-The-Market Offering Program",
        "source": "SecEdgar",
        "move_pct": -12.0,
        "rvol": 8.5,
    },
    {
        "symbol": "NIO",
        "category": "Offering",
        "headline": "NIO Inc. Prices $1.5B Convertible Notes Offering at 3.875%",
        "source": "SecEdgar",
        "move_pct": -8.5,
        "rvol": 4.2,
    },
]


def now_iso():
    return datetime.now(timezone.utc).isoformat()


def make_trade(symbol: str, price: float, size: int):
    return {
        "symbol": symbol,
        "price": round(price, 2),
        "size": size,
        "timestamp": now_iso(),
        "conditions": [],
        "source": "alpaca",
    }


def make_bar(symbol: str, o: float, h: float, l: float, c: float, vol: int, vwap: float):
    return {
        "symbol": symbol,
        "open": round(o, 2),
        "high": round(h, 2),
        "low": round(l, 2),
        "close": round(c, 2),
        "volume": vol,
        "vwap": round(vwap, 2),
        "trade_count": random.randint(50, 500),
        "timestamp": now_iso(),
        "source": "alpaca",
    }


def make_catalyst(scenario: dict):
    source_map = {
        "GlobeNewswire": "GlobeNewswire",
        "PrNewswire": "PrNewswire",
        "Finnhub": "Finnhub",
        "Benzinga": "Benzinga",
        "SecEdgar": "SecEdgar",
    }
    return {
        "id": str(uuid.uuid4()),
        "symbol": scenario["symbol"],
        "category": scenario["category"],
        "headline": scenario["headline"],
        "source": source_map.get(scenario["source"], "Manual"),
        "confidence": round(random.uniform(0.75, 0.98), 3),
        "raw_url": None,
        "timestamp": now_iso(),
    }


def make_momentum_signal(symbol: str, price: float, change_pct: float, volume: int, rvol: float, vwap: float):
    return {
        "symbol": symbol,
        "price": round(price, 2),
        "change_pct": round(change_pct, 2),
        "volume": volume,
        "relative_volume": round(rvol, 1),
        "vwap": round(vwap, 2),
        "gap_pct": round(change_pct * 0.6, 2) if change_pct > 5 else None,
        "premarket_high": round(price * 0.95, 2) if change_pct > 10 else None,
        "is_halted": False,
        "timestamp": now_iso(),
    }


def make_scored_alert(symbol: str, scenario: dict, price: float):
    score = min(100, max(0, int(
        scenario.get("_news_strength", 15)
        + 12  # freshness
        + min(15, scenario["rvol"])
        + min(15, abs(scenario["move_pct"]) * 0.3)
        + (10 if TICKERS[symbol]["float"] < 500_000_000 else 5)
        + 3  # liquidity
        - (12 if scenario["category"] in ("Offering", "AtmAgreement") else 0)
    )))

    is_risk = scenario["category"] in ("Offering", "AtmAgreement")
    alert_type = "risk_warning" if is_risk else ("high_quality_catalyst" if score >= 80 else "ignition")

    risk_flags = []
    if is_risk:
        risk_flags.append("offering_detected")
        risk_flags.append("dilution_risk")

    return {
        "id": str(uuid.uuid4()),
        "symbol": symbol,
        "score": score,
        "catalyst_category": scenario["category"],
        "catalyst_headline": scenario["headline"],
        "price": round(price, 2),
        "move_pct": scenario["move_pct"],
        "relative_volume": scenario["rvol"],
        "float_shares": TICKERS[symbol]["float"],
        "risk_flags": risk_flags,
        "alert_type": alert_type,
        "timestamp": now_iso(),
    }


def delivery_report(err, msg):
    if err:
        print(f"  ERROR: {err}")


def main():
    producer = Producer({"bootstrap.servers": KAFKA_BROKER})

    print("=" * 60)
    print("  WavyScreener Simulation")
    print("  Pushing realistic data through the full pipeline")
    print("=" * 60)
    print()

    # Phase 1: Generate baseline trades for all tickers
    print("[1/5] Generating baseline trades for all 20 tickers...")
    for symbol, info in TICKERS.items():
        base_price = info["price"]
        for i in range(50):
            jitter = random.uniform(-0.005, 0.005)
            price = base_price * (1 + jitter)
            size = random.randint(10, 500)
            trade = make_trade(symbol, price, size)
            producer.produce(
                "raw.market.trades",
                key=symbol,
                value=json.dumps(trade),
                callback=delivery_report,
            )
        producer.flush()
        print(f"  {symbol}: 50 trades @ ~${base_price:.2f}")
    print()

    time.sleep(2)

    # Phase 2: Generate momentum signals for all tickers
    print("[2/5] Publishing momentum signals...")
    for symbol, info in TICKERS.items():
        base_price = info["price"]
        scenario = next((s for s in CATALYST_SCENARIOS if s["symbol"] == symbol), None)

        if scenario:
            move = scenario["move_pct"]
            rvol = scenario["rvol"]
        else:
            move = random.uniform(-3, 6)
            rvol = random.uniform(0.5, 3.0)

        current_price = base_price * (1 + move / 100)
        volume = int(random.randint(500_000, 5_000_000) * max(1, rvol))
        vwap = (base_price + current_price) / 2

        signal = make_momentum_signal(symbol, current_price, move, volume, rvol, vwap)
        producer.produce(
            "signals.momentum",
            key=symbol,
            value=json.dumps(signal),
            callback=delivery_report,
        )
        label = "HOT" if symbol in HOT_RUNNERS else "   "
        print(f"  {label} {symbol:5s}: {move:+7.1f}%  rVol: {rvol:5.1f}x  Vol: {volume:>12,}")
    producer.flush()
    print()

    time.sleep(2)

    # Phase 3: Fire catalyst events
    print("[3/5] Publishing catalyst events...")
    for scenario in CATALYST_SCENARIOS:
        catalyst = make_catalyst(scenario)
        topic = "raw.sec.filings" if scenario["source"] == "SecEdgar" else "signals.catalyst"
        producer.produce(
            topic,
            key=scenario["symbol"],
            value=json.dumps(catalyst),
            callback=delivery_report,
        )

        emoji = "+" if scenario["move_pct"] > 0 else "-"
        print(f"  [{emoji}] {scenario['symbol']:5s} | {scenario['category']:20s} | {scenario['headline'][:65]}...")
    producer.flush()
    print()

    time.sleep(2)

    # Phase 4: Generate hot runner trade bursts (simulates momentum breakout)
    print("[4/5] Simulating momentum breakouts for hot runners...")
    for symbol in HOT_RUNNERS:
        info = TICKERS[symbol]
        scenario = next(s for s in CATALYST_SCENARIOS if s["symbol"] == symbol)
        base = info["price"]
        move = scenario["move_pct"]

        # Simulate price ramping up over 200 trades
        for i in range(200):
            progress = i / 200
            current_move = move * progress
            jitter = random.uniform(-0.3, 0.5)
            price = base * (1 + (current_move + jitter) / 100)
            size = int(random.randint(100, 2000) * (1 + progress * 3))
            trade = make_trade(symbol, price, size)
            producer.produce(
                "raw.market.trades",
                key=symbol,
                value=json.dumps(trade),
                callback=delivery_report,
            )

        final_price = base * (1 + move / 100)
        print(f"  {symbol}: ${base:.2f} -> ${final_price:.2f} ({move:+.1f}%) — 200 trades")
    producer.flush()
    print()

    time.sleep(2)

    # Phase 5: Push scored alerts
    print("[5/5] Publishing scored alerts...")
    for scenario in CATALYST_SCENARIOS:
        symbol = scenario["symbol"]
        info = TICKERS[symbol]
        price = info["price"] * (1 + scenario["move_pct"] / 100)

        news_map = {
            "FdaApproval": 20, "GovernmentContract": 16, "MaterialAgreement": 14,
            "EarningsBeat": 16, "GuidanceRaise": 15, "MergerAcquisition": 17,
            "SectorHype": 8, "Offering": 3, "AtmAgreement": 3,
        }
        scenario["_news_strength"] = news_map.get(scenario["category"], 8)

        alert = make_scored_alert(symbol, scenario, price)
        producer.produce(
            "alerts.high_priority",
            key=symbol,
            value=json.dumps(alert),
            callback=delivery_report,
        )

        score = alert["score"]
        atype = alert["alert_type"]
        icon = {"high_quality_catalyst": "HQ", "ignition": "IG", "risk_warning": "RK"}.get(atype, "??")
        print(f"  [{icon}] {symbol:5s} Score: {score:3d}  |  {scenario['move_pct']:+6.1f}%  |  {scenario['headline'][:55]}...")
    producer.flush()
    print()

    # Phase 6: Update Redis directly for immediate dashboard display
    print("[6/6] Updating Redis rankings for instant dashboard display...")
    import redis
    r = redis.Redis(host="localhost", port=6379, decode_responses=True)

    for symbol, info in TICKERS.items():
        scenario = next((s for s in CATALYST_SCENARIOS if s["symbol"] == symbol), None)
        if scenario:
            move = scenario["move_pct"]
            rvol = scenario["rvol"]
            headline = scenario["headline"]
        else:
            move = random.uniform(-3, 6)
            rvol = random.uniform(0.5, 3.0)
            headline = ""

        current_price = info["price"] * (1 + move / 100)
        volume = int(random.randint(500_000, 5_000_000) * max(1, rvol))

        # Compute a rough score
        score = max(0, min(100, int(
            (15 if scenario else 2)
            + 12
            + min(15, rvol)
            + min(15, abs(move) * 0.3)
            + (10 if info["float"] < 500_000_000 else 5)
            + 3
            - (12 if scenario and scenario["category"] in ("Offering",) else 0)
        )))

        # Update ticker snapshot
        snapshot_key = f"ticker:{symbol}:snapshot"
        r.hset(snapshot_key, mapping={
            "price": str(round(current_price, 2)),
            "change_pct": str(round(move, 2)),
            "volume": str(volume),
            "relative_volume": str(round(rvol, 1)),
            "vwap": str(round((info["price"] + current_price) / 2, 2)),
            "catalyst_headline": headline,
        })
        r.expire(snapshot_key, 86400)

        # Add to ranked sets
        r.zadd("rank:catalyst_quality", {symbol: score})
        r.zadd("rank:volume_acceleration", {symbol: rvol})
        r.zadd("rank:premarket_momentum", {symbol: abs(move)})

    print(f"  Updated {len(TICKERS)} tickers in Redis")
    print()

    print("=" * 60)
    print("  Simulation complete!")
    print()
    print("  Data is flowing through:")
    print("    Redpanda topics -> Scanner -> Scoring -> Redis -> API -> Dashboard")
    print()
    print("  Open http://localhost:5173 to see live data")
    print("  Check Redpanda Console at http://localhost:8080")
    print("=" * 60)


if __name__ == "__main__":
    main()
