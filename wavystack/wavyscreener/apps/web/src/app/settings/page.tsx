"use client";

import { useEffect, useState } from "react";
import { useSettingsStore } from "@/stores/settingsStore";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { Separator } from "@/components/ui/separator";
import type { UserSettings } from "@/types";

const alertCategories = [
  {
    value: "high_quality_catalyst",
    label: "High Quality Catalyst",
    color: "border-amber-500/20 bg-amber-500/10 text-amber-400",
  },
  {
    value: "ignition",
    label: "Ignition",
    color: "border-blue-500/20 bg-blue-500/10 text-blue-400",
  },
  {
    value: "pre_momentum_watch",
    label: "Pre-Momentum Watch",
    color: "border-purple-500/20 bg-purple-500/10 text-purple-400",
  },
  {
    value: "risk_warning",
    label: "Risk Warning",
    color: "border-red-500/20 bg-red-500/10 text-red-400",
  },
];

const apiKeyFields: {
  key: keyof UserSettings["apiKeys"];
  label: string;
  placeholder: string;
}[] = [
  { key: "alpaca", label: "Alpaca API Key", placeholder: "AK..." },
  { key: "finnhub", label: "Finnhub API Key", placeholder: "c..." },
  { key: "polygon", label: "Polygon API Key", placeholder: "..." },
  { key: "newsapi", label: "NewsAPI Key", placeholder: "..." },
];

