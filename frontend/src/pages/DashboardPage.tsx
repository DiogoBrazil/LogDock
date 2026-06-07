import { useState, useRef, useEffect } from "react";
import {
  Wifi,
  WifiOff,
  Pause,
  Play,
  Trash,
  LayoutList,
  TableProperties,
  Download,
  LogOut,
} from "lucide-react";
import { useWebSocket } from "../hooks/useWebSocket.ts";
import { useLogs } from "../hooks/useLogs.ts";
import { Sidebar } from "../components/Sidebar.tsx";
import { LogTable } from "../components/LogTable.tsx";
import { SearchBar } from "../components/SearchBar.tsx";
import { exportLogs } from "../lib/utils.ts";
import { useAuth } from "../hooks/useAuth";
import type { TimeWindow, RefreshInterval } from "../types";

const TIME_WINDOW_OPTIONS: { value: TimeWindow; label: string }[] = [
  { value: "30m", label: "30min" },
  { value: "1h", label: "1h" },
  { value: "2h", label: "2h" },
  { value: "6h", label: "6h" },
  { value: "12h", label: "12h" },
  { value: "24h", label: "24h" },
  { value: "48h", label: "48h" },
];

const REFRESH_OPTIONS: { value: RefreshInterval; label: string }[] = [
  { value: "realtime", label: "Tempo real" },
  { value: "1m", label: "1min" },
  { value: "5m", label: "5min" },
  { value: "10m", label: "10min" },
  { value: "20m", label: "20min" },
  { value: "30m", label: "30min" },
];

function formatCountdown(seconds: number): string {
  const m = Math.floor(seconds / 60);
  const s = seconds % 60;
  return `${m}:${String(s).padStart(2, "0")}`;
}

export function DashboardPage() {
  const {
    logs,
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
    page,
    totalPages,
    setPage,
    nextPage,
    prevPage,
    paginatedLogs,
  } = useLogs();

  const { connected } = useWebSocket(handleMessage);
  const { user, logout } = useAuth();

  const [exportOpen, setExportOpen] = useState(false);
  const exportRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!exportOpen) return undefined;
    function handleClick(e: MouseEvent) {
      if (exportRef.current && !exportRef.current.contains(e.target as Node)) {
        setExportOpen(false);
      }
    }
    document.addEventListener("mousedown", handleClick);
    return () => document.removeEventListener("mousedown", handleClick);
  }, [exportOpen]);

  function handleExport(format: "txt" | "json") {
    const ts = new Date().toISOString().replace(/[:.]/g, "-").slice(0, 19);
    exportLogs(logs, format, `logs-${ts}.${format}`);
    setExportOpen(false);
  }

  return (
    <div className="flex h-screen flex-col bg-gray-950 text-gray-100">
      {/* Toolbar */}
      <header className="flex shrink-0 items-center gap-3 border-b border-gray-800 px-3 py-2">
        <h1 className="text-sm font-bold tracking-wide text-gray-300">
          LogDock
        </h1>

        <SearchBar value={filters.search} onChange={setSearch} />

        <select
          value={timeWindow}
          onChange={(e) => setTimeWindow(e.target.value as TimeWindow)}
          className="rounded bg-gray-800 px-2 py-1 text-xs text-gray-300 outline-none focus:ring-1 focus:ring-gray-600"
          title="Janela de tempo"
        >
          {TIME_WINDOW_OPTIONS.map((o) => (
            <option key={o.value} value={o.value}>
              {o.label}
            </option>
          ))}
        </select>

        <select
          value={refreshInterval}
          onChange={(e) =>
            setRefreshInterval(e.target.value as RefreshInterval)
          }
          className="rounded bg-gray-800 px-2 py-1 text-xs text-gray-300 outline-none focus:ring-1 focus:ring-gray-600"
          title="Intervalo de atualização"
        >
          {REFRESH_OPTIONS.map((o) => (
            <option key={o.value} value={o.value}>
              {o.label}
            </option>
          ))}
        </select>

        {countdown !== null && (
          <span className="text-xs text-yellow-400" title="Próxima atualização">
            {formatCountdown(countdown)}
          </span>
        )}

        <span className="text-xs text-gray-500">{logs.length} logs</span>

        <div className="flex items-center rounded bg-gray-800">
          <button
            onClick={() => setViewMode("stream")}
            className={`rounded-l p-1.5 ${viewMode === "stream" ? "bg-gray-600 text-white" : "text-gray-400 hover:text-gray-200"}`}
            title="Stream"
          >
            <LayoutList className="h-4 w-4" />
          </button>
          <button
            onClick={() => setViewMode("paginated")}
            className={`rounded-r p-1.5 ${viewMode === "paginated" ? "bg-gray-600 text-white" : "text-gray-400 hover:text-gray-200"}`}
            title="Paginado"
          >
            <TableProperties className="h-4 w-4" />
          </button>
        </div>

        <button
          onClick={() => setPaused(!paused)}
          className="rounded p-1.5 text-gray-400 hover:bg-gray-800 hover:text-gray-200"
          title={paused ? "Retomar" : "Pausar"}
        >
          {paused ? (
            <Play className="h-4 w-4" />
          ) : (
            <Pause className="h-4 w-4" />
          )}
        </button>

        <button
          onClick={clearLogs}
          className="rounded p-1.5 text-gray-400 hover:bg-gray-800 hover:text-gray-200"
          title="Limpar logs"
        >
          <Trash className="h-4 w-4" />
        </button>

        <div ref={exportRef} className="relative">
          <button
            onClick={() => setExportOpen(!exportOpen)}
            className="rounded p-1.5 text-gray-400 hover:bg-gray-800 hover:text-gray-200"
            title="Exportar logs"
          >
            <Download className="h-4 w-4" />
          </button>
          {exportOpen && (
            <div className="absolute right-0 top-full z-10 mt-1 flex flex-col overflow-hidden rounded border border-gray-700 bg-gray-800 shadow-lg">
              <button
                onClick={() => handleExport("txt")}
                className="whitespace-nowrap px-3 py-1.5 text-left text-xs text-gray-300 hover:bg-gray-700"
              >
                Exportar como TXT
              </button>
              <button
                onClick={() => handleExport("json")}
                className="whitespace-nowrap px-3 py-1.5 text-left text-xs text-gray-300 hover:bg-gray-700"
              >
                Exportar como JSON
              </button>
            </div>
          )}
        </div>

        <div
          className="flex items-center gap-1"
          title={connected ? "Conectado" : "Desconectado"}
        >
          {connected ? (
            <Wifi className="h-4 w-4 text-green-400" />
          ) : (
            <WifiOff className="h-4 w-4 text-red-400" />
          )}
        </div>

        <div className="ml-auto flex items-center gap-2">
          <span className="text-xs text-gray-500">{user?.username}</span>
          <button
            onClick={logout}
            className="rounded p-1.5 text-gray-400 hover:bg-gray-800 hover:text-gray-200"
            title="Sair"
          >
            <LogOut className="h-4 w-4" />
          </button>
        </div>
      </header>

      {/* Body */}
      <div className="flex min-h-0 flex-1">
        <Sidebar
          containers={containers}
          knownKeys={knownKeys}
          filters={filters}
          keyValues={keyValues}
          onContainerChange={setContainerId}
          onKeyFilterChange={setKeyFilter}
        />

        <LogTable
          logs={logs}
          viewMode={viewMode}
          paginatedLogs={paginatedLogs}
          page={page}
          totalPages={totalPages}
          setPage={setPage}
          nextPage={nextPage}
          prevPage={prevPage}
        />
      </div>
    </div>
  );
}
