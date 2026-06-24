"use client";

import { useScreenerStore } from "@/stores/screenerStore";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Badge } from "@/components/ui/badge";

const rankOptions = [
  { value: "rank:volume_acceleration", label: "Relative Volume" },
  { value: "rank:catalyst_quality", label: "Catalyst Score" },
  { value: "rank:premarket_momentum", label: "Premarket Momentum" },
  { value: "rank:price_action", label: "Price Action" },
  { value: "rank:composite", label: "Composite Score" },
];

export function FilterBar() {
  const { filters, setFilters, tickers } = useScreenerStore();

  return (
    <div className="flex flex-col gap-4 md:flex-row md:items-end md:justify-between">
      <div className="flex items-center gap-3">
        <h2 className="text-lg font-semibold tracking-tight">
          Momentum Scanner
        </h2>
        <Badge variant="secondary" className="font-mono text-xs">
          {tickers.length} tickers
        </Badge>
      </div>

      <div className="flex flex-wrap items-end gap-3">
        <div className="space-y-1">
          <Label className="text-xs text-muted-foreground">Ranking</Label>
          <Select
            value={filters.rankKey}
            onValueChange={(value) => { if (value) setFilters({ rankKey: value }); }}
          >
            <SelectTrigger className="h-8 w-[180px] bg-card text-sm">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {rankOptions.map((opt) => (
                <SelectItem key={opt.value} value={opt.value}>
                  {opt.label}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>

        <div className="space-y-1">
          <Label className="text-xs text-muted-foreground">Min Price</Label>
          <Input
            type="number"
            placeholder="0.00"
            className="h-8 w-[90px] bg-card font-mono text-sm"
            value={filters.minPrice ?? ""}
            onChange={(e) =>
              setFilters({
                minPrice: e.target.value ? Number(e.target.value) : null,
              })
            }
          />
        </div>

        <div className="space-y-1">
          <Label className="text-xs text-muted-foreground">Max Price</Label>
          <Input
            type="number"
            placeholder="999"
            className="h-8 w-[90px] bg-card font-mono text-sm"
            value={filters.maxPrice ?? ""}
            onChange={(e) =>
              setFilters({
                maxPrice: e.target.value ? Number(e.target.value) : null,
              })
            }
          />
        </div>

        <div className="space-y-1">
          <Label className="text-xs text-muted-foreground">Min rVol</Label>
          <Input
            type="number"
            placeholder="1.0"
            step="0.1"
            className="h-8 w-[80px] bg-card font-mono text-sm"
            value={filters.minRvol ?? ""}
            onChange={(e) =>
              setFilters({
                minRvol: e.target.value ? Number(e.target.value) : null,
              })
            }
          />
        </div>
      </div>
    </div>
  );
}
