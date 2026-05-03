export type LauncherState = "idle" | "checking" | "downloading" | "syncing" | "sync_required" | "ready" | "error";

export interface ModFileEntry {
  path: string;
  hash: string;
  size: number;
  targetPath: string;
}

export interface ModManifest {
  version: string;
  date: string;
  files: ModFileEntry[];
}

export interface ReleaseInfo {
  tag: string;
  archiveUrl: string;
  archiveUrls: string[];
  archiveNames: string[];
  archiveSizes: number[];
  manifest: ModManifest;
}

export interface ProgressEvent {
  phase: string;
  percent: number;
  current: number;
  total: number;
  message: string;
}

export interface ValidatePathResponse {
  valid: boolean;
  mods_path: string;
  executable_path: string;
  reason?: string;
}

export interface VerifyModsResponse {
  valid: boolean;
  missingFiles: number;
  changedFiles: number;
  extraFiles: number;
  checkedFiles: number;
  reason?: string;
}

export interface ServerStatus {
  online: boolean;
  pingMs?: number | null;
  playersOnline?: number | null;
  playersMax?: number | null;
  lastChecked: string;
  error?: string | null;
}

export interface Settings {
  game_path?: string;
  repo?: string;
  channel?: string;
  backup_before_sync?: boolean;
  server_ip?: string;
  server_port?: number;
}
