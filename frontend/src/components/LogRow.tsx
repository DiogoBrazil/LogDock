import { memo, useState, useRef, useEffect } from "react";
import { Copy, Check } from "lucide-react";
import type { LogEntry } from "../types";
import {
  getContainerColor,
  getLevelBadgeColor,
  copyToClipboard,
} from "../lib/utils";

function LogRowInner({ entry }: { entry: LogEntry }) {
  const [expanded, setExpanded] = useState(false);
  const [copied, setCopied] = useState(false);
  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => {
    return () => {
      if (timerRef.current) clearTimeout(timerRef.current);
    };
  }, []);

  const isStderr = entry.stream === "stderr";
  const ts = entry.timestamp.replace("T", " ").replace("Z", "").slice(0, 23);

  const summary =
    entry.is_json && entry.data
      ? truncate(JSON.stringify(entry.data), 120)
      : entry.raw;

  const level =
    entry.is_json && entry.data && typeof entry.data.level === "string"
      ? entry.data.level
      : null;

  const containerColor = getContainerColor(entry.container_id);

  function handleCopy(e: React.MouseEvent) {
    e.stopPropagation();
    const text =
      entry.is_json && entry.data
        ? JSON.stringify(entry.data, null, 2)
        : entry.raw;
    copyToClipboard(text).then(() => {
      setCopied(true);
      if (timerRef.current) clearTimeout(timerRef.current);
      timerRef.current = setTimeout(() => setCopied(false), 2000);
    });
  }

  return (
    <div
      className={`border-b border-gray-800/30 transition-colors duration-150 ${
        expanded
          ? "bg-gray-800/70"
          : isStderr
            ? "bg-red-950/20 hover:bg-red-950/30"
            : "hover:bg-gray-800/50"
      }`}
      style={{ borderLeft: `3px solid ${containerColor}` }}
    >
      <div
        className="flex cursor-pointer items-center gap-2 px-4 py-2 text-xs font-mono"
        onClick={() => setExpanded(!expanded)}
      >
        <span className="shrink-0 text-gray-500">{ts}</span>
        <span className="shrink-0 text-blue-400">{entry.container_name}</span>
        <span
          className={`shrink-0 ${isStderr ? "text-red-400" : "text-green-400"}`}
        >
          {entry.stream}
        </span>
        {level && (
          <span
            className={`shrink-0 rounded px-1.5 py-0.5 text-xs font-semibold text-white ${getLevelBadgeColor(level)}`}
          >
            {level.toUpperCase()}
          </span>
        )}
        <span className="min-w-0 flex-1 truncate text-gray-300">
          {summary}
        </span>
        <button
          onClick={handleCopy}
          className="shrink-0 rounded p-1 text-gray-500 hover:bg-gray-700 hover:text-gray-300"
          title="Copiar log"
        >
          {copied ? (
            <Check className="h-3.5 w-3.5 text-green-400" />
          ) : (
            <Copy className="h-3.5 w-3.5" />
          )}
        </button>
      </div>
      {expanded && (
        <pre className="whitespace-pre-wrap break-all bg-gray-900/80 px-4 py-2 text-xs text-gray-300">
          {entry.is_json && entry.data
            ? JSON.stringify(entry.data, null, 2)
            : entry.raw}
        </pre>
      )}
    </div>
  );
}

function truncate(s: string, max: number): string {
  return s.length > max ? s.slice(0, max) + "…" : s;
}

export const LogRow = memo(LogRowInner);