export default function SettingsPage() {
  const {
    settings,
    init,
    updateAlertSettings,
    updateFilterSettings,
    updateApiKey,
    toggleAlertCategory,
    toggleChannel,
  } = useSettingsStore();

  const [showKeys, setShowKeys] = useState<Record<string, boolean>>({});

  useEffect(() => {
    init();
  }, [init]);

  return (
    <div className="mx-auto max-w-3xl space-y-6">
      <h2 className="text-lg font-semibold tracking-tight">Settings</h2>

      {/* Alert Preferences */}
      <Card className="border-border bg-card">
        <CardHeader>
          <CardTitle className="text-base">Alert Preferences</CardTitle>
          <CardDescription>
            Configure when and how you receive alerts
          </CardDescription>
        </CardHeader>
        <Separator />
        <CardContent className="space-y-6 pt-6">
          {/* Min Score */}
          <div className="space-y-2">
            <Label>Minimum Score</Label>
            <div className="flex items-center gap-4">
              <Input
                type="number"
                min={0}
                max={100}
                value={settings.alerts.minScore}
                onChange={(e) =>
                  updateAlertSettings({ minScore: Number(e.target.value) })
                }
                className="w-24 bg-background font-mono"
              />
              <input
                type="range"
                min={0}
                max={100}
                value={settings.alerts.minScore}
                onChange={(e) =>
                  updateAlertSettings({ minScore: Number(e.target.value) })
                }
                className="flex-1"
              />
              <span className="w-12 text-right font-mono text-sm text-muted-foreground">
                {settings.alerts.minScore}
              </span>
            </div>
          </div>

          {/* Categories */}
          <div className="space-y-3">
            <Label>Alert Categories</Label>
            <div className="flex flex-wrap gap-2">
              {alertCategories.map((cat) => {
                const isActive = settings.alerts.categories.includes(cat.value);
                return (
                  <Badge
                    key={cat.value}
                    variant="outline"
                    className={`cursor-pointer transition-opacity ${isActive ? cat.color : "opacity-40"}`}
                    onClick={() => toggleAlertCategory(cat.value)}
                  >
                    {isActive ? "+" : "-"} {cat.label}
                  </Badge>
                );
              })}
            </div>
          </div>

          {/* Channels */}
          <div className="space-y-3">
            <Label>Notification Channels</Label>
            <div className="space-y-3">
              <div className="flex items-center justify-between rounded-lg border border-border bg-background p-3">
                <div>
                  <p className="text-sm font-medium">WebSocket (In-App)</p>
                  <p className="text-xs text-muted-foreground">
                    Real-time alerts in the browser
                  </p>
                </div>
                <Switch
                  checked={settings.alerts.channels.websocket}
                  onCheckedChange={() => toggleChannel("websocket")}
                />
              </div>
              <div className="flex items-center justify-between rounded-lg border border-border bg-background p-3">
                <div>
                  <p className="text-sm font-medium">Telegram</p>
                  <p className="text-xs text-muted-foreground">
                    Push alerts via Telegram bot
                  </p>
                </div>
                <Switch
                  checked={settings.alerts.channels.telegram}
                  onCheckedChange={() => toggleChannel("telegram")}
                />
              </div>
              <div className="flex items-center justify-between rounded-lg border border-border bg-background p-3">
                <div>
                  <p className="text-sm font-medium">Discord</p>
                  <p className="text-xs text-muted-foreground">
                    Push alerts to a Discord channel
                  </p>
                </div>
                <Switch
                  checked={settings.alerts.channels.discord}
                  onCheckedChange={() => toggleChannel("discord")}
                />
              </div>
            </div>
          </div>
        </CardContent>
      </Card>

      {/* Filter Defaults */}
      <Card className="border-border bg-card">
        <CardHeader>
          <CardTitle className="text-base">Filter Defaults</CardTitle>
          <CardDescription>
            Default filters applied to the screener
          </CardDescription>
        </CardHeader>
        <Separator />
        <CardContent className="pt-6">
          <div className="grid grid-cols-2 gap-4 md:grid-cols-4">
            <div className="space-y-2">
              <Label className="text-xs">Min Price ($)</Label>
              <Input
                type="number"
                value={settings.filters.minPrice}
                onChange={(e) =>
                  updateFilterSettings({ minPrice: Number(e.target.value) })
                }
                className="bg-background font-mono"
              />
            </div>
            <div className="space-y-2">
              <Label className="text-xs">Max Price ($)</Label>
              <Input
                type="number"
                value={settings.filters.maxPrice}
                onChange={(e) =>
                  updateFilterSettings({ maxPrice: Number(e.target.value) })
                }
                className="bg-background font-mono"
              />
            </div>
            <div className="space-y-2">
              <Label className="text-xs">Min Float (M)</Label>
              <Input
                type="number"
                value={settings.filters.minFloat}
                onChange={(e) =>
                  updateFilterSettings({ minFloat: Number(e.target.value) })
                }
                className="bg-background font-mono"
              />
            </div>
            <div className="space-y-2">
              <Label className="text-xs">Max Float (M)</Label>
              <Input
                type="number"
                value={settings.filters.maxFloat}
                onChange={(e) =>
                  updateFilterSettings({ maxFloat: Number(e.target.value) })
                }
                className="bg-background font-mono"
              />
            </div>
          </div>
        </CardContent>
      </Card>

      {/* API Keys */}
      <Card className="border-border bg-card">
        <CardHeader>
          <CardTitle className="text-base">API Keys</CardTitle>
          <CardDescription>
            Configure API keys for data providers. Keys are stored locally.
          </CardDescription>
        </CardHeader>
        <Separator />
        <CardContent className="space-y-4 pt-6">
          {apiKeyFields.map((field) => (
            <div key={field.key} className="space-y-2">
              <Label className="text-xs">{field.label}</Label>
              <div className="flex gap-2">
                <Input
                  type={showKeys[field.key] ? "text" : "password"}
                  placeholder={field.placeholder}
                  value={settings.apiKeys[field.key]}
                  onChange={(e) => updateApiKey(field.key, e.target.value)}
                  className="bg-background font-mono"
                />
                <Button
                  variant="outline"
                  size="default"
                  onClick={() =>
                    setShowKeys((prev) => ({
                      ...prev,
                      [field.key]: !prev[field.key],
                    }))
                  }
                  className="shrink-0"
                >
                  {showKeys[field.key] ? "Hide" : "Show"}
                </Button>
              </div>
            </div>
          ))}
        </CardContent>
      </Card>
    </div>
  );
}
