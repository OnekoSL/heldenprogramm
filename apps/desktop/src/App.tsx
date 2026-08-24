import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

interface AppInfoDto {
  name: string;
  version: string;
}

type AppInfoState =
  | { status: "loading" }
  | { status: "ready"; info: AppInfoDto }
  | { status: "error"; message: string };

function App() {
  const requestedAppInfo = useRef(false);
  const [appInfo, setAppInfo] = useState<AppInfoState>({ status: "loading" });

  useEffect(() => {
    if (requestedAppInfo.current) {
      return;
    }

    requestedAppInfo.current = true;
    invoke<AppInfoDto>("get_app_info")
      .then((info) => setAppInfo({ status: "ready", info }))
      .catch((error: unknown) => {
        const message = error instanceof Error ? error.message : String(error);
        setAppInfo({ status: "error", message });
      });
  }, []);

  return (
    <main className="app-shell">
      <section className="status-card" aria-labelledby="page-title">
        <p className="eyebrow">FND-003</p>
        <h1 id="page-title">Projektfundament bereit</h1>
        <p className="summary">
          Die lokale Desktop-Anwendung läuft mit React, Tauri und einem
          eigenständigen Rust-Kern.
        </p>

        <dl className="app-info" aria-live="polite">
          <div>
            <dt>Anwendung</dt>
            <dd>
              {appInfo.status === "ready"
                ? appInfo.info.name
                : "Wird geladen …"}
            </dd>
          </div>
          <div>
            <dt>Version</dt>
            <dd>
              {appInfo.status === "ready"
                ? appInfo.info.version
                : "Wird geladen …"}
            </dd>
          </div>
        </dl>

        {appInfo.status === "error" && (
          <p className="error" role="alert">
            Die Rust-Schnittstelle ist nicht erreichbar: {appInfo.message}
          </p>
        )}
      </section>
    </main>
  );
}

export default App;
