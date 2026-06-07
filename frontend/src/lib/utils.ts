import type { LogEntry } from "../types";

const CONTAINER_COLORS = [
  "#3b82f6", // blue-500
  "#22c55e", // green-500
  "#a855f7", // purple-500
  "#f97316", // orange-500
  "#ec4899", // pink-500
  "#06b6d4", // cyan-500
  "#eab308", // yellow-500
  "#ef4444", // red-500
  "#14b8a6", // teal-500
  "#6366f1", // indigo-500
];

function hashString(s: string): number {
  let hash = 0;
  for (let i = 0; i < s.length; i++) {
    hash = (hash * 31 + s.charCodeAt(i)) | 0;
  }
  return Math.abs(hash);
}

export function getContainerColor(containerId: string): string {
  return CONTAINER_COLORS[hashString(containerId) % CONTAINER_COLORS.length];
}

const LEVEL_COLORS: Record<string, string> = {
  error: "bg-red-600",
  fatal: "bg-red-600",
  critical: "bg-red-600",
  warn: "bg-yellow-600",
  warning: "bg-yellow-600",
  info: "bg-blue-600",
  debug: "bg-gray-600",
  trace: "bg-gray-600",
};

export function getLevelBadgeColor(level: string): string {
  return LEVEL_COLORS[level.toLowerCase()] ?? "bg-gray-500";
}

export function copyToClipboard(text: string): Promise<void> {
  return navigator.clipboard.writeText(text);
}

export function exportLogs(
  logs: LogEntry[],
  format: "txt" | "json",
  filename: string,
): void {
  let content: string;
  let mime: string;

  if (format === "txt") {
    content = logs
      .map(
        (l) =>
          `[${l.timestamp}] [${l.container_name}] [${l.stream}] ${l.raw}`,
      )
      .join("\n");
    mime = "text/plain";
  } else {
    content = JSON.stringify(logs, null, 2);
    mime = "application/json";
  }

  const blob = new Blob([content], { type: mime });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  a.click();
  URL.revokeObjectURL(url);
}
