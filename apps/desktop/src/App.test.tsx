import { StrictMode } from "react";
import { render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import App from "./App";

const { invokeMock } = vi.hoisted(() => ({
  invokeMock: vi.fn(),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: invokeMock,
}));

function renderApp() {
  return render(
    <StrictMode>
      <App />
    </StrictMode>,
  );
}

describe("App", () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it("zeigt den Ladezustand und ruft die Rust-Schnittstelle genau einmal auf", () => {
    invokeMock.mockReturnValue(new Promise(() => undefined));

    renderApp();

    expect(screen.getAllByText("Wird geladen …")).toHaveLength(2);
    expect(invokeMock).toHaveBeenCalledOnce();
    expect(invokeMock).toHaveBeenCalledWith("get_app_info");
  });

  it("zeigt den von Rust gelieferten App-Namen und die Version", async () => {
    invokeMock.mockResolvedValue({
      name: "Heldenprogramm",
      version: "0.1.0-alpha.0",
    });

    renderApp();

    expect(await screen.findByText("Heldenprogramm")).toBeVisible();
    expect(screen.getByText("0.1.0-alpha.0")).toBeVisible();
    expect(invokeMock).toHaveBeenCalledOnce();
  });

  it("zeigt einen verständlichen Fehler der Rust-Schnittstelle", async () => {
    invokeMock.mockRejectedValue(new Error("IPC nicht erreichbar"));

    renderApp();

    expect(await screen.findByRole("alert")).toHaveTextContent(
      "Die Rust-Schnittstelle ist nicht erreichbar: IPC nicht erreichbar",
    );
    expect(invokeMock).toHaveBeenCalledOnce();
  });
});
