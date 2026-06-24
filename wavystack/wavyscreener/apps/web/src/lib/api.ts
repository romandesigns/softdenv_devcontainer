const API_BASE = process.env.NEXT_PUBLIC_API_URL || "";

export async function fetchRankings(
  rankKey: string = "rank:volume_acceleration",
  limit: number = 50
) {
  const params = new URLSearchParams({ rank: rankKey, limit: String(limit) });
  const res = await fetch(`${API_BASE}/api/screener/rankings?${params}`);
  if (!res.ok) throw new Error(`API error: ${res.status}`);
  return res.json();
}

export async function fetchAlerts(limit: number = 50) {
  const params = new URLSearchParams({ limit: String(limit) });
  const res = await fetch(`${API_BASE}/api/alerts?${params}`);
  if (!res.ok) throw new Error(`API error: ${res.status}`);
  return res.json();
}

export async function fetchHistoricalBars(
  symbol: string,
  timeframe: string = "5Min",
  limit: number = 100
) {
  const params = new URLSearchParams({ symbol, timeframe, limit: String(limit) });
  const res = await fetch(`${API_BASE}/api/market/bars?${params}`);
  if (!res.ok) throw new Error(`API error: ${res.status}`);
  return res.json();
}

export async function fetchQuote(symbol: string) {
  const res = await fetch(`${API_BASE}/api/market/quote/${symbol}`);
  if (!res.ok) throw new Error(`API error: ${res.status}`);
  return res.json();
}

export async function fetchNews(symbol?: string) {
  const params = symbol ? new URLSearchParams({ symbol }) : undefined;
  const url = params
    ? `${API_BASE}/api/news?${params}`
    : `${API_BASE}/api/news`;
  const res = await fetch(url);
  if (!res.ok) throw new Error(`API error: ${res.status}`);
  return res.json();
}
