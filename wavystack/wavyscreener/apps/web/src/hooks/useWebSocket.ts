"use client";

import { useEffect, useRef } from "react";
import { createScreenerSocket, createAlertsSocket } from "@/lib/ws";
import { useScreenerStore } from "@/stores/screenerStore";
import { useAlertStore } from "@/stores/alertStore";
import type { TickerRanking, ScoredAlert } from "@/types";

export function useScreenerWebSocket() {
  const wsRef = useRef<WebSocket | null>(null);
  const setTickers = useScreenerStore((s) => s.setTickers);
  const setConnected = useScreenerStore((s) => s.setConnected);

  useEffect(() => {
    wsRef.current = createScreenerSocket({
      onMessage: (data) => {
        if (Array.isArray(data)) {
          setTickers(data as TickerRanking[]);
        }
      },
      onOpen: () => setConnected(true),
      onClose: () => setConnected(false),
    });

    return () => {
      wsRef.current?.close();
    };
  }, [setTickers, setConnected]);
}

export function useAlertsWebSocket() {
  const wsRef = useRef<WebSocket | null>(null);
  const addAlert = useAlertStore((s) => s.addAlert);

  useEffect(() => {
    wsRef.current = createAlertsSocket({
      onMessage: (data) => {
        if (data && typeof data === "object" && "id" in data) {
          addAlert(data as ScoredAlert);
        }
      },
    });

    return () => {
      wsRef.current?.close();
    };
  }, [addAlert]);
}
