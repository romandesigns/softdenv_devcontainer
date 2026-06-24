import { create } from "zustand";
import type { UserSettings } from "@/types";

const STORAGE_KEY = "wavyscreener:settings";

const defaultSettings: UserSettings = {
  alerts: {
    minScore: 60,
    categories: [
      "high_quality_catalyst",
      "ignition",
      "pre_momentum_watch",
      "risk_warning",
    ],
    channels: {
      websocket: true,
      telegram: false,
      discord: false,
    },
  },
  filters: {
    minPrice: 1,
    maxPrice: 500,
    minFloat: 0,
    maxFloat: 1000,
  },
  apiKeys: {
    alpaca: "",
    finnhub: "",
    polygon: "",
    newsapi: "",
  },
};

function loadSettings(): UserSettings {
  if (typeof window === "undefined") return defaultSettings;
  try {
    const data = localStorage.getItem(STORAGE_KEY);
    return data ? { ...defaultSettings, ...JSON.parse(data) } : defaultSettings;
  } catch {
    return defaultSettings;
  }
}

function saveSettings(settings: UserSettings) {
  if (typeof window === "undefined") return;
  localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
}

interface SettingsState {
  settings: UserSettings;
  init: () => void;
  updateAlertSettings: (alerts: Partial<UserSettings["alerts"]>) => void;
  updateFilterSettings: (filters: Partial<UserSettings["filters"]>) => void;
  updateApiKey: (key: keyof UserSettings["apiKeys"], value: string) => void;
  toggleAlertCategory: (category: string) => void;
  toggleChannel: (
    channel: keyof UserSettings["alerts"]["channels"]
  ) => void;
}

export const useSettingsStore = create<SettingsState>((set, get) => ({
  settings: defaultSettings,

  init: () => {
    set({ settings: loadSettings() });
  },

  updateAlertSettings: (alerts) => {
    const updated = {
      ...get().settings,
      alerts: { ...get().settings.alerts, ...alerts },
    };
    saveSettings(updated);
    set({ settings: updated });
  },

  updateFilterSettings: (filters) => {
    const updated = {
      ...get().settings,
      filters: { ...get().settings.filters, ...filters },
    };
    saveSettings(updated);
    set({ settings: updated });
  },

  updateApiKey: (key, value) => {
    const updated = {
      ...get().settings,
      apiKeys: { ...get().settings.apiKeys, [key]: value },
    };
    saveSettings(updated);
    set({ settings: updated });
  },

  toggleAlertCategory: (category: string) => {
    const current = get().settings.alerts.categories;
    const categories = current.includes(category)
      ? current.filter((c) => c !== category)
      : [...current, category];
    const updated = {
      ...get().settings,
      alerts: { ...get().settings.alerts, categories },
    };
    saveSettings(updated);
    set({ settings: updated });
  },

  toggleChannel: (channel) => {
    const current = get().settings.alerts.channels[channel];
    const updated = {
      ...get().settings,
      alerts: {
        ...get().settings.alerts,
        channels: { ...get().settings.alerts.channels, [channel]: !current },
      },
    };
    saveSettings(updated);
    set({ settings: updated });
  },
}));
