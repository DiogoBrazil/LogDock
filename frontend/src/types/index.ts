export type LogEntry = {
  id: string;
  container_id: string;
  container_name: string;
  timestamp: string;
  stream: string;
  data: Record<string, unknown> | null;
  raw: string;
  is_json: boolean;
};

export type ContainerInfo = {
  id: string;
  name: string;
  image: string;
  status: string;
};

export type WsMessage =
  | { type: "containers"; containers: ContainerInfo[] }
  | { type: "keys_update"; container_id: string; keys: string[] }
  | ({ type: "log" } & LogEntry);

export type ActiveFilters = {
  containerId: string | null;
  search: string;
  keyFilters: Record<string, string>;
};

export type TimeWindow = "30m" | "1h" | "2h" | "6h" | "12h" | "24h" | "48h";

export type RefreshInterval = "realtime" | "1m" | "5m" | "10m" | "20m" | "30m";

export type ViewMode = "stream" | "paginated";

export type UserRole = "Admin" | "ReadOnly";

export type User = {
  username: string;
  role: UserRole;
};

export type LoginResponse = {
  token: string;
  username: string;
  role: UserRole;
};

export type AuthContextType = {
  user: User | null;
  isAuthenticated: boolean;
  login: (username: string, password: string) => Promise<void>;
  logout: () => void;
  isAdmin: boolean;
};
