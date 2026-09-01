import React from "react";
import ReactDOM from "react-dom/client";

async function starteAnwendung() {
  if (import.meta.env.MODE === "e2e") {
    await import("@wdio/tauri-plugin");
  }
  const { default: App } = await import("./App");

  ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <React.StrictMode>
      <App />
    </React.StrictMode>,
  );
}

void starteAnwendung();
