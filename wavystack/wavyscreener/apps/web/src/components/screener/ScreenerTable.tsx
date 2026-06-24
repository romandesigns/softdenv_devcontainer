"use client";

import Link from "next/link";
import { useScreenerStore } from "@/stores/screenerStore";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { cn } from "@/lib/utils";
import { formatNumber, formatPrice, formatPct, formatRvol } from "@/lib/format";

export function ScreenerTable() {
  const getFilteredTickers = useScreenerStore((s) => s.getFilteredTickers);
  const tickers = getFilteredTickers();

  return (
    <div className="mt-4 overflow-hidden rounded-lg border border-border bg-card">
      <div className="overflow-x-auto">
        <Table>
          <TableHeader>
            <TableRow className="border-border hover:bg-transparent">
              <TableHead className="w-[50px] text-xs font-medium uppercase text-muted-foreground">
                #
              </TableHead>
              <TableHead className="text-xs font-medium uppercase text-muted-foreground">
                Symbol
              </TableHead>
              <TableHead className="text-right text-xs font-medium uppercase text-muted-foreground">
                Price
              </TableHead>
              <TableHead className="text-right text-xs font-medium uppercase text-muted-foreground">
                Change %
              </TableHead>
              <TableHead className="text-right text-xs font-medium uppercase text-muted-foreground">
                Volume
              </TableHead>
              <TableHead className="text-right text-xs font-medium uppercase text-muted-foreground">
                rVol
              </TableHead>
              <TableHead className="text-right text-xs font-medium uppercase text-muted-foreground">
                VWAP
              </TableHead>
              <TableHead className="text-right text-xs font-medium uppercase text-muted-foreground">
                Score
              </TableHead>
              <TableHead className="text-xs font-medium uppercase text-muted-foreground">
                Catalyst
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {tickers.length === 0 ? (
              <TableRow>
                <TableCell
                  colSpan={9}
                  className="h-32 text-center text-muted-foreground"
                >
                  <div className="flex flex-col items-center gap-2">
                    <svg
                      className="h-8 w-8 text-muted-foreground/50"
                      fill="none"
                      viewBox="0 0 24 24"
                      stroke="currentColor"
                      strokeWidth={1}
                    >
                      <path
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        d="M13 7h8m0 0v8m0-8l-8 8-4-4-6 6"
                      />
                    </svg>
                    <span>Waiting for market data...</span>
                  </div>
                </TableCell>
              </TableRow>
            ) : (
              tickers.map((ticker, i) => {
                const changePct = ticker.change_pct ?? 0;
                const rvol = ticker.relative_volume ?? 0;

                return (
                  <TableRow
                    key={ticker.symbol}
                    className="border-border/50 cursor-pointer transition-colors hover:bg-secondary/50"
                  >
                    <TableCell className="font-mono text-xs text-muted-foreground">
                      {i + 1}
                    </TableCell>
                    <TableCell className="font-mono font-bold tracking-wide">
                      <Link
                        href={`/ticker/${ticker.symbol}`}
                        className="text-foreground underline-offset-4 hover:underline hover:text-blue-400 transition-colors"
                      >
                        {ticker.symbol}
                      </Link>
                    </TableCell>
                    <TableCell className="text-right font-mono">
                      {formatPrice(ticker.price)}
                    </TableCell>
                    <TableCell
                      className={cn(
                        "text-right font-mono font-medium",
                        changePct >= 0 ? "text-gain" : "text-loss"
                      )}
                    >
                      {formatPct(ticker.change_pct)}
                    </TableCell>
                    <TableCell className="text-right font-mono text-muted-foreground">
                      {formatNumber(ticker.volume)}
                    </TableCell>
                    <TableCell
                      className={cn(
                        "text-right font-mono font-medium",
                        rvol >= 10
                          ? "text-alert-amber"
                          : rvol >= 5
                            ? "text-orange-400"
                            : "text-muted-foreground"
                      )}
                    >
                      {formatRvol(ticker.relative_volume)}
                    </TableCell>
                    <TableCell className="text-right font-mono text-muted-foreground">
                      {formatPrice(ticker.vwap)}
                    </TableCell>
                    <TableCell
                      className={cn(
                        "text-right font-mono font-medium",
                        ticker.score >= 80
                          ? "text-alert-amber font-bold"
                          : ticker.score >= 60
                            ? "text-alert-blue"
                            : "text-muted-foreground"
                      )}
                    >
                      {ticker.score.toFixed(0)}
                    </TableCell>
                    <TableCell className="max-w-[300px] truncate text-sm text-muted-foreground">
                      {ticker.catalyst_headline ?? "—"}
                    </TableCell>
                  </TableRow>
                );
              })
            )}
          </TableBody>
        </Table>
      </div>
    </div>
  );
}
