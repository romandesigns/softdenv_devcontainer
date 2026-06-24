#!/usr/bin/env python3
"""
Continuous market simulation — runs forever, generating realistic events.
Simulates a full trading day with momentum buildups, catalyst drops, and cooldowns.
"""

import json
import math
import random
import signal
import sys
import time
import uuid
from datetime import datetime, timezone

from confluent_kafka import Producer
import redis

KAFKA_BROKER = "localhost:19092"
REDIS_HOST = "localhost"
REDIS_PORT = 6379

TICKERS = {
    "IONQ": {"base": 9.40, "float": 180_000_000, "sector": "quantum", "volatility": 0.08},
    "RGTI": {"base": 2.85, "float": 140_000_000, "sector": "quantum", "volatility": 0.10},
    "SOUN": {"base": 5.60, "float": 250_000_000, "sector": "ai", "volatility": 0.07},
    "SMCI": {"base": 38.50, "float": 520_000_000, "sector": "tech", "volatility": 0.06},
    "RKLB": {"base": 7.20, "float": 420_000_000, "sector": "space", "volatility": 0.07},
    "PLTR": {"base": 24.80, "float": 1_900_000_000, "sector": "tech", "volatility": 0.04},
    "COIN": {"base": 225.40, "float": 160_000_000, "sector": "crypto", "volatility": 0.05},
    "NVDA": {"base": 142.50, "float": 2_400_000_000, "sector": "tech", "volatility": 0.03},
    "TSLA": {"base": 248.30, "float": 2_800_000_000, "sector": "ev", "volatility": 0.04},
    "AAPL": {"base": 198.70, "float": 15_200_000_000, "sector": "tech", "volatility": 0.01},
    "AMD":  {"base": 165.20, "float": 1_600_000_000, "sector": "tech", "volatility": 0.03},
    "GME":  {"base": 22.10, "float": 300_000_000, "sector": "meme", "volatility": 0.08},
    "NIO":  {"base": 5.80, "float": 1_700_000_000, "sector": "ev", "volatility": 0.05},
    "ARM":  {"base": 135.60, "float": 100_000_000, "sector": "tech", "volatility": 0.04},
    "SOFI": {"base": 8.90, "float": 900_000_000, "sector": "fintech", "volatility": 0.04},
    "SPY":  {"base": 545.20, "float": 900_000_000, "sector": "etf", "volatility": 0.005},
    "QQQ":  {"base": 475.80, "float": 500_000_000, "sector": "etf", "volatility": 0.007},
    "MSFT": {"base": 442.50, "float": 7_400_000_000, "sector": "tech", "volatility": 0.02},
    "META": {"base": 505.30, "float": 2_200_000_000, "sector": "tech", "volatility": 0.02},
    "AMZN": {"base": 193.60, "float": 8_400_000_000, "sector": "tech", "volatility": 0.02},
}

CATALYST_POOL = [
    ("FdaApproval", "receives FDA breakthrough therapy designation for novel treatment", 0.03),
    ("FdaApproval", "announces FDA approval of supplemental New Drug Application", 0.02),
    ("ClinicalTrial", "reports positive Phase 3 clinical trial results, meeting primary endpoint", 0.03),
    ("EarningsBeat", "reports quarterly revenue beating estimates by 35%, raises full-year guidance", 0.05),
    ("EarningsBeat", "posts surprise profit, revenue up 48% year-over-year", 0.04),
    ("GuidanceRaise", "raises full-year revenue guidance above Street consensus", 0.04),
    ("MaterialAgreement", "enters into definitive agreement for strategic acquisition", 0.04),
    ("MaterialAgreement", "signs multi-year supply agreement with major enterprise customer", 0.05),
    ("GovernmentContract", "awarded multi-million dollar contract by U.S. Department of Defense", 0.03),
    ("GovernmentContract", "selected for NASA mission-critical systems contract", 0.02),
    ("MergerAcquisition", "to be acquired in all-cash deal at significant premium", 0.01),
    ("SectorHype", "announces integration with leading AI platform, shares surge", 0.06),
    ("SectorHype", "highlighted in analyst report as top quantum computing play", 0.05),
    ("AnalystUpgrade", "upgraded to Outperform with price target raised 40%", 0.05),
    ("InsiderBuying", "CEO purchases $2.1M of common stock on open market", 0.03),
    ("Offering", "announces $150M registered direct offering priced at discount", 0.03),
    ("Offering", "prices secondary offering of 15M shares", 0.02),
    ("AtmAgreement", "enters into $200M at-the-market equity offering program", 0.02),
    ("ReverseSplit", "announces 1-for-15 reverse stock split effective next week", 0.02),
]

