export interface Library {
  id: string;
  path: string;
  created_at: string;
}

export interface Video {
  id: string;
  library_id: string;
  title: string;
  file_path: string;
  extension: string;
  size_bytes: number;
  created_at: string;
  updated_at: string;
}

export interface ScanReport {
  libraries_scanned: number;
  files_found: number;
  files_added: number;
  files_updated: number;
  files_removed: number;
}
