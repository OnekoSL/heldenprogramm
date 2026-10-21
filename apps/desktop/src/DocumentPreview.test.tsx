import { StrictMode, useState } from "react";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { AusgabeoptionenDto } from "@heldenprogramm/contracts";
import { DocumentPreview } from "./DocumentPreview";
import { DEFAULT_OUTPUT_OPTIONS } from "./outputModel";

const { invokeMock, saveMock, messageMock } = vi.hoisted(() => ({
  invokeMock: vi.fn(),
  saveMock: vi.fn(),
  messageMock: vi.fn(),
}));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));
vi.mock("./nativeDialogs", () => ({ save: saveMock, message: messageMock }));
let options: AusgabeoptionenDto;
let counter: number;
function Preview({ hero = "held-1" }: { hero?: string }) {
  const [o, setO] = useState(DEFAULT_OUTPUT_OPTIONS);
  return (
    <DocumentPreview
      options={o}
      onOptions={setO}
      onBack={vi.fn()}
      heroRevision={hero}
    />
  );
}
beforeEach(() => {
  vi.clearAllMocks();
  counter = 0;
  options = DEFAULT_OUTPUT_OPTIONS;
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      disconnect() {}
    },
  );
  URL.createObjectURL = vi.fn(() => "blob:neutral");
  URL.revokeObjectURL = vi.fn();
  saveMock.mockResolvedValue(null);
  messageMock.mockResolvedValue("Yes");
  invokeMock.mockImplementation(
    async (command: string, args: Record<string, unknown>) => {
      if (command === "starte_ausgabe") {
        options = args.optionen as AusgabeoptionenDto;
        return String(++counter);
      }
      if (command === "ausgabestatus")
        return {
          status: "bereit",
          auftrag: {
            id: args.id,
            revision: "1",
            optionen: options,
            dateiname: "Held-Neutral.pdf",
            pdf_sha256: "a".repeat(64),
            seiten: [
              { nummer: 1, breite_mm: 210, hoehe_mm: 297 },
              { nummer: 2, breite_mm: 210, hoehe_mm: 297 },
            ],
          },
        };
      if (command === "ausgabeseite")
        return new Uint8Array([137, 80, 78, 71]).buffer;
      if (command === "pdf_speicherziel")
        return { token: "ziel", vorhanden: true };
      if (command === "pdf_speichern") return "gespeichert";
      if (command === "pdf_drucken") return "abgebrochen";
      return undefined;
    },
  );
});

describe("Unveränderlicher PDF-Ausgabestand", () => {
  it("behält mindestens einen Abschnitt und lässt die Reihenfolge über Schaltflächen ändern", async () => {
    render(<Preview />);
    await waitFor(() =>
      expect(
        screen.getByRole("button", { name: "PDF speichern" }),
      ).toBeEnabled(),
    );
    fireEvent.click(screen.getByRole("button", { name: "Besitz nach oben" }));
    fireEvent.click(screen.getByLabelText("Stammdaten"));
    fireEvent.click(screen.getByLabelText("Talente"));
    fireEvent.click(screen.getByLabelText("Kampf"));
    expect(screen.getByLabelText("Besitz")).toBeDisabled();
    fireEvent.click(
      screen.getByRole("button", { name: "Vorschau aktualisieren" }),
    );
    await waitFor(() => expect(options.abschnitte).toEqual(["besitz"]));
  });
  it("sperrt Ausgabe nach Optionsänderung bis zur neuen Vorschau", async () => {
    render(<Preview />);
    await waitFor(() =>
      expect(
        screen.getByRole("button", { name: "PDF speichern" }),
      ).toBeEnabled(),
    );
    fireEvent.click(screen.getByLabelText("Ausführliche Quellen"));
    expect(
      screen.getByRole("button", { name: "PDF speichern" }),
    ).toBeDisabled();
    expect(screen.getByRole("button", { name: "Drucken …" })).toBeDisabled();
    fireEvent.click(
      screen.getByRole("button", { name: "Vorschau aktualisieren" }),
    );
    await waitFor(() =>
      expect(
        screen.getByRole("button", { name: "PDF speichern" }),
      ).toBeEnabled(),
    );
    expect(options.pdf.quellenanhang).toBe(true);
    expect(invokeMock).toHaveBeenCalledWith("freigeben_ausgabe", { id: "1" });
  });
  it("speichert nur nach Dialog und ausdrücklicher Überschreibbestätigung", async () => {
    saveMock.mockResolvedValue("J:\\neutral.pdf");
    render(<Preview />);
    await waitFor(() =>
      expect(
        screen.getByRole("button", { name: "PDF speichern" }),
      ).toBeEnabled(),
    );
    fireEvent.click(screen.getByRole("button", { name: "PDF speichern" }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("pdf_speichern", {
        id: "1",
        token: "ziel",
        ueberschreiben: true,
      }),
    );
    expect(messageMock).toHaveBeenCalledOnce();
    expect(
      invokeMock.mock.calls.some(([c]) =>
        String(c).startsWith("speichere_helden"),
      ),
    ).toBe(false);
  });
  it("verändert bei abgebrochenem Speicherdialog keine Datei", async () => {
    render(<Preview />);
    await waitFor(() =>
      expect(
        screen.getByRole("button", { name: "PDF speichern" }),
      ).toBeEnabled(),
    );
    fireEvent.click(screen.getByRole("button", { name: "PDF speichern" }));
    await waitFor(() => expect(saveMock).toHaveBeenCalledOnce());
    expect(invokeMock.mock.calls.some(([c]) => c === "pdf_speichern")).toBe(
      false,
    );
  });
  it("kennzeichnet Heldenänderungen und gibt Aufträge beim Verlassen frei", async () => {
    const view = render(<Preview />);
    await waitFor(() =>
      expect(screen.getByRole("button", { name: "Drucken …" })).toBeEnabled(),
    );
    view.rerender(<Preview hero="held-geaendert" />);
    expect(screen.getByRole("button", { name: "Drucken …" })).toBeDisabled();
    view.unmount();
    expect(invokeMock).toHaveBeenCalledWith("freigeben_ausgabe", { id: "1" });
  });
  it("behandelt StrictMode und native Druckdialog-Abbrüche", async () => {
    render(
      <StrictMode>
        <Preview />
      </StrictMode>,
    );
    await waitFor(() =>
      expect(screen.getByRole("button", { name: "Drucken …" })).toBeEnabled(),
    );
    fireEvent.keyDown(window, { key: "p", ctrlKey: true });
    await screen.findByText("Druck abgebrochen.");
    expect(
      invokeMock.mock.calls.filter(([c]) => c === "pdf_drucken"),
    ).toHaveLength(1);
  });
});
