import { create } from "zustand";
import type { WatchlistItem } from "@/types";

const STORAGE_KEY = "wavyscreener:watchlists";

function loadWatchlists(): WatchlistItem[] {
  if (typeof window === "undefined") return [];
  try {
    const data = localStorage.getItem(STORAGE_KEY);
    return data ? JSON.parse(data) : [];
  } catch {
    return [];
  }
}

function saveWatchlists(watchlists: WatchlistItem[]) {
  if (typeof window === "undefined") return;
  localStorage.setItem(STORAGE_KEY, JSON.stringify(watchlists));
}

interface WatchlistState {
  watchlists: WatchlistItem[];
  activeListId: string | null;
  init: () => void;
  createWatchlist: (name: string) => void;
  deleteWatchlist: (id: string) => void;
  setActiveList: (id: string | null) => void;
  addSymbol: (listId: string, symbol: string) => void;
  removeSymbol: (listId: string, symbol: string) => void;
}

export const useWatchlistStore = create<WatchlistState>((set, get) => ({
  watchlists: [],
  activeListId: null,

  init: () => {
    const watchlists = loadWatchlists();
    set({
      watchlists,
      activeListId: watchlists.length > 0 ? watchlists[0].id : null,
    });
  },

  createWatchlist: (name: string) => {
    const newList: WatchlistItem = {
      id: crypto.randomUUID(),
      name,
      symbols: [],
      createdAt: new Date().toISOString(),
    };
    const updated = [...get().watchlists, newList];
    saveWatchlists(updated);
    set({ watchlists: updated, activeListId: newList.id });
  },

  deleteWatchlist: (id: string) => {
    const updated = get().watchlists.filter((w) => w.id !== id);
    saveWatchlists(updated);
    set({
      watchlists: updated,
      activeListId:
        get().activeListId === id
          ? updated.length > 0
            ? updated[0].id
            : null
          : get().activeListId,
    });
  },

  setActiveList: (id: string | null) => {
    set({ activeListId: id });
  },

  addSymbol: (listId: string, symbol: string) => {
    const upper = symbol.toUpperCase().trim();
    if (!upper) return;
    const updated = get().watchlists.map((w) =>
      w.id === listId && !w.symbols.includes(upper)
        ? { ...w, symbols: [...w.symbols, upper] }
        : w
    );
    saveWatchlists(updated);
    set({ watchlists: updated });
  },

  removeSymbol: (listId: string, symbol: string) => {
    const updated = get().watchlists.map((w) =>
      w.id === listId
        ? { ...w, symbols: w.symbols.filter((s) => s !== symbol) }
        : w
    );
    saveWatchlists(updated);
    set({ watchlists: updated });
  },
}));
