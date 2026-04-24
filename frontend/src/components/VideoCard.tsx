import { Link } from "react-router-dom";
import type { Video } from "../types";
import { formatBytes } from "../format";

export function VideoCard({ video }: { video: Video }) {
  return (
    <Link to={`/player/${video.id}`} className="card">
      <div className="card-thumb">
        <span className="ext">{video.extension.toUpperCase()}</span>
      </div>
      <div className="card-body">
        <div className="card-title" title={video.title}>
          {video.title}
        </div>
        <div className="card-meta">
          <span>{formatBytes(video.size_bytes)}</span>
          <span className="dot-sep">•</span>
          <span className="path" title={video.file_path}>
            {video.file_path}
          </span>
        </div>
      </div>
    </Link>
  );
}
