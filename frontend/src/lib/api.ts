import type { ContainerInfo, LogEntry, LoginResponse } from "../types";

const PREFIX = (import.meta.env.BASE_URL || "/").replace(/\/$/, "");
const BASE = `${PREFIX}/api`;

function getAuthHeaders(): HeadersInit {
  const token = localStorage.getItem("token");
  return token ? { Authorization: `Bearer ${token}` } : {};
}

async function apiFetch(
  input: string,
  init?: RequestInit,
): Promise<Response> {
  const headers: HeadersInit = {
    ...getAuthHeaders(),
    ...(init?.headers ?? {}),
  };
  const res = await fetch(input, { ...init, headers });
  if (res.status === 401) {
    localStorage.removeItem("token");
    localStorage.removeItem("username");
    localStorage.removeItem("role");
    window.location.href = `${PREFIX}/login`;
    throw new Error("Unauthorized");
  }
  return res;
}

export async function login(
  username: string,
  password: string,
): Promise<LoginResponse> {
  const res = await fetch(`${BASE}/auth/login`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ username, password }),
  });

  if (!res.ok) {
    throw new Error("Login failed");
  }

  return res.json() as Promise<LoginResponse>;
}

export async function fetchContainers(): Promise<ContainerInfo[]> {
  const res = await apiFetch(`${BASE}/containers`);
  return res.json() as Promise<ContainerInfo[]>;
}

export async function fetchLogs(params?: {
  container_id?: string;
  search?: string;
  filters?: Record<string, string>;
  since?: string;
  limit?: number;
  offset?: number;
}): Promise<LogEntry[]> {
  const query = new URLSearchParams();
  if (params?.container_id) query.set("container_id", params.container_id);
  if (params?.search) query.set("search", params.search);
  if (params?.filters && Object.keys(params.filters).length > 0) {
    query.set("filters", JSON.stringify(params.filters));
  }
  if (params?.since) query.set("since", params.since);
  if (params?.limit) query.set("limit", String(params.limit));
  if (params?.offset) query.set("offset", String(params.offset));
  const res = await apiFetch(`${BASE}/logs?${query}`);
  return res.json() as Promise<LogEntry[]>;
}

export async function fetchKeys(containerId: string): Promise<string[]> {
  const res = await apiFetch(
    `${BASE}/keys?container_id=${encodeURIComponent(containerId)}`,
  );
  return res.json() as Promise<string[]>;
}
