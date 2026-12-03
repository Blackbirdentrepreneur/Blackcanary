import { BADGE_LABEL, badgeFor, type EngineStatus, type Response } from "../../shared/protocol";

async function getStatus(): Promise<EngineStatus | null> {
  const res = (await chrome.runtime.sendMessage({ command: "get_status", payload: {} })) as Response<EngineStatus>;
  return res && res.ok ? res.payload : null;
}

async function render(): Promise<void> {
  const status = await getStatus();
  const badge = badgeFor(status);
  const el = document.getElementById("status");
  if (el) {
    el.textContent = BADGE_LABEL[badge];
    el.dataset.state = badge;
  }
  const help = document.getElementById("help");
  if (help) {
    help.textContent =
      badge === "not_detected"
        ? "Install and open the Black Canary desktop app."
        : "In the site's microphone settings, choose “Black Canary Microphone”.";
  }
}

document.getElementById("open-settings")?.addEventListener("click", () => {
  void chrome.runtime.sendMessage({ command: "open_settings", payload: {} });
});

void render();
