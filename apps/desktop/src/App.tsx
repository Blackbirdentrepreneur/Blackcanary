import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { BADGE_LABEL, badgeFor, type EngineStatus } from "../../extensions/shared/protocol";

// Phase 0 shell. Phase 4 builds onboarding, device/preset selection and
// diagnostics on top of the engine IPC (spec §9.2).
export function App() {
  const [status, setStatus] = useState<EngineStatus | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    invoke<EngineStatus>("engine_status")
      .then(setStatus)
      .catch((e) => setError(String(e)));
  }, []);

  const badge = badgeFor(status);

  return (
    <main style={{ fontFamily: "system-ui, sans-serif", padding: 24, maxWidth: 560 }}>
      <h1>Black Canary</h1>
      <p>
        <strong>Protection:</strong> {BADGE_LABEL[badge]}
      </p>
      {error && <p style={{ color: "#a00" }}>Engine not reachable: {error}</p>}
      <p style={{ color: "#555", fontSize: 13 }}>
        Black Canary transforms your microphone audio into a synthetic voice on your device before it
        reaches the apps you use. Apps still receive your words and may keep the transformed audio and
        transcripts.
      </p>
    </main>
  );
}
