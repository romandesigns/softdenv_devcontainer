"use client";

import { useEffect, useRef, useCallback } from "react";
import type { ScoredAlert } from "@/types";

// ---------------------------------------------------------------------------
// Browser Notification permission
// ---------------------------------------------------------------------------
export function useNotificationPermission() {
  useEffect(() => {
    if (typeof window === "undefined") return;
    if (!("Notification" in window)) return;
    if (Notification.permission === "default") {
      Notification.requestPermission();
    }
  }, []);
}

// ---------------------------------------------------------------------------
// Web Audio beep generator
// ---------------------------------------------------------------------------
function playBeep(bullish: boolean) {
  try {
    const ctx = new AudioContext();
    const now = ctx.currentTime;

    const osc1 = ctx.createOscillator();
    const osc2 = ctx.createOscillator();
    const gain = ctx.createGain();

    osc1.type = "sine";
    osc2.type = "sine";

    if (bullish) {
      // Two ascending tones
      osc1.frequency.setValueAtTime(520, now);
      osc2.frequency.setValueAtTime(780, now + 0.12);
    } else {
      // Two descending tones
      osc1.frequency.setValueAtTime(780, now);
      osc2.frequency.setValueAtTime(520, now + 0.12);
    }

    gain.gain.setValueAtTime(0.15, now);
    gain.gain.exponentialRampToValueAtTime(0.001, now + 0.35);

    osc1.connect(gain);
    osc2.connect(gain);
    gain.connect(ctx.destination);

    osc1.start(now);
    osc1.stop(now + 0.12);
    osc2.start(now + 0.12);
    osc2.stop(now + 0.35);

    // Cleanup
    setTimeout(() => ctx.close(), 500);
  } catch {
    // Audio not available
  }
}

// ---------------------------------------------------------------------------
// notify() — show browser notification + play beep
// ---------------------------------------------------------------------------
export function notify(alert: ScoredAlert) {
  // Only fire for high-score alerts
  if (alert.score < 70) return;

  const bullish = alert.alert_type !== "risk_warning";

  // Browser notification
  if (
    typeof window !== "undefined" &&
    "Notification" in window &&
    Notification.permission === "granted"
  ) {
    const title = `${alert.symbol} — Score ${alert.score}`;
    const body =
      alert.catalyst_headline ??
      `${alert.alert_type.replace(/_/g, " ")} | ${alert.move_pct >= 0 ? "+" : ""}${alert.move_pct.toFixed(1)}%`;

    new Notification(title, {
      body,
      icon: "/icon-192.png",
      tag: alert.id, // prevent duplicates
    });
  }

  // Audio beep
  playBeep(bullish);
}

// ---------------------------------------------------------------------------
// Hook: returns a stable notify callback
// ---------------------------------------------------------------------------
export function useNotify() {
  const notifiedRef = useRef<Set<string>>(new Set());

  const notifyOnce = useCallback((alert: ScoredAlert) => {
    if (notifiedRef.current.has(alert.id)) return;
    notifiedRef.current.add(alert.id);
    // Cap the set size to prevent memory leaks
    if (notifiedRef.current.size > 500) {
      const entries = Array.from(notifiedRef.current);
      notifiedRef.current = new Set(entries.slice(-250));
    }
    notify(alert);
  }, []);

  return notifyOnce;
}
