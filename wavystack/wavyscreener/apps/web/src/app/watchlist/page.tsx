"use client";

import { useEffect, useState } from "react";
import { useWatchlistStore } from "@/stores/watchlistStore";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Badge } from "@/components/ui/badge";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";
import { Label } from "@/components/ui/label";
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { Separator } from "@/components/ui/separator";

export default function WatchlistPage() {
  const {
    watchlists,
    activeListId,
    init,
    createWatchlist,
    deleteWatchlist,
    setActiveList,
    addSymbol,
    removeSymbol,
  } = useWatchlistStore();

  const [newListName, setNewListName] = useState("");
  const [newSymbol, setNewSymbol] = useState("");
  const [dialogOpen, setDialogOpen] = useState(false);

  useEffect(() => {
    init();
  }, [init]);

  const activeList = watchlists.find((w) => w.id === activeListId);

  const handleCreateList = () => {
    if (!newListName.trim()) return;
    createWatchlist(newListName.trim());
    setNewListName("");
    setDialogOpen(false);
  };

  const handleAddSymbol = () => {
    if (!activeListId || !newSymbol.trim()) return;
    addSymbol(activeListId, newSymbol.trim());
    setNewSymbol("");
  };

  return (
    <div className="space-y-4">
      <div className="flex flex-col gap-4 md:flex-row md:items-center md:justify-between">
        <div className="flex items-center gap-3">
          <h2 className="text-lg font-semibold tracking-tight">Watchlists</h2>
          <Badge variant="secondary" className="font-mono text-xs">
            {watchlists.length} lists
          </Badge>
        </div>

        <Dialog open={dialogOpen} onOpenChange={setDialogOpen}>
          <DialogTrigger
            render={<Button size="sm" variant="outline" />}
          >
            <svg
              className="mr-1.5 h-4 w-4"
              fill="none"
              viewBox="0 0 24 24"
              stroke="currentColor"
              strokeWidth={2}
            >
              <path
                strokeLinecap="round"
                strokeLinejoin="round"
                d="M12 4.5v15m7.5-7.5h-15"
              />
            </svg>
            New Watchlist
          </DialogTrigger>
          <DialogContent className="bg-card">
            <DialogHeader>
              <DialogTitle>Create Watchlist</DialogTitle>
            </DialogHeader>
            <div className="space-y-4 py-4">
              <div className="space-y-2">
                <Label>Name</Label>
                <Input
                  placeholder="e.g. Small Caps, Momentum Picks"
                  value={newListName}
                  onChange={(e) => setNewListName(e.target.value)}
                  onKeyDown={(e) => e.key === "Enter" && handleCreateList()}
                  className="bg-background"
                />
              </div>
              <Button onClick={handleCreateList} className="w-full">
                Create
              </Button>
            </div>
          </DialogContent>
        </Dialog>
      </div>

      {watchlists.length > 0 && (
        <Tabs
          value={activeListId ?? undefined}
          onValueChange={setActiveList}
        >
          <TabsList className="bg-card">
            {watchlists.map((wl) => (
              <TabsTrigger key={wl.id} value={wl.id} className="text-xs">
                {wl.name}{" "}
                <Badge
                  variant="secondary"
                  className="ml-1.5 h-5 px-1.5 text-xs"
                >
                  {wl.symbols.length}
                </Badge>
              </TabsTrigger>
            ))}
          </TabsList>
        </Tabs>
      )}

      {activeList ? (
        <Card className="border-border bg-card">
          <CardHeader className="pb-3">
            <div className="flex items-center justify-between">
              <CardTitle className="text-base">{activeList.name}</CardTitle>
              <Button
                variant="ghost"
                size="sm"
                className="text-xs text-destructive hover:text-destructive"
                onClick={() => deleteWatchlist(activeList.id)}
              >
                Delete List
              </Button>
            </div>
          </CardHeader>
          <Separator />
          <CardContent className="pt-4">
            {/* Add Symbol */}
            <div className="mb-4 flex gap-2">
              <Input
                placeholder="Enter symbol (e.g. AAPL)"
                value={newSymbol}
                onChange={(e) => setNewSymbol(e.target.value.toUpperCase())}
                onKeyDown={(e) => e.key === "Enter" && handleAddSymbol()}
                className="max-w-xs bg-background font-mono"
              />
              <Button size="default" onClick={handleAddSymbol}>
                Add
              </Button>
            </div>

            {/* Symbols Table */}
            {activeList.symbols.length === 0 ? (
              <div className="flex h-32 items-center justify-center text-sm text-muted-foreground">
                No symbols yet. Add one above.
              </div>
            ) : (
              <div className="overflow-hidden rounded-lg border border-border">
                <Table>
                  <TableHeader>
                    <TableRow className="border-border hover:bg-transparent">
                      <TableHead className="text-xs font-medium uppercase text-muted-foreground">
                        Symbol
                      </TableHead>
                      <TableHead className="text-right text-xs font-medium uppercase text-muted-foreground">
                        Price
                      </TableHead>
                      <TableHead className="text-right text-xs font-medium uppercase text-muted-foreground">
                        Change %
                      </TableHead>
                      <TableHead className="text-right text-xs font-medium uppercase text-muted-foreground">
                        Volume
                      </TableHead>
                      <TableHead className="w-[60px]" />
                    </TableRow>
                  </TableHeader>
                  <TableBody>
                    {activeList.symbols.map((symbol) => (
                      <TableRow
                        key={symbol}
                        className="border-border/50 hover:bg-secondary/50"
                      >
                        <TableCell className="font-mono font-bold">
                          {symbol}
                        </TableCell>
                        <TableCell className="text-right font-mono text-muted-foreground">
                          —
                        </TableCell>
                        <TableCell className="text-right font-mono text-muted-foreground">
                          —
                        </TableCell>
                        <TableCell className="text-right font-mono text-muted-foreground">
                          —
                        </TableCell>
                        <TableCell className="text-right">
                          <Button
                            variant="ghost"
                            size="sm"
                            className="h-7 w-7 p-0 text-muted-foreground hover:text-destructive"
                            onClick={() =>
                              removeSymbol(activeList.id, symbol)
                            }
                          >
                            <svg
                              className="h-4 w-4"
                              fill="none"
                              viewBox="0 0 24 24"
                              stroke="currentColor"
                              strokeWidth={2}
                            >
                              <path
                                strokeLinecap="round"
                                strokeLinejoin="round"
                                d="M6 18L18 6M6 6l12 12"
                              />
                            </svg>
                          </Button>
                        </TableCell>
                      </TableRow>
                    ))}
                  </TableBody>
                </Table>
              </div>
            )}
          </CardContent>
        </Card>
      ) : (
        <Card className="border-border bg-card">
          <CardContent className="flex h-48 flex-col items-center justify-center gap-2 text-muted-foreground">
            <svg
              className="h-8 w-8 text-muted-foreground/50"
              fill="none"
              viewBox="0 0 24 24"
              stroke="currentColor"
              strokeWidth={1}
            >
              <path
                strokeLinecap="round"
                strokeLinejoin="round"
                d="M11.48 3.499a.562.562 0 011.04 0l2.125 5.111a.563.563 0 00.475.345l5.518.442c.499.04.701.663.321.988l-4.204 3.602a.563.563 0 00-.182.557l1.285 5.385a.562.562 0 01-.84.61l-4.725-2.885a.563.563 0 00-.586 0L6.982 20.54a.562.562 0 01-.84-.61l1.285-5.386a.562.562 0 00-.182-.557l-4.204-3.602a.563.563 0 01.321-.988l5.518-.442a.563.563 0 00.475-.345L11.48 3.5z"
              />
            </svg>
            <span>
              Create a watchlist to start tracking symbols.
            </span>
          </CardContent>
        </Card>
      )}
    </div>
  );
}
