import { invoke } from "@tauri-apps/api/core";

export type Settings = {
  hotkey: string;
  saveDir: string;
  keepOriginal: boolean;
  startWithWindows: boolean;
};

export type ClipInfo = {
  path: string;
  name: string;
  size: number;
};

export type SavedClip = {
  path: string;
  name: string;
  size: number;
};

export type GameBarReport =
  | { state: "ready"; seconds: number | null }
  | { state: "notReady"; problems: string[] }
  | { state: "unknown"; reason: string };

export type UploadProgress = {
  sent: number;
  total: number;
};

export const getSettings = () => invoke<Settings>("get_settings");

export const saveSettings = (settings: Settings) =>
  invoke<Settings>("save_settings", { settings });

export const saveClip = (path: string) => invoke<SavedClip>("save_clip", { path });

export const deleteClip = (path: string) => invoke<void>("delete_clip", { path });

export const uploadClip = (path: string) => invoke<string>("upload_clip", { path });

export const hideWindow = (label: string) => invoke<void>("hide_window", { label });

export const openClipsFolder = () => invoke<void>("open_folder");

export const openSettingsWindow = () => invoke<void>("open_settings");

export const gameBarStatus = () => invoke<GameBarReport>("gamebar_status");

export const lastClip = () => invoke<ClipInfo | null>("last_clip");
