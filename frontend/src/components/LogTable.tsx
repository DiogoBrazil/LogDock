import { useRef } from "react";
import { useVirtualizer } from "@tanstack/react-virtual";
import type { LogEntry, ViewMode } from "../types";
import { LogRow } from "./LogRow.tsx";

const ROW_HEIGHT = 36;
const OVERSCAN = 20;

type Props = {
  logs: LogEntry[];
  viewMode: ViewMode;
  paginatedLogs: LogEntry[];
  page: number;
  totalPages: number;
  setPage: (page: number) => void;
  nextPage: () => void;
  prevPage: () => void;
};

export function LogTable({
  logs,
  viewMode,
  paginatedLogs,
  page,
  totalPages,
  setPage,
  nextPage,
  prevPage,
}: Props) {
  if (viewMode === "paginated") {
    return (
      <div className="flex flex-1 flex-col">
        <div className="flex-1 overflow-auto">
          {paginatedLogs.map((entry) => (
            <LogRow key={entry.id} entry={entry} />
          ))}
        </div>
        <div className="flex shrink-0 items-center justify-center gap-2 border-t border-gray-800 px-3 py-2">
          <button
            onClick={() => setPage(1)}
            disabled={page <= 1}
            className="rounded bg-gray-800 px-2 py-1 text-sm text-gray-300 disabled:opacity-40"
          >
            &laquo;
          </button>
          <button
            onClick={prevPage}
            disabled={page <= 1}
            className="rounded bg-gray-800 px-2 py-1 text-sm text-gray-300 disabled:opacity-40"
          >
            &lsaquo;
          </button>
          <span className="text-xs text-gray-400">
            Página {page} de {totalPages}
          </span>
          <button
            onClick={nextPage}
            disabled={page >= totalPages}
            className="rounded bg-gray-800 px-2 py-1 text-sm text-gray-300 disabled:opacity-40"
          >
            &rsaquo;
          </button>
          <button
            onClick={() => setPage(totalPages)}
            disabled={page >= totalPages}
            className="rounded bg-gray-800 px-2 py-1 text-sm text-gray-300 disabled:opacity-40"
          >
            &raquo;
          </button>
        </div>
      </div>
    );
  }

  return <StreamView logs={logs} />;
}

function StreamView({ logs }: { logs: LogEntry[] }) {
  const parentRef = useRef<HTMLDivElement>(null);

  const virtualizer = useVirtualizer({
    count: logs.length,
    getScrollElement: () => parentRef.current,
    estimateSize: () => ROW_HEIGHT,
    overscan: OVERSCAN,
  });

  return (
    <div className="relative flex-1">
      <div ref={parentRef} className="h-full overflow-auto">
        <div
          style={{ height: virtualizer.getTotalSize(), position: "relative" }}
        >
          {virtualizer.getVirtualItems().map((virtualRow) => (
            <div
              key={virtualRow.key}
              data-index={virtualRow.index}
              ref={virtualizer.measureElement}
              style={{
                position: "absolute",
                top: 0,
                left: 0,
                width: "100%",
                transform: `translateY(${virtualRow.start}px)`,
              }}
            >
              <LogRow entry={logs[virtualRow.index]} />
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
