import { useCallback, useEffect, useMemo, useState } from "react";
import { api } from "../api";
import { VideoCard } from "../components/VideoCard";
import type { ScanReport, Video } from "../types";

export function Home() {
  const [videos, setVideos] = useState<Video[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [scanning, setScanning] = useState(false);
  const [lastScan, setLastScan] = useState<ScanReport | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const data = await api.listVideos();
      setVideos(data);
    } catch (e) {
      setError(e instanceof Error ? e.message : "failed to load videos");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  const filtered = useMemo(() => {
    if (!query.trim()) return videos;
    const needle = query.trim().toLowerCase();
    return videos.filter(
      (v) =>
        v.title.toLowerCase().includes(needle) ||
        v.file_path.toLowerCase().includes(needle),
    );
  }, [videos, query]);

  const handleRescan = async () => {
    setScanning(true);
    setError(null);
    try {
      const report = await api.scan();
      setLastScan(report);
      await load();
    } catch (e) {
      setError(e instanceof Error ? e.message : "scan failed");
    } finally {
      setScanning(false);
    }
  };

  return (
    <section>
      <div className="toolbar">
        <input
          type="search"
          className="input"
          placeholder="Buscar por título ou caminho…"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
        <button
          type="button"
          className="btn"
          onClick={handleRescan}
          disabled={scanning}
        >
          {scanning ? "Escaneando…" : "Escanear novamente"}
        </button>
      </div>

      {lastScan && (
        <p className="muted">
          Último scan: {lastScan.libraries_scanned} biblioteca(s),{" "}
          {lastScan.files_found} arquivo(s) visto(s),{" "}
          {lastScan.files_added} adicionado(s), {lastScan.files_updated}{" "}
          atualizado(s), {lastScan.files_removed} removido(s).
        </p>
      )}

      {error && <p className="error">{error}</p>}

      {loading ? (
        <p className="muted">Carregando…</p>
      ) : filtered.length === 0 ? (
        <p className="muted">
          Nenhum vídeo encontrado. Cadastre uma biblioteca em{" "}
          <strong>Configurações</strong> e clique em{" "}
          <strong>Escanear novamente</strong>.
        </p>
      ) : (
        <div className="grid">
          {filtered.map((v) => (
            <VideoCard key={v.id} video={v} />
          ))}
        </div>
      )}
    </section>
  );
}
