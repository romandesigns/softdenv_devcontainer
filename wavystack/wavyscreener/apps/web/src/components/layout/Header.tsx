"use client";

import { Badge } from "@/components/ui/badge";
import { useScreenerStore } from "@/stores/screenerStore";

export function Header() {
  const isConnected = useScreenerStore((s) => s.isConnected);

  return (
    <header className="flex h-14 items-center justify-between border-b border-border bg-card/50 px-4 md:px-6">
      <div className="flex items-center gap-3">
        <h1 className="text-lg font-bold tracking-tight md:hidden">
          WavyScreener
        </h1>
        <Badge
          variant="outline"
          className={
            isConnected
              ? "border-gain/30 bg-gain/10 text-gain"
              : "border-loss/30 bg-loss/10 text-loss"
          }
        >
          <span className="mr-1.5 inline-block h-1.5 w-1.5 animate-pulse rounded-full bg-current" />
          {isConnected ? "LIVE" : "DISCONNECTED"}
        </Badge>
      </div>

      <div className="flex items-center gap-4">
        <MarketClock />
      </div>
    </header>
  );
}

function MarketClock() {
  return (
    <div className="flex items-center gap-2 text-xs text-muted-foreground">
      <span className="font-mono">
        {new Date().toLocaleTimeString("en-US", {
          hour: "2-digit",
          minute: "2-digit",
          timeZone: "America/New_York",
        })}{" "}
        ET
      </span>
    </div>
  );
}
