import { create } from "zustand";
import type { TickerRanking, ScreenerFilters } from "@/types";

interface ScreenerState {
  tickers: TickerRanking[];
  isConnected: boolean;
  filters: ScreenerFilters;
  setTickers: (tickers: TickerRanking[]) => void;
  setConnected: (connected: boolean) => void;
  setFilters: (filters: Partial<ScreenerFilters>) => void;
  getFilteredTickers: () => TickerRanking[];
}

const defaultFilters: ScreenerFilters = {
  rankKey: "rank:volume_acceleration",
  minPrice: null,
  maxPrice: null,
  minRvol: null,
  minScore: null,
  minFloat: null,
  maxFloat: null,
};

export const useScreenerStore = create<ScreenerState>((set, get) => ({
  tickers: [],
  isConnected: false,
  filters: defaultFilters,
  setTickers: (tickers) => set({ tickers }),
  setConnected: (connected) => set({ isConnected: connected }),
  setFilters: (filters) =>
    set((state) => ({
      filters: { ...state.filters, ...filters },
    })),
  getFilteredTickers: () => {
    const { tickers, filters } = get();
    return tickers.filter((t) => {
      if (filters.minPrice !== null && (t.price ?? 0) < filters.minPrice)
        return false;
      if (filters.maxPrice !== null && (t.price ?? 0) > filters.maxPrice)
        return false;
      if (
        filters.minRvol !== null &&
        (t.relative_volume ?? 0) < filters.minRvol
      )
        return false;
      if (filters.minScore !== null && t.score < filters.minScore) return false;
      return true;
    });
  },
}));
