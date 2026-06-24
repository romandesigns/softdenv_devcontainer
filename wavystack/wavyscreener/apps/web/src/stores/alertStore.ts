import { create } from "zustand";
import type { ScoredAlert } from "@/types";

interface AlertState {
  alerts: ScoredAlert[];
  filter: string | null;
  addAlert: (alert: ScoredAlert) => void;
  setAlerts: (alerts: ScoredAlert[]) => void;
  setFilter: (filter: string | null) => void;
  getFilteredAlerts: () => ScoredAlert[];
}

export const useAlertStore = create<AlertState>((set, get) => ({
  alerts: [],
  filter: null,
  addAlert: (alert) =>
    set((state) => ({
      alerts: [alert, ...state.alerts].slice(0, 200),
    })),
  setAlerts: (alerts) => set({ alerts }),
  setFilter: (filter) => set({ filter }),
  getFilteredAlerts: () => {
    const { alerts, filter } = get();
    if (!filter) return alerts;
    return alerts.filter((a) => a.alert_type === filter);
  },
}));
