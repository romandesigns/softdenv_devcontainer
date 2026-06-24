"use client";

import { useEffect, useRef } from "react";
import { toast } from "sonner";
import { createAlertsSocket } from "@/lib/ws";
import { useAlertStore } from "@/stores/alertStore";
import {
  useNotificationPermission,
  useNotify,
} from "@/hooks/useNotifications";
import type { ScoredAlert } from "@/types";
import { cn } from "@/lib/utils";

const alertTypeLabels: Record<string, string> = {
  high_quality_catalyst: "Catalyst",
  ignition: "Ignition",
  pre_momentum_watch: "Pre-Momentum",
  risk_warning: "Risk Warning",
};

export function NotificationProvider() {
  useNotificationPermission();
  const notifyOnce = useNotify();
  const addAlert = useAlertStore((s) => s.addAlert);
  const wsRef = useRef<WebSocket | null>(null);

  useEffect(() => {
    wsRef.current = createAlertsSocket({
      onMessage: (data) => {
        if (data && typeof data === "object" && "id" in data) {
          const alert = data as ScoredAlert;
          addAlert(alert);

          // Push notification + audio for high-score alerts
          if (alert.score >= 70) {
            notifyOnce(alert);

            // Sonner toast
            const label = alertTypeLabels[alert.alert_type] ?? alert.alert_type;
            const pctStr =
              (alert.move_pct >= 0 ? "+" : "") +
              alert.move_pct.toFixed(1) +
              "%";

            toast(
              `${alert.symbol} — ${label}`,
              {
                description: `Score ${alert.score} | ${pctStr} | rVol ${alert.relative_volume.toFixed(1)}x${alert.catalyst_headline ? " | " + alert.catalyst_headline : ""}`,
                duration: 8000,
                className: cn(
                  alert.alert_type === "risk_warning"
                    ? "border-red-500/30"
                    : "border-amber-500/30"
                ),
              }
            );
          }
        }
      },
    });

    return () => {
      wsRef.current?.close();
    };
  }, [addAlert, notifyOnce]);

  return null;
}
