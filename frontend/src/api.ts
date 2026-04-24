import type { Library, ScanReport, Video } from "./types";

// In dev, Vite proxies /api -> backend. In the production container served by
// nginx, /api is proxied to the backend container. Override with VITE_API_BASE
// if you want to point the UI at a backend on a different host.
export const API_BASE = import.meta.env.VITE_API_BASE ?? "/api";

async function request<T>(
  path: string,
  init?: RequestInit,
): Promise<T> {
  const res = await fetch(`${API_BASE}${path}`, {
    headers: { "Content-Type": "application/json", ...(init?.headers ?? {}) },
    ...init,
  });
  if (!res.ok) {
    let message = `request failed: ${res.status}`;
    try {
      const body = await res.json();
      if (body && typeof body.error === "string") message = body.error;
    } catch {
      /* ignore */
    }
    throw new Error(message);
  }
  if (res.status === 204) return undefined as T;
  return (await res.json()) as T;
}

export const api = {
  listVideos: (query?: string) =>
    request<Video[]>(
      `/videos${query ? `?q=${encodeURIComponent(query)}` : ""}`,
    ),
  getVideo: (id: string) => request<Video>(`/videos/${id}`),
  streamUrl: (id: string) => `${API_BASE}/videos/${id}/stream`,

  listLibraries: () => request<Library[]>("/libraries"),
  createLibrary: (path: string) =>
    request<Library>("/libraries", {
      method: "POST",
      body: JSON.stringify({ path }),
    }),
  deleteLibrary: (id: string) =>
    request<void>(`/libraries/${id}`, { method: "DELETE" }),

  scan: () => request<ScanReport>("/scan", { method: "POST" }),
};
