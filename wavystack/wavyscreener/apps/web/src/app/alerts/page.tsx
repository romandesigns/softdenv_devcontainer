"use client";

import { useEffect, useRef } from "react";
import Link from "next/link";
import { useAlertsWebSocket } from "@/hooks/useWebSocket";
import { useAlertStore } from "@/stores/alertStore";
import { Card, CardContent, CardHeader } from "@/components/ui/card";
import { Badge } from "@/components/ui/badge";
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { ScrollArea } from "@/components/ui/scroll-area";
import { cn } from "@/lib/utils";
import { formatPct, formatRvol, formatRelativeTime } from "@/lib/format";
import type { AlertType } from "@/types";

const alertTypeConfig: Record<
  AlertType,
  { label: string; borderColor: string; badgeClass: string }
> = {
  high_quality_catalyst: {
    label: "Catalyst",
    borderColor: "border-l-amber-500",
    badgeClass: "bg-amber-500/10 text-amber-400 border-amber-500/20",
  },
  ignition: {
    label: "Ignition",
    borderColor: "border-l-blue-500",
    badgeClass: "bg-blue-500/10 text-blue-400 border-blue-500/20",
  },
  pre_momentum_watch: {
    label: "Pre-Momentum",
    borderColor: "border-l-purple-500",
    badgeClass: "bg-purple-500/10 text-purple-400 border-purple-500/20",
  },
  risk_warning: {
    label: "Risk Warning",
    borderColor: "border-l-red-500",
    badgeClass: "bg-red-500/10 text-red-400 border-red-500/20",
  },
};

export default function AlertsPage() {
  useAlertsWebSocket();
  const { filter, setFilter, getFilteredAlerts } = useAlertStore();
  const alerts = getFilteredAlerts();
  const feedTopRef = useRef<HTMLDivElement>(null);

  // Auto-scroll to top when new alerts arrive (newest first)
  const alertCountRef = useRef(alerts.length);
  useEffect(() => {
    if (alerts.length > alertCountRef.current) {
      feedTopRef.current?.scrollIntoView({ behavior: "smooth" });
    }
    alertCountRef.current = alerts.length;
  }, [alerts.length]);

  return (
    <div className="space-y-4">
      <div className="flex flex-col gap-4 md:flex-row md:items-center md:justify-between">
        <div className="flex items-center gap-3">
          <h2 className="text-lg font-semibold tracking-tight">Alert Feed</h2>
          <Badge variant="secondary" className="font-mono text-xs">
            {alerts.length} alerts
          </Badge>
        </div>

        <Tabs
          value={filter ?? "all"}
          onValueChange={(v) => setFilter(v === "all" ? null : v)}
        >
          <TabsList className="bg-card">
            <TabsTrigger value="all" className="text-xs">
              All
            </TabsTrigger>
            <TabsTrigger value="high_quality_catalyst" className="text-xs">
              Catalyst
            </TabsTrigger>
            <TabsTrigger value="ignition" className="text-xs">
              Ignition
            </TabsTrigger>
            <TabsTrigger value="pre_momentum_watch" className="text-xs">
              Pre-Momentum
            </TabsTrigger>
            <TabsTrigger value="risk_warning" className="text-xs">
              Risk
            </TabsTrigger>
          </TabsList>
        </Tabs>
      </div>

      <ScrollArea className="h-[calc(100vh-12rem)]">
        <div className="space-y-3 pr-4">
          <div ref={feedTopRef} />
          {alerts.length === 0 ? (
            <Card className="border-border bg-card">
              <CardContent className="flex h-48 flex-col items-center justify-center gap-2 text-muted-foreground">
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
                    d="M14.857 17.082a23.848 23.848 0 005.454-1.31A8.967 8.967 0 0118 9.75v-.7V9A6 6 0 006 9v.75a8.967 8.967 0 01-2.312 6.022c1.733.64 3.56 1.085 5.455 1.31m5.714 0a24.255 24.255 0 01-5.714 0m5.714 0a3 3 0 11-5.714 0"
                  />
                </svg>
                <span>Waiting for alerts...</span>
              </CardContent>
            </Card>
          ) : (
            alerts.map((alert) => {
              const config = alertTypeConfig[alert.alert_type];
              return (
                <Card
                  key={alert.id}
                  className={cn(
                    "border-border bg-card border-l-4",
                    config.borderColor
                  )}
                >
                  <CardHeader className="pb-2">
                    <div className="flex items-start justify-between">
                      <div className="flex items-center gap-2">
                        <Link
                          href={`/ticker/${alert.symbol}`}
                          className="font-mono text-lg font-bold text-foreground underline-offset-4 hover:underline hover:text-blue-400 transition-colors"
                        >
                          {alert.symbol}
                        </Link>
                        <Badge
                          variant="outline"
                          className={cn(
                            "text-xs font-medium",
                            alert.score >= 80
                              ? "border-amber-500/20 bg-amber-500/10 text-amber-400"
                              : alert.score >= 60
                                ? "border-blue-500/20 bg-blue-500/10 text-blue-400"
                                : "border-border"
                          )}
                        >
                          Score: {alert.score}
                        </Badge>
                        <Badge
                          variant="outline"
                          className={cn("text-xs", config.badgeClass)}
                        >
                          {config.label}
                        </Badge>
                      </div>
                      <span className="text-xs text-muted-foreground">
                        {formatRelativeTime(alert.timestamp)}
                      </span>
                    </div>
                  </CardHeader>
                  <CardContent className="space-y-2">
                    <div className="flex flex-wrap items-center gap-4 text-sm">
                      <span className="font-mono">
                        ${alert.price.toFixed(2)}
                      </span>
                      <span
                        className={cn(
                          "font-mono font-medium",
                          alert.move_pct >= 0 ? "text-gain" : "text-loss"
                        )}
                      >
                        {formatPct(alert.move_pct)}
                      </span>
                      <span
                        className={cn(
                          "font-mono",
                          alert.relative_volume >= 10
                            ? "text-alert-amber"
                            : "text-muted-foreground"
                        )}
                      >
                        rVol: {formatRvol(alert.relative_volume)}
                      </span>
                    </div>

                    {alert.catalyst_headline && (
                      <p className="text-sm text-muted-foreground">
                        {alert.catalyst_headline}
                      </p>
                    )}

                    {alert.risk_flags.length > 0 && (
                      <div className="flex flex-wrap gap-1.5">
                        {alert.risk_flags.map((flag) => (
                          <Badge
                            key={flag}
                            variant="outline"
                            className="border-red-500/20 bg-red-500/5 text-xs text-red-400"
                          >
                            {flag}
                          </Badge>
                        ))}
                      </div>
                    )}
                  </CardContent>
                </Card>
              );
            })
          )}
        </div>
      </ScrollArea>
    </div>
  );
}
