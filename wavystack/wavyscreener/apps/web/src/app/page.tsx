"use client";

import { useScreenerWebSocket } from "@/hooks/useWebSocket";
import { ScreenerTable } from "@/components/screener/ScreenerTable";
import { FilterBar } from "@/components/screener/FilterBar";

export default function HomePage() {
  useScreenerWebSocket();

  return (
    <div className="space-y-4">
      <FilterBar />
      <ScreenerTable />
    </div>
  );
}
