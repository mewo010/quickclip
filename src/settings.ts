import { open } from "@tauri-apps/plugin-dialog";
import * as api from "./api";
import { el, errorText, showError } from "./ui";

export function initSettingsView(): void {
  void load();

  el("settings-close").addEventListener("click", () => {
    void api.hideWindow("settings");
  });

  el("browse").addEventListener("click", () => {
    void browse();
  });

  el("save-settings").addEventListener("click", () => {
    void save();
  });

  el("check-gamebar").addEventListener("click", () => {
    void checkGameBar();
  });
}

async function load(): Promise<void> {
  try {
    const settings = await api.getSettings();
    el<HTMLInputElement>("hotkey").value = settings.hotkey;
    el<HTMLInputElement>("save-dir").value = settings.saveDir;
    el<HTMLInputElement>("keep-original").checked = settings.keepOriginal;
    el<HTMLInputElement>("start-windows").checked = settings.startWithWindows;
  } catch (error: unknown) {
    showError("settings-error", errorText(error));
  }
  await checkGameBar();
}

async function browse(): Promise<void> {
  try {
    const picked = await open({
      directory: true,
      multiple: false,
      title: "Choose the folder for saved clips",
    });
    if (typeof picked === "string" && picked.length > 0) {
      el<HTMLInputElement>("save-dir").value = picked;
    }
  } catch (error: unknown) {
    showError("settings-error", errorText(error));
  }
}

async function save(): Promise<void> {
  showError("settings-error", null);
  const message = el<HTMLParagraphElement>("settings-msg");
  message.hidden = true;

  const hotkey = el<HTMLInputElement>("hotkey").value.trim();
  if (hotkey.length === 0) {
    showError("settings-error", "Type a hotkey, for example Ctrl+Alt+C.");
    return;
  }

  const next: api.Settings = {
    hotkey,
    saveDir: el<HTMLInputElement>("save-dir").value.trim(),
    keepOriginal: el<HTMLInputElement>("keep-original").checked,
    startWithWindows: el<HTMLInputElement>("start-windows").checked,
  };

  const button = el<HTMLButtonElement>("save-settings");
  button.disabled = true;
  try {
    const saved = await api.saveSettings(next);
    el<HTMLInputElement>("hotkey").value = saved.hotkey;
    el<HTMLInputElement>("save-dir").value = saved.saveDir;
    message.textContent = "Saved.";
    message.hidden = false;
  } catch (error: unknown) {
    showError("settings-error", errorText(error));
  } finally {
    button.disabled = false;
  }
}

async function checkGameBar(): Promise<void> {
  const target = el<HTMLParagraphElement>("gamebar-status");
  target.textContent = "Checking…";
  try {
    const report = await api.gameBarStatus();
    if (report.state === "ready") {
      const length = report.seconds ? `${report.seconds} seconds` : "your set length";
      target.textContent = `Background recording looks on. Game Bar keeps the last ${length}.`;
    } else if (report.state === "notReady") {
      target.textContent = `Background recording looks off. ${report.problems.join(" ")}`;
    } else {
      target.textContent = `QuickClip cannot read the setting. ${report.reason} Use the steps below to check it.`;
    }
  } catch (error: unknown) {
    target.textContent = `QuickClip cannot read the setting. ${errorText(error)}`;
  }
}
