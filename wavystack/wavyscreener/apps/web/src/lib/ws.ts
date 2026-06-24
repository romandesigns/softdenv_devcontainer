function getWsBase(): string {
  if (process.env.NEXT_PUBLIC_WS_URL) return process.env.NEXT_PUBLIC_WS_URL;
  if (typeof window === "undefined") return "ws://localhost:3001";
  // WebSocket must connect directly to the Rust API — Next.js rewrites don't proxy WS
  const host = window.location.hostname;
  const proto = window.location.protocol === "https:" ? "wss:" : "ws:";
  return `${proto}//${host}:3001`;
}

export type WsMessageHandler = (data: unknown) => void;

interface WsOptions {
  onMessage: WsMessageHandler;
  onError?: (err: Event) => void;
  onOpen?: () => void;
  onClose?: () => void;
  reconnect?: boolean;
  reconnectDelay?: number;
}

function createSocket(url: string, options: WsOptions): WebSocket {
  const {
    onMessage,
    onError,
    onOpen,
    onClose,
    reconnect = true,
    reconnectDelay = 3000,
  } = options;

  const ws = new WebSocket(url);

  ws.onopen = () => {
    onOpen?.();
  };

  ws.onmessage = (event) => {
    try {
      const data = JSON.parse(event.data);
      onMessage(data);
    } catch {
      console.warn("Failed to parse WebSocket message");
    }
  };

  ws.onerror = (err) => {
    console.warn("[ws] connection error — will retry");
    onError?.(err);
  };

  ws.onclose = () => {
    onClose?.();
    if (reconnect) {
      setTimeout(() => {
        createSocket(url, options);
      }, reconnectDelay);
    }
  };

  return ws;
}

export function createScreenerSocket(options: WsOptions): WebSocket {
  return createSocket(`${getWsBase()}/api/screener/ws`, options);
}

export function createAlertsSocket(options: WsOptions): WebSocket {
  return createSocket(`${getWsBase()}/api/alerts/ws`, options);
}
