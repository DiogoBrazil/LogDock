import { useState } from "react";
import { login as apiLogin } from "../lib/api";
import type { User, UserRole } from "../types";
import { AuthContext } from "./authContext";

function getStoredUser(): User | null {
  const token = localStorage.getItem("token");
  const username = localStorage.getItem("username");
  const role = localStorage.getItem("role") as UserRole | null;

  if (token && username && role) {
    return { username, role };
  }
  return null;
}

export function AuthProvider({ children }: { children: React.ReactNode }) {
  const [user, setUser] = useState<User | null>(getStoredUser);

  const login = async (username: string, password: string) => {
    const data = await apiLogin(username, password);

    localStorage.setItem("token", data.token);
    localStorage.setItem("username", data.username);
    localStorage.setItem("role", data.role);

    setUser({ username: data.username, role: data.role });
  };

  const logout = () => {
    localStorage.removeItem("token");
    localStorage.removeItem("username");
    localStorage.removeItem("role");
    setUser(null);
  };

  const isAuthenticated = user !== null;
  const isAdmin = user?.role === "Admin";

  return (
    <AuthContext.Provider
      value={{ user, isAuthenticated, login, logout, isAdmin }}
    >
      {children}
    </AuthContext.Provider>
  );
}
