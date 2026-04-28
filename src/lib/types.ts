export type LauncherState = "idle" | "checking" | "downloading" | "syncing" | "ready" | "error";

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
  manifest: ModManifest;
}

export interface ValidatePathResponse {
  valid: boolean;
  mods_path: string;
  executable_path: string;
  reason?: string;
}

export interface Settings {
  game_path?: string;
  channel?: string;
  backup_before_sync?: boolean;
}
