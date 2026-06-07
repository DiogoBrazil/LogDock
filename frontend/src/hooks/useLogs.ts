import { useState, useCallback, useMemo, useRef, useEffect } from "react";
import type {
  LogEntry,
  ContainerInfo,
  WsMessage,
  ActiveFilters,
  TimeWindow,
  RefreshInterval,
  ViewMode,
} from "../types";
import { fetchLogs } from "../lib/api";

const MAX_LOGS = 5000;
const PAGE_SIZE = 20;

const TIME_WINDOW_MS: Record<TimeWindow, number> = {
  "30m": 30 * 60_000,
  "1h": 60 * 60_000,
  "2h": 2 * 60 * 60_000,
  "6h": 6 * 60 * 60_000,
  "12h": 12 * 60 * 60_000,
  "24h": 24 * 60 * 60_000,
  "48h": 48 * 60 * 60_000,
};

const REFRESH_INTERVAL_MS: Record<
  Exclude<RefreshInterval, "realtime">,
  number
> = {
  "1m": 60_000,
  "5m": 5 * 60_000,
  "10m": 10 * 60_000,
  "20m": 20 * 60_000,
  "30m": 30 * 60_000,
};

function doFetchHistorical(
  window: TimeWindow,
  setLogs: React.Dispatch<React.SetStateAction<LogEntry[]>>,
) {
  const since = new Date(Date.now() - TIME_WINDOW_MS[window]).toISOString();
  fetchLogs({ since, limit: MAX_LOGS }).then((data) => {
    setLogs(data);
  });
}

export function useLogs() {
  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [containers, setContainers] = useState<ContainerInfo[]>([]);
  const [knownKeys, setKnownKeys] = useState<Record<string, string[]>>({});
  const [filters, setFilters] = useState<ActiveFilters>({
    containerId: null,
    search: "",
    keyFilters: {},
  });
  const [paused, setPaused] = useState(false);
  const pausedRef = useRef(false);

  const [timeWindow, setTimeWindow] = useState<TimeWindow>("1h");
  const [refreshInterval, setRefreshInterval] =
    useState<RefreshInterval>("realtime");
  const [countdown, setCountdown] = useState<number | null>(null);

  const [viewMode, setViewMode] = useState<ViewMode>("stream");
  const [page, setPage] = useState(1);

  const timeWindowRef = useRef(timeWindow);
  const refreshIntervalRef = useRef(refreshInterval);

  useEffect(() => {
    pausedRef.current = paused;
  }, [paused]);

  useEffect(() => {
    timeWindowRef.current = timeWindow;
  }, [timeWindow]);

  useEffect(() => {
    refreshIntervalRef.current = refreshInterval;
  }, [refreshInterval]);

  // Load historical logs on initial mount and when timeWindow changes
  useEffect(() => {
    doFetchHistorical(timeWindow, setLogs);
  }, [timeWindow]);

  // Refresh interval timer
  useEffect(() => {
    if (refreshInterval === "realtime") {
      return undefined;
    }

    const intervalMs = REFRESH_INTERVAL_MS[refreshInterval];
    let nextRefresh = Date.now() + intervalMs;

    // Countdown ticker (every second)
    const ticker = setInterval(() => {
      const remaining = Math.max(0, nextRefresh - Date.now());
      setCountdown(Math.ceil(remaining / 1000));
    }, 1000);

    // Refresh timer
    const refreshTimer = setInterval(() => {
      doFetchHistorical(timeWindowRef.current, setLogs);
      nextRefresh = Date.now() + intervalMs;
    }, intervalMs);

    return () => {
      clearInterval(ticker);
      clearInterval(refreshTimer);
      setCountdown(null);
    };
  }, [refreshInterval]);

  const handleMessage = useCallback(
    (msg: WsMessage) => {
      switch (msg.type) {
        case "containers":
          setContainers(msg.containers);
          break;

        case "keys_update":
          setKnownKeys((prev) => ({
            ...prev,
            [msg.container_id]: msg.keys,
          }));
          break;

        case "log":
          if (pausedRef.current) return;
          if (refreshIntervalRef.current !== "realtime") return;
          setLogs((prev) => {
            const next = [msg, ...prev];
            if (next.length > MAX_LOGS) {
              return next.slice(0, MAX_LOGS);
            }
            return next;
          });
          break;
      }
    },
    [],
  );

  const setContainerId = useCallback((id: string | null) => {
    setFilters((prev) => ({ ...prev, containerId: id }));
    setPage(1);
  }, []);

  const setSearch = useCallback((search: string) => {
    setFilters((prev) => ({ ...prev, search }));
    setPage(1);
  }, []);

  const setKeyFilter = useCallback((key: string, value: string) => {
    setFilters((prev) => {
      const keyFilters = { ...prev.keyFilters };
      if (value === "") {
        delete keyFilters[key];
      } else {
        keyFilters[key] = value;
      }
      return { ...prev, keyFilters };
    });
    setPage(1);
  }, []);

  const clearLogs = useCallback(() => {
    setLogs([]);
  }, []);

  const filteredLogs = useMemo(() => {
    let result = logs;

    if (filters.containerId) {
      result = result.filter((l) => l.container_id === filters.containerId);
    }

    if (filters.search) {
      const term = filters.search.toLowerCase();
      result = result.filter((l) => l.raw.toLowerCase().includes(term));
    }

    const keyEntries = Object.entries(filters.keyFilters);
    if (keyEntries.length > 0) {
      result = result.filter((l) => {
        if (!l.is_json || !l.data) return false;
        return keyEntries.every(
          ([key, value]) => String(l.data?.[key] ?? "") === value,
        );
      });
    }

    return result;
  }, [logs, filters]);

  const totalPages = Math.max(1, Math.ceil(filteredLogs.length / PAGE_SIZE));

  // Clamp page if it's beyond totalPages (e.g. after filter changes reduce results)
  const clampedPage = Math.min(page, totalPages);

  const paginatedLogs = useMemo(() => {
    const start = (clampedPage - 1) * PAGE_SIZE;
    return filteredLogs.slice(start, start + PAGE_SIZE);
  }, [filteredLogs, clampedPage]);

  const nextPage = useCallback(() => {
    setPage((p) => Math.min(p + 1, totalPages));
  }, [totalPages]);

  const prevPage = useCallback(() => {
    setPage((p) => Math.max(p - 1, 1));
  }, []);

  // Derive unique values per key for filter suggestions
  const keyValues = useMemo(() => {
    const result: Record<string, Set<string>> = {};
    const source = filters.containerId
      ? logs.filter((l) => l.container_id === filters.containerId)
      : logs;

    for (const log of source) {
      if (!log.is_json || !log.data) continue;
      for (const [key, val] of Object.entries(log.data)) {
        if (key === "msg" || key === "ts") continue;
        if (!result[key]) result[key] = new Set();
        result[key].add(String(val));
      }
    }

    const out: Record<string, string[]> = {};
    for (const [key, vals] of Object.entries(result)) {
      out[key] = [...vals].sort();
    }
    return out;
  }, [logs, filters.containerId]);

  return {
    logs: filteredLogs,
    allLogs: logs,
    containers,
    knownKeys,
    filters,
    paused,
    setPaused,
    setContainerId,
    setSearch,
    setKeyFilter,
    clearLogs,
    handleMessage,
    keyValues,
    timeWindow,
    setTimeWindow,
    refreshInterval,
    setRefreshInterval,
    countdown,
    viewMode,
    setViewMode,
    page: clampedPage,
    totalPages,
    setPage,
    nextPage,
    prevPage,
    paginatedLogs,
  };
}
