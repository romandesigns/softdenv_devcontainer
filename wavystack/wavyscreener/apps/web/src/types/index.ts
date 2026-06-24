export interface TickerRanking {
  symbol: string;
  score: number;
  price: number | null;
  change_pct: number | null;
  volume: number | null;
  relative_volume: number | null;
  vwap: number | null;
  catalyst_headline: string | null;
  float_shares: number | null;
  market_cap: number | null;
  sector: string | null;
}

export interface ScoredAlert {
  id: string;
  symbol: string;
  score: number;
  catalyst_category: string | null;
  catalyst_headline: string | null;
  price: number;
  move_pct: number;
  relative_volume: number;
  float_shares: number | null;
  risk_flags: string[];
  alert_type: AlertType;
  timestamp: string;
  channels: string[];
}

export type AlertType =
  | "high_quality_catalyst"
  | "ignition"
  | "pre_momentum_watch"
  | "risk_warning";

export interface WatchlistItem {
  id: string;
  name: string;
  symbols: string[];
  createdAt: string;
}

export interface ScreenerFilters {
  rankKey: string;
  minPrice: number | null;
  maxPrice: number | null;
  minRvol: number | null;
  minScore: number | null;
  minFloat: number | null;
  maxFloat: number | null;
}

export interface UserSettings {
  alerts: {
    minScore: number;
    categories: string[];
    channels: {
      websocket: boolean;
      telegram: boolean;
      discord: boolean;
    };
  };
  filters: {
    minPrice: number;
    maxPrice: number;
    minFloat: number;
    maxFloat: number;
  };
  apiKeys: {
    alpaca: string;
    finnhub: string;
    polygon: string;
    newsapi: string;
  };
}

export interface CandleData {
  time: number;
  open: number;
  high: number;
  low: number;
  close: number;
  volume?: number;
}

export interface ChartBar {
  time: string;
  open: number;
  high: number;
  low: number;
  close: number;
  volume: number;
}
