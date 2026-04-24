import { useEffect, useRef, useState } from "react";
import { Link, useParams } from "react-router-dom";
import { api } from "../api";
import { formatBytes, formatDuration } from "../format";
import type { Video } from "../types";

export function Player() {
  const { id } = useParams<{ id: string }>();
  const [video, setVideo] = useState<Video | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [duration, setDuration] = useState<number>(0);
  const videoRef = useRef<HTMLVideoElement>(null);

  useEffect(() => {
    if (!id) return;
    setError(null);
    api
      .getVideo(id)
      .then(setVideo)
      .catch((e) =>
        setError(e instanceof Error ? e.message : "failed to load video"),
      );
  }, [id]);

  if (!id) return <p className="error">ID do vídeo não informado.</p>;
  if (error) return <p className="error">{error}</p>;
  if (!video) return <p className="muted">Carregando…</p>;

  return (
    <section className="player">
      <div className="player-header">
        <Link to="/" className="back">
          ← Voltar
        </Link>
        <h1>{video.title}</h1>
      </div>

      <div className="player-stage">
        <video
          ref={videoRef}
          controls
          autoPlay
          preload="metadata"
          src={api.streamUrl(video.id)}
          onLoadedMetadata={(e) => setDuration(e.currentTarget.duration)}
        />
      </div>

      <dl className="details">
        <dt>Caminho</dt>
        <dd className="mono">{video.file_path}</dd>
        <dt>Formato</dt>
        <dd>{video.extension.toUpperCase()}</dd>
        <dt>Tamanho</dt>
        <dd>{formatBytes(video.size_bytes)}</dd>
        <dt>Duração</dt>
        <dd>{formatDuration(duration)}</dd>
      </dl>
    </section>
  );
}
