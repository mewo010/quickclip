import { convertFileSrc } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import * as api from "./api";
import { el, errorText, formatBytes, formatSeconds, showError } from "./ui";

type StatusPayload = {
  state: string;
  message: string;
};

let current: api.ClipInfo | null = null;
let busy = false;

export function initMainView(): void {
  const video = el<HTMLVideoElement>("video");

  el("idle-folder").addEventListener("click", () => {
    void api.openClipsFolder().catch((error: unknown) => setStatus(errorText(error), false));
  });
  el("idle-settings").addEventListener("click", () => {
    void api.openSettingsWindow();
  });
  el("close").addEventListener("click", () => {
    void api.hideWindow("main");
  });
  el("idle-hotkey").textContent = "Ctrl+Alt+C";

  video.addEventListener("loadedmetadata", () => {
    el("meta-length").textContent = formatSeconds(video.duration);
  });
  video.addEventListener("error", () => {
    el("meta-length").textContent = "–";
  });

  el("save").addEventListener("click", () => void save());
  el("upload").addEventListener("click", () => void upload());
  el("delete").addEventListener("click", () => void remove());
  el("copy-again").addEventListener("click", () => {
    void copy(el<HTMLInputElement>("link").value).catch((error: unknown) =>
      showError("error", errorText(error)),
    );
  });

  void listen<StatusPayload>("clip-status", (event) => {
    setStatus(event.payload.message, event.payload.state !== "ready");
  });

  void listen<api.ClipInfo>("clip-ready", (event) => {
    showClip(event.payload);
    setStatus("Clip ready", false);
  });

  void listen<string>("clip-error", (event) => {
    setStatus("Clip failed", false);
    showIdle();
    const warn = el<HTMLParagraphElement>("idle-warn");
    warn.textContent = event.payload;
    warn.hidden = false;
  });

  void listen<api.UploadProgress>("upload-progress", (event) => {
    const { sent, total } = event.payload;
    const percent = total > 0 ? Math.min(100, Math.round((sent / total) * 100)) : 0;
    el("progress-bar").style.width = `${percent}%`;
    el("progress-text").textContent = total > 0 ? `Uploading… ${percent}%` : "Uploading…";
  });

  void api
    .getSettings()
    .then((settings) => {
      el("idle-hotkey").textContent = settings.hotkey;
    })
    .catch(() => undefined);

  void api
    .lastClip()
    .then((clip) => {
      if (clip) {
        showClip(clip);
      }
    })
    .catch(() => undefined);

  void api
    .gameBarStatus()
    .then((report) => {
      if (report.state === "ready") {
        return;
      }
      const warn = el<HTMLParagraphElement>("idle-warn");
      warn.textContent =
        "Game Bar background recording may be off. Open Settings to see the steps.";
      warn.hidden = false;
    })
    .catch(() => undefined);
}

function setStatus(message: string, isBusy: boolean): void {
  const pill = el("status");
  pill.textContent = message;
  pill.classList.toggle("busy", isBusy);
}

function showIdle(): void {
  el("idle").hidden = false;
  el("clip").hidden = true;
}

function resetPanel(): void {
  el("saved").hidden = true;
  el("saved").textContent = "";
  el("link-row").hidden = true;
  el<HTMLInputElement>("link").value = "";
  showError("error", null);
  el("progress").hidden = true;
  el("progress-bar").style.width = "0%";
}

function showClip(clip: api.ClipInfo): void {
  current = clip;
  resetPanel();
  el("idle").hidden = true;
  el("clip").hidden = false;
  el("clip-title").textContent = "New clip";
  el("meta-name").textContent = clip.name;
  el("meta-size").textContent = formatBytes(clip.size);
  el("meta-length").textContent = "–";
  const video = el<HTMLVideoElement>("video");
  video.src = convertFileSrc(clip.path);
  video.load();
}

function setButtonsDisabled(disabled: boolean): void {
  for (const id of ["save", "upload", "delete"]) {
    el<HTMLButtonElement>(id).disabled = disabled;
  }
}

async function save(): Promise<void> {
  if (!current || busy) {
    return;
  }
  busy = true;
  setButtonsDisabled(true);
  showError("error", null);
  try {
    const saved = await api.saveClip(current.path);
    current = { path: saved.path, name: saved.name, size: saved.size };
    el("meta-name").textContent = saved.name;
    el("meta-size").textContent = formatBytes(saved.size);
    const video = el<HTMLVideoElement>("video");
    video.src = convertFileSrc(saved.path);
    video.load();
    const ok = el<HTMLParagraphElement>("saved");
    ok.textContent = `Saved to ${saved.path}`;
    ok.hidden = false;
  } catch (error: unknown) {
    showError("error", errorText(error));
  } finally {
    busy = false;
    setButtonsDisabled(false);
  }
}

async function upload(): Promise<void> {
  if (!current || busy) {
    return;
  }
  busy = true;
  setButtonsDisabled(true);
  showError("error", null);
  el("link-row").hidden = true;
  el("saved").hidden = true;
  el("progress").hidden = false;
  el("progress-bar").style.width = "0%";
  el("progress-text").textContent = "Uploading…";
  try {
    const url = await api.uploadClip(current.path);
    await copy(url);
    const input = el<HTMLInputElement>("link");
    input.value = url;
    el("link-row").hidden = false;
    el("progress-text").textContent = "Link copied";
  } catch (error: unknown) {
    showError("error", errorText(error));
  } finally {
    busy = false;
    el("progress").hidden = true;
    setButtonsDisabled(false);
  }
}

async function remove(): Promise<void> {
  if (!current || busy) {
    return;
  }
  const confirmed = window.confirm("Delete this clip? This cannot be undone.");
  if (!confirmed) {
    return;
  }
  busy = true;
  setButtonsDisabled(true);
  try {
    await api.deleteClip(current.path);
    current = null;
    el<HTMLVideoElement>("video").removeAttribute("src");
    showIdle();
    setStatus("Ready", false);
  } catch (error: unknown) {
    showError("error", errorText(error));
  } finally {
    busy = false;
    setButtonsDisabled(false);
  }
}

async function copy(text: string): Promise<void> {
  if (!text) {
    return;
  }
  await writeText(text);
}
