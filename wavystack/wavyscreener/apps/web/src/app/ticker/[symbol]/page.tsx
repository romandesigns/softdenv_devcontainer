"use client";

import { useParams, useRouter } from "next/navigation";
import { useEffect, useRef, useMemo } from "react";
import {
  createChart,
  ColorType,
  CrosshairMode,
  type IChartApi,
  type CandlestickData,
  type HistogramData,
  type Time,
} from "lightweight-charts";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Badge } from "@/components/ui/badge";
import { Separator } from "@/components/ui/separator";
import { ScrollArea } from "@/components/ui/scroll-area";
import { cn } from "@/lib/utils";
import {
  formatPrice,
  formatPct,
  formatNumber,
  formatRvol,
} from "@/lib/format";
import { useScreenerStore } from "@/stores/screenerStore";
import { useAlertStore } from "@/stores/alertStore";

// ---------------------------------------------------------------------------
// Sample data generator -- will be replaced with real API data later
// ---------------------------------------------------------------------------
function generateSampleCandles(
  symbol: string,
  count: number
): { candles: CandlestickData<Time>[]; volumes: HistogramData<Time>[] } {
  // Deterministic seed from symbol string
  let seed = 0;
  for (let i = 0; i < symbol.length; i++) {
    seed = (seed * 31 + symbol.charCodeAt(i)) | 0;
  }
  const rand = () => {
    seed = (seed * 1103515245 + 12345) & 0x7fffffff;
    return seed / 0x7fffffff;
  };

  const now = new Date();
  const basePrice = 5 + rand() * 195; // $5 - $200
  let price = basePrice;

  const candles: CandlestickData<Time>[] = [];
  const volumes: HistogramData<Time>[] = [];

  for (let i = count; i > 0; i--) {
    const date = new Date(now.getTime() - i * 5 * 60 * 1000); // 5-min candles
    const ts = Math.floor(date.getTime() / 1000) as Time;

    const change = (rand() - 0.48) * price * 0.03;
    const open = price;
    price = Math.max(0.5, price + change);
    const close = price;
    const high = Math.max(open, close) + rand() * Math.abs(change) * 0.5;
    const low = Math.min(open, close) - rand() * Math.abs(change) * 0.5;
    const volume = Math.floor(50000 + rand() * 500000);

    candles.push({
      time: ts,
      open: +open.toFixed(2),
      high: +high.toFixed(2),
      low: +low.toFixed(2),
      close: +close.toFixed(2),
    });

    volumes.push({
      time: ts,
      value: volume,
      color: close >= open ? "#22c55e40" : "#ef444440",
    });
  }

  return { candles, volumes };
}

// ---------------------------------------------------------------------------
// Sample catalyst headlines
// ---------------------------------------------------------------------------
function generateCatalystHeadlines(symbol: string) {
  const headlines = [
    { time: "2m ago", text: `${symbol} announces positive Phase 3 trial results` },
    { time: "15m ago", text: `Unusual options activity detected in ${symbol}` },
    { time: "32m ago", text: `${symbol} CEO buys 500K shares on open market` },
    { time: "1h ago", text: `${symbol} receives FDA breakthrough therapy designation` },
    { time: "2h ago", text: `Morgan Stanley upgrades ${symbol} to Overweight` },
    { time: "3h ago", text: `${symbol} beats Q4 earnings estimates by 40%` },
    { time: "5h ago", text: `Short interest in ${symbol} rises to 35% of float` },
  ];
  return headlines;
}