running = True

def handle_signal(sig, frame):
    global running
    print("\nShutting down simulation...")
    running = False

signal.signal(signal.SIGINT, handle_signal)
signal.signal(signal.SIGTERM, handle_signal)


class TickerState:
    def __init__(self, symbol: str, info: dict):
        self.symbol = symbol
        self.base_price = info["base"]
        self.price = info["base"]
        self.prev_close = info["base"]
        self.high = info["base"]
        self.low = info["base"]
        self.open = info["base"]
        self.volatility = info["volatility"]
        self.float_shares = info["float"]
        self.sector = info["sector"]
        self.volume = 0
        self.avg_volume = random.randint(2_000_000, 20_000_000)
        self.vwap_num = 0.0
        self.vwap_vol = 0
        self.catalyst = None
        self.catalyst_time = None
        self.momentum = 0.0  # -1 to 1, drives price direction
        self.bar_open = info["base"]
        self.bar_high = info["base"]
        self.bar_low = info["base"]
        self.bar_volume = 0
        self.bar_trades = 0

    @property
    def change_pct(self):
        if self.prev_close == 0:
            return 0
        return ((self.price - self.prev_close) / self.prev_close) * 100

    @property
    def relative_volume(self):
        if self.avg_volume == 0:
            return 0
        return self.volume / max(1, self.avg_volume)

    @property
    def vwap(self):
        if self.vwap_vol == 0:
            return self.price
        return self.vwap_num / self.vwap_vol

    def tick(self):
        vol_mult = 1.0 + abs(self.momentum) * 3
        drift = self.momentum * self.volatility * 0.1
        noise = random.gauss(0, self.volatility * 0.02)
        change = drift + noise
        self.price = max(0.01, self.price * (1 + change))

        if self.price > self.high:
            self.high = self.price
        if self.price < self.low:
            self.low = self.price

        size = int(random.randint(50, 2000) * vol_mult)
        self.volume += size
        self.vwap_num += self.price * size
        self.vwap_vol += size

        self.bar_high = max(self.bar_high, self.price)
        self.bar_low = min(self.bar_low, self.price)
        self.bar_volume += size
        self.bar_trades += 1

        # Momentum decay
        self.momentum *= 0.998

        return size

    def close_bar(self):
        bar = {
            "symbol": self.symbol,
            "open": round(self.bar_open, 2),
            "high": round(self.bar_high, 2),
            "low": round(self.bar_low, 2),
            "close": round(self.price, 2),
            "volume": self.bar_volume,
            "vwap": round(self.vwap, 2),
            "trade_count": self.bar_trades,
            "timestamp": datetime.now(timezone.utc).isoformat(),
            "source": "alpaca",
        }
        self.bar_open = self.price
        self.bar_high = self.price
        self.bar_low = self.price
        self.bar_volume = 0
        self.bar_trades = 0
        return bar

    def apply_catalyst(self, cat_type: str, headline: str):
        self.catalyst = {"category": cat_type, "headline": headline}
        self.catalyst_time = time.time()

        bullish = cat_type not in ("Offering", "AtmAgreement", "ReverseSplit", "EarningsMiss")
        strength = {
            "FdaApproval": 0.8, "ClinicalTrial": 0.7, "EarningsBeat": 0.6,
            "GuidanceRaise": 0.5, "GovernmentContract": 0.6, "MaterialAgreement": 0.5,
            "MergerAcquisition": 0.9, "SectorHype": 0.4, "AnalystUpgrade": 0.3,
            "InsiderBuying": 0.25, "Offering": 0.5, "AtmAgreement": 0.4,
            "ReverseSplit": 0.3,
        }.get(cat_type, 0.3)

        self.momentum = strength if bullish else -strength


