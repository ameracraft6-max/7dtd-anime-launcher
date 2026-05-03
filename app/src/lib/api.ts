import { invoke } from "@tauri-apps/api/core";
import type { ReleaseInfo, ServerStatus, Settings, ValidatePathResponse, VerifyModsResponse } from "./types";

export const api = {
  detectGamePath: () => invoke<string | null>("detect_game_path"),
  validateGamePath: (gamePath: string) => invoke<ValidatePathResponse>("validate_game_path", { gamePath }),
  fetchReleaseManifest: (repo: string, channel: string) => invoke<ReleaseInfo>("fetch_release_manifest", { repo, channel }),
  downloadModpack: (repo: string, channel: string) => invoke<string>("download_modpack", { repo, channel }),
  syncMods: (gamePath: string, archivePath: string, repo: string, channel: string) =>
    invoke<string>("sync_mods", { gamePath, archivePath, repo, channel }),
  verifyMods: (gamePath: string, repo: string, channel: string) =>
    invoke<VerifyModsResponse>("verify_mods", { gamePath, repo, channel }),
  launchGame: (gamePath: string) => invoke<string>("launch_game", { gamePath }),
  createBackup: (gamePath: string) => invoke<string>("create_backup", { gamePath }),
  loadSettings: () => invoke<Settings>("load_settings"),
  saveSettings: (settings: Settings) => invoke<void>("save_settings", { settings }),
  getServerStatus: (ip: string, port: number) => invoke<ServerStatus>("get_server_status", { ip, port })
};