// ---------------------------------------------------------------------------
// Candlestick Chart Component
// ---------------------------------------------------------------------------
function CandlestickChart({ symbol }: { symbol: string }) {
  const containerRef = useRef<HTMLDivElement>(null);
  const chartRef = useRef<IChartApi | null>(null);

  const { candles, volumes } = useMemo(
    () => generateSampleCandles(symbol, 100),
    [symbol]
  );

  useEffect(() => {
    if (!containerRef.current) return;

    const chart = createChart(containerRef.current, {
      width: containerRef.current.clientWidth,
      height: 500,
      layout: {
        background: { type: ColorType.Solid, color: "#0a0e17" },
        textColor: "#94a3b8",
        fontFamily: "'JetBrains Mono', monospace",
        fontSize: 11,
      },
      grid: {
        vertLines: { color: "#1f2937" },
        horzLines: { color: "#1f2937" },
      },
      crosshair: {
        mode: CrosshairMode.Normal,
        vertLine: { color: "#3b82f680", width: 1, style: 2 },
        horzLine: { color: "#3b82f680", width: 1, style: 2 },
      },
      rightPriceScale: {
        borderColor: "#1f2937",
        scaleMargins: { top: 0.1, bottom: 0.25 },
      },
      timeScale: {
        borderColor: "#1f2937",
        timeVisible: true,
        secondsVisible: false,
      },
    });

    chartRef.current = chart;

    const candleSeries = chart.addCandlestickSeries({
      upColor: "#22c55e",
      downColor: "#ef4444",
      borderUpColor: "#22c55e",
      borderDownColor: "#ef4444",
      wickUpColor: "#22c55e80",
      wickDownColor: "#ef444480",
    });

    const volumeSeries = chart.addHistogramSeries({
      priceFormat: { type: "volume" },
      priceScaleId: "",
    });
    volumeSeries.priceScale().applyOptions({
      scaleMargins: { top: 0.8, bottom: 0 },
    });

    candleSeries.setData(candles);
    volumeSeries.setData(volumes);
    chart.timeScale().fitContent();

    const handleResize = () => {
      if (containerRef.current) {
        chart.applyOptions({ width: containerRef.current.clientWidth });
      }
    };
    window.addEventListener("resize", handleResize);

    return () => {
      window.removeEventListener("resize", handleResize);
      chart.remove();
    };
  }, [symbol, candles, volumes]);

  return (
    <div
      ref={containerRef}
      className="w-full overflow-hidden rounded-lg border border-border"
    />
  );
}