def now_iso():
    return datetime.now(timezone.utc).isoformat()


def main():
    producer = Producer({"bootstrap.servers": KAFKA_BROKER})
    r = redis.Redis(host=REDIS_HOST, port=REDIS_PORT, decode_responses=True)

    states = {sym: TickerState(sym, info) for sym, info in TICKERS.items()}

    print("╔══════════════════════════════════════════╗")
    print("║   Continuous Market Simulation Running   ║")
    print("║   Press Ctrl+C to stop                   ║")
    print("╚══════════════════════════════════════════╝")
    print()

    tick_count = 0
    bar_interval = 60  # close a bar every 60 ticks (~60s)
    catalyst_interval = 45  # chance of catalyst every 45 ticks

    while running:
        tick_count += 1

        # Generate trades for all tickers
        for sym, state in states.items():
            size = state.tick()
            trade = {
                "symbol": sym,
                "price": round(state.price, 2),
                "size": size,
                "timestamp": now_iso(),
                "conditions": [],
                "source": "alpaca",
            }
            producer.produce("raw.market.trades", key=sym, value=json.dumps(trade))

        # Periodic bar close
        if tick_count % bar_interval == 0:
            for sym, state in states.items():
                bar = state.close_bar()
                producer.produce("raw.market.bars.1m", key=sym, value=json.dumps(bar))

        # Random catalyst events
        if tick_count % catalyst_interval == 0:
            for cat_type, headline_template, probability in CATALYST_POOL:
                if random.random() < probability:
                    sym = random.choice(list(states.keys()))
                    state = states[sym]
                    headline = f"{sym} {headline_template}"
                    state.apply_catalyst(cat_type, headline)

                    source_map = {"Offering": "SecEdgar", "AtmAgreement": "SecEdgar",
                                  "ReverseSplit": "SecEdgar", "InsiderBuying": "SecEdgar"}
                    source = source_map.get(cat_type, random.choice(["Finnhub", "GlobeNewswire", "PrNewswire"]))

                    event = {
                        "id": str(uuid.uuid4()),
                        "symbol": sym,
                        "category": cat_type,
                        "headline": headline,
                        "source": source,
                        "confidence": round(random.uniform(0.75, 0.98), 3),
                        "raw_url": None,
                        "timestamp": now_iso(),
                    }
                    topic = "raw.sec.filings" if source == "SecEdgar" else "signals.catalyst"
                    producer.produce(topic, key=sym, value=json.dumps(event))

                    emoji = "🔴" if cat_type in ("Offering", "AtmAgreement", "ReverseSplit") else "🟢"
                    print(f"  {emoji} CATALYST: {sym:5s} | {cat_type:20s} | {headline[:60]}")
                    break  # one catalyst per interval

        # Update momentum signals + Redis every 5 ticks
        if tick_count % 5 == 0:
            for sym, state in states.items():
                signal_data = {
                    "symbol": sym,
                    "price": round(state.price, 2),
                    "change_pct": round(state.change_pct, 2),
                    "volume": state.volume,
                    "relative_volume": round(state.relative_volume, 1),
                    "vwap": round(state.vwap, 2),
                    "gap_pct": round(state.change_pct * 0.6, 2) if state.change_pct > 5 else None,
                    "premarket_high": None,
                    "is_halted": False,
                    "timestamp": now_iso(),
                }
                producer.produce("signals.momentum", key=sym, value=json.dumps(signal_data))

                # Redis snapshot
                cat_headline = state.catalyst["headline"] if state.catalyst else ""
                snapshot = {
                    "price": str(round(state.price, 2)),
                    "change_pct": str(round(state.change_pct, 2)),
                    "volume": str(state.volume),
                    "relative_volume": str(round(state.relative_volume, 1)),
                    "vwap": str(round(state.vwap, 2)),
                    "catalyst_headline": cat_headline,
                }
                r.hset(f"ticker:{sym}:snapshot", mapping=snapshot)
                r.expire(f"ticker:{sym}:snapshot", 86400)
                r.zadd("rank:volume_acceleration", {sym: state.relative_volume})
                r.zadd("rank:premarket_momentum", {sym: abs(state.change_pct)})

                # Compute score
                news_str = 0
                if state.catalyst:
                    news_map = {
                        "FdaApproval": 20, "ClinicalTrial": 18, "EarningsBeat": 16,
                        "GovernmentContract": 16, "MaterialAgreement": 14, "MergerAcquisition": 17,
                        "GuidanceRaise": 15, "SectorHype": 8, "AnalystUpgrade": 10,
                        "InsiderBuying": 12, "Offering": 3, "AtmAgreement": 3, "ReverseSplit": 5,
                    }
                    news_str = news_map.get(state.catalyst["category"], 5)

                freshness = 15 if state.catalyst_time and (time.time() - state.catalyst_time) < 1800 else 0
                rvol_score = min(15, state.relative_volume * 1.2)
                momentum_score = min(15, abs(state.change_pct) * 0.3)
                float_score = 10 if state.float_shares < 500_000_000 else 5
                liquidity = 3
                dilution = 12 if state.catalyst and state.catalyst["category"] in ("Offering", "AtmAgreement") else 0
                no_news = 8 if not state.catalyst and state.relative_volume > 5 else 0

                score = max(0, min(100, int(
                    news_str + freshness + rvol_score + momentum_score + float_score + liquidity - dilution - no_news
                )))
                r.zadd("rank:catalyst_quality", {sym: score})

                # Publish scored alert if score >= 50
                if score >= 50:
                    is_risk = state.catalyst and state.catalyst["category"] in ("Offering", "AtmAgreement")
                    alert_type = "risk_warning" if is_risk else ("high_quality_catalyst" if score >= 80 else "ignition")
                    risk_flags = ["offering_detected", "dilution_risk"] if is_risk else []

                    alert = {
                        "id": str(uuid.uuid4()),
                        "symbol": sym,
                        "score": score,
                        "catalyst_category": state.catalyst["category"] if state.catalyst else None,
                        "catalyst_headline": cat_headline or None,
                        "price": round(state.price, 2),
                        "move_pct": round(state.change_pct, 1),
                        "relative_volume": round(state.relative_volume, 1),
                        "float_shares": state.float_shares,
                        "risk_flags": risk_flags,
                        "alert_type": alert_type,
                        "timestamp": now_iso(),
                    }
                    producer.produce("alerts.high_priority", key=sym, value=json.dumps(alert))

                    # Also push to Redis alerts stream for WebSocket fanout
                    r.xadd("alerts:stream", {"data": json.dumps(alert)}, maxlen=500)

        producer.flush()

        # Status line every 30 ticks
        if tick_count % 30 == 0:
            top = sorted(states.values(), key=lambda s: s.relative_volume, reverse=True)[:3]
            top_str = " | ".join(f"{s.symbol} {s.change_pct:+.1f}% rv:{s.relative_volume:.1f}x" for s in top)
            print(f"  [tick {tick_count:>5}] Top movers: {top_str}")

        time.sleep(1)

    producer.flush()
    print("\nSimulation stopped.")


if __name__ == "__main__":
    main()