// ---------------------------------------------------------------------------
// Main Page
// ---------------------------------------------------------------------------
export default function TickerDetailPage() {
  const params = useParams<{ symbol: string }>();
  const router = useRouter();
  const symbol = (params.symbol ?? "").toUpperCase();

  // Try to find this ticker in the screener store for live data
  const tickers = useScreenerStore((s) => s.tickers);
  const ticker = tickers.find((t) => t.symbol === symbol);

  // Get alerts for this symbol from the alert store
  const allAlerts = useAlertStore((s) => s.alerts);
  const symbolAlerts = allAlerts.filter((a) => a.symbol === symbol);

  // Derive display values (use store data if available, else sample)
  const price = ticker?.price ?? 12.45;
  const changePct = ticker?.change_pct ?? 8.32;
  const rVol = ticker?.relative_volume ?? 6.2;
  const score = ticker?.score ?? 75;
  const volume = ticker?.volume ?? 2_450_000;
  const vwap = ticker?.vwap ?? 11.89;
  const floatShares = ticker?.float_shares ?? 8_500_000;
  const marketCap = ticker?.market_cap ?? 125_000_000;
  const high = price * 1.12;
  const low = price * 0.94;

  const catalysts = generateCatalystHeadlines(symbol);

  return (
    <div className="space-y-6">
      {/* Back button + Header */}
      <div className="flex flex-col gap-4">
        <Button
          variant="ghost"
          size="sm"
          onClick={() => router.back()}
          className="w-fit gap-1.5 text-muted-foreground hover:text-foreground"
        >
          <svg
            className="h-4 w-4"
            fill="none"
            viewBox="0 0 24 24"
            stroke="currentColor"
            strokeWidth={2}
          >
            <path
              strokeLinecap="round"
              strokeLinejoin="round"
              d="M15 19l-7-7 7-7"
            />
          </svg>
          Back to Screener
        </Button>

        <div className="flex flex-wrap items-center gap-4">
          <h1 className="font-mono text-3xl font-bold tracking-wider">
            {symbol}
          </h1>
          <span className="font-mono text-2xl">{formatPrice(price)}</span>
          <span
            className={cn(
              "font-mono text-xl font-semibold",
              changePct >= 0 ? "text-gain" : "text-loss"
            )}
          >
            {formatPct(changePct)}
          </span>
          <Badge
            variant="outline"
            className={cn(
              "text-sm font-medium",
              rVol >= 10
                ? "border-amber-500/20 bg-amber-500/10 text-amber-400"
                : rVol >= 5
                  ? "border-orange-400/20 bg-orange-400/10 text-orange-400"
                  : "border-border"
            )}
          >
            rVol: {formatRvol(rVol)}
          </Badge>
          <Badge
            variant="outline"
            className={cn(
              "text-sm font-medium",
              score >= 80
                ? "border-amber-500/20 bg-amber-500/10 text-amber-400"
                : score >= 60
                  ? "border-blue-500/20 bg-blue-500/10 text-blue-400"
                  : "border-border"
            )}
          >
            Score: {score.toFixed(0)}
          </Badge>
        </div>
      </div>

      {/* Key Stats Row */}
      <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 md:grid-cols-6">
        {[
          { label: "Volume", value: formatNumber(volume) },
          { label: "rVol", value: formatRvol(rVol) },
          { label: "VWAP", value: formatPrice(vwap) },
          { label: "High", value: formatPrice(high) },
          { label: "Low", value: formatPrice(low) },
          { label: "Float", value: formatNumber(floatShares) },
        ].map((stat) => (
          <Card key={stat.label} size="sm" className="border-border bg-card">
            <CardContent className="text-center">
              <p className="text-xs text-muted-foreground">{stat.label}</p>
              <p className="font-mono text-sm font-semibold">{stat.value}</p>
            </CardContent>
          </Card>
        ))}
      </div>

      {/* Market Cap standalone */}
      <div className="flex items-center gap-2 text-sm text-muted-foreground">
        <span>Market Cap:</span>
        <span className="font-mono font-medium text-foreground">
          {formatNumber(marketCap)}
        </span>
      </div>

      <Separator />

      {/* Chart + Catalyst Feed */}
      <div className="grid gap-6 lg:grid-cols-[1fr_350px]">
        {/* Candlestick Chart */}
        <div>
          <h2 className="mb-3 text-sm font-medium uppercase tracking-wide text-muted-foreground">
            Price Chart (5-min)
          </h2>
          <CandlestickChart symbol={symbol} />
        </div>

        {/* Catalyst Feed Panel */}
        <div>
          <h2 className="mb-3 text-sm font-medium uppercase tracking-wide text-muted-foreground">
            Catalyst Feed
          </h2>
          <Card className="border-border bg-card">
            <ScrollArea className="h-[500px]">
              <div className="space-y-1 p-3">
                {/* Real alerts for this symbol */}
                {symbolAlerts.length > 0 && (
                  <>
                    {symbolAlerts.map((alert) => (
                      <div
                        key={alert.id}
                        className="rounded-md border border-border/50 bg-secondary/30 p-3"
                      >
                        <div className="flex items-center justify-between">
                          <Badge
                            variant="outline"
                            className={cn(
                              "text-xs",
                              alert.score >= 80
                                ? "border-amber-500/20 bg-amber-500/10 text-amber-400"
                                : "border-blue-500/20 bg-blue-500/10 text-blue-400"
                            )}
                          >
                            Score: {alert.score}
                          </Badge>
                          <span className="text-xs text-muted-foreground">
                            {new Date(alert.timestamp).toLocaleTimeString()}
                          </span>
                        </div>
                        <p className="mt-1.5 text-sm">
                          {alert.catalyst_headline ?? alert.catalyst_category ?? "Alert"}
                        </p>
                      </div>
                    ))}
                    <Separator className="my-2" />
                  </>
                )}

                {/* Sample catalysts */}
                {catalysts.map((c, i) => (
                  <div
                    key={i}
                    className="rounded-md border border-border/50 bg-secondary/30 p-3"
                  >
                    <div className="flex items-center justify-between">
                      <span className="text-xs text-muted-foreground">
                        {c.time}
                      </span>
                    </div>
                    <p className="mt-1 text-sm">{c.text}</p>
                  </div>
                ))}
              </div>
            </ScrollArea>
          </Card>
        </div>
      </div>
    </div>
  );
}
