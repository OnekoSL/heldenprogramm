import { StrictMode } from "react";
import { fireEvent, render, screen, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type {
  Erstellungsschritt,
  WizardInitialisierungDto,
  WizardSnapshotDto,
} from "@heldenprogramm/contracts";
import sourceCatalog from "./sourceCatalog.json";
import capability from "../src-tauri/capabilities/default.json";
import App from "./App";

const { invokeMock, openUrlMock } = vi.hoisted(() => ({
  invokeMock: vi.fn(),
  openUrlMock: vi.fn(),
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: openUrlMock }));

const SCHRITTE: Array<[Erstellungsschritt, string]> = [
  ["konzept", "Konzept"],
  ["rasse", "Rasse"],
  ["kultur", "Kultur"],
  ["profession", "Profession"],
  ["eigenschaften-und-sozialstatus", "Eigenschaften & Sozialstatus"],
  [
    "vor-nachteile-und-sonderfertigkeiten",
    "Vor-/Nachteile & Sonderfertigkeiten",
  ],
  [
    "start-ap-fertigkeiten-zauber-und-alter",
    "Start-AP, Fertigkeiten, Zauber & Alter",
  ],
  ["abgeleitete-werte", "Abgeleitete Werte"],
  ["kampfwerte", "Kampfwerte"],
  ["ausruestung", "Ausrüstung"],
  ["persoenlichkeit", "Persönlichkeit"],
  ["abschluss", "Abschluss"],
];

function snapshot(): WizardSnapshotDto {
  const result = {
    regel_id: "gen-schritt-03-kultur",
    code: "AUSWAHL_FEHLT",
    schweregrad: "fehler",
    pfad: "/auswahlen/kultur",
    meldung: "Eine Kultur muss gewählt werden.",
    quelle: {
      quelle_id: "wdh3",
      buchseiten: [{ von: 32, bis: 33 }],
      pdf_seiten: [{ von: 34, bis: 35 }],
      hinweis: null,
    },
  } as const;
  return {
    heldenentwurf: {
      status: "entwurf",
      konzept: null,
      auswahlen: null,
      eigenschaften: null,
      sozialstatus: null,
      vorteile: null,
      nachteile: null,
      sonderfertigkeiten: [],
      gp_konto: { waehrung: "gp", startwert: 110, buchungen: [], saldo: 110 },
      ap_konto: null,
      talente: null,
      zauber: null,
      alter: null,
      abgeleitete_werte: null,
      kampfwerte: null,
      ausruestung: null,
      biografie: null,
    },
    schritte: SCHRITTE.map(([schritt, titel], index) => ({
      schritt,
      nummer: index + 1,
      titel,
      status: index === 0 ? "aktuell" : index === 2 ? "blockiert" : "offen",
      blockierende_anzahl: index === 2 ? 1 : 0,
      warnungen_anzahl: 0,
      hinweise_anzahl: 0,
    })),
    pruefergebnisse: [{ schritt: "kultur", ergebnis: result }],
    regelversion: "dsa-4.1-wdh3",
    paket_version: "0.1.0-alpha.1",
    schema_version: 2,
  } as unknown as WizardSnapshotDto;
}

function readyResponse(wizardSnapshot = snapshot()): WizardInitialisierungDto {
  return { status: "bereit", snapshot: wizardSnapshot };
}

function configureReady(wizardSnapshot = snapshot()) {
  invokeMock.mockImplementation((command: string) => {
    if (command === "get_app_info") {
      return Promise.resolve({
        name: "Heldenprogramm",
        version: "0.1.0-alpha.0",
      });
    }
    return Promise.resolve(readyResponse(wizardSnapshot));
  });
}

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
    openUrlMock.mockReset();
    const storage = new Map<string, string>();
    vi.stubGlobal("localStorage", {
      getItem: (key: string) => storage.get(key) ?? null,
      setItem: (key: string, value: string) => storage.set(key, value),
      removeItem: (key: string) => storage.delete(key),
      clear: () => storage.clear(),
      key: (index: number) => [...storage.keys()][index] ?? null,
      get length() {
        return storage.size;
      },
    });
    document.documentElement.removeAttribute("data-theme");
    vi.stubGlobal(
      "matchMedia",
      vi.fn().mockReturnValue({
        matches: false,
        addEventListener: vi.fn(),
        removeEventListener: vi.fn(),
      }),
    );
  });

  it("zeigt den Ladezustand und initialisiert unter StrictMode genau einmal", () => {
    invokeMock.mockImplementation((command: string) =>
      command === "get_app_info"
        ? Promise.resolve({ name: "Heldenprogramm", version: "0.1.0-alpha.0" })
        : new Promise(() => undefined),
    );

    renderApp();

    expect(screen.getByText("Regelpaket wird geprüft")).toBeVisible();
    expect(invokeMock).toHaveBeenCalledTimes(2);
    expect(invokeMock).toHaveBeenCalledWith("get_app_info");
    expect(invokeMock).toHaveBeenCalledWith("initialisiere_wizard");
  });

  it("zeigt zwölf erreichbare Schritte, Punkte und verständliche Leerzustände", async () => {
    configureReady();
    renderApp();

    const navigation = await screen.findByRole("navigation", {
      name: "Erstellungsschritte",
    });
    expect(within(navigation).getAllByRole("button")).toHaveLength(12);
    expect(screen.getByText("110", { selector: "strong" })).toBeVisible();
    expect(screen.getByText("Noch nicht verfügbar")).toBeVisible();
    expect(screen.getByText("Noch keine Auswahl")).toBeVisible();

    fireEvent.click(screen.getByRole("button", { name: "Weiter" }));
    expect(screen.getByRole("heading", { name: "Rasse" })).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Zurück" }));
    expect(screen.getByRole("heading", { name: "Konzept" })).toBeVisible();
  });

  it("öffnet vom Prüfergebnis den zugeordneten Schritt", async () => {
    configureReady();
    renderApp();

    fireEvent.click(
      await screen.findByRole("button", { name: "Zu Schritt 3" }),
    );
    expect(screen.getByRole("heading", { name: "Kultur" })).toBeVisible();
    expect(
      screen.getAllByText("Eine Kultur muss gewählt werden."),
    ).not.toHaveLength(0);
  });

  it("zeigt Einrichtungsfehler und versucht die Initialisierung erneut", async () => {
    invokeMock.mockImplementation((command: string) =>
      command === "get_app_info"
        ? Promise.resolve({ name: "Heldenprogramm", version: "0.1.0-alpha.0" })
        : Promise.resolve({
            status: "fehler",
            fehler: {
              code: "datei-fehlt",
              meldung: "Das Regelpaket fehlt.",
              pfaddetail: "J:\\regelwerk\\generated\\paket.rulepack.json",
            },
          }),
    );
    renderApp();

    expect(await screen.findByRole("alert")).toHaveTextContent(
      "Das Regelpaket fehlt.",
    );
    expect(screen.getByText(/paket\.rulepack\.json/)).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Erneut versuchen" }));
    expect(
      invokeMock.mock.calls.filter(
        ([command]) => command === "initialisiere_wizard",
      ),
    ).toHaveLength(2);
  });

  it("folgt zuerst dem System und speichert nur eine manuelle Theme-Auswahl", async () => {
    configureReady();
    renderApp();
    const select = await screen.findByRole("combobox", { name: "Darstellung" });

    expect(select).toHaveValue("system");
    expect(document.documentElement).toHaveAttribute("data-theme", "light");
    fireEvent.change(select, { target: { value: "dark" } });
    expect(localStorage.getItem("heldenprogramm.theme")).toBe("dark");
    expect(document.documentElement).toHaveAttribute("data-theme", "dark");
    fireEvent.change(select, { target: { value: "system" } });
    expect(localStorage.getItem("heldenprogramm.theme")).toBeNull();
  });

  it("öffnet ausschließlich den katalogisierten F-Shop-Link", async () => {
    configureReady();
    renderApp();

    const links = await screen.findAllByRole("button", {
      name: "Neuauflage im F-Shop ansehen",
    });
    fireEvent.click(links[0]);
    expect(openUrlMock).toHaveBeenCalledWith(
      sourceCatalog.sources.wdh3.shopUrl,
    );
  });

  it("verlinkt Liber Cantiones exakt und unbekannte Quellen gar nicht", async () => {
    const wizardSnapshot = snapshot();
    const base = wizardSnapshot.pruefergebnisse[0];
    wizardSnapshot.pruefergebnisse = [
      {
        ...base,
        ergebnis: {
          ...base.ergebnis,
          code: "ZAUBER_FEHLT",
          quelle: { ...base.ergebnis.quelle, quelle_id: "lc2" },
        },
      },
      {
        ...base,
        ergebnis: {
          ...base.ergebnis,
          code: "QUELLE_UNBEKANNT",
          quelle: { ...base.ergebnis.quelle, quelle_id: "private-notiz" },
        },
      },
    ];
    configureReady(wizardSnapshot);
    renderApp();

    const links = await screen.findAllByRole("button", {
      name: "Neuauflage im F-Shop ansehen",
    });
    expect(links).toHaveLength(1);
    fireEvent.click(links[0]);
    expect(openUrlMock).toHaveBeenCalledWith(sourceCatalog.sources.lc2.shopUrl);
    expect(screen.getAllByText(/private-notiz/)).not.toHaveLength(0);
  });

  it("hält Präsentationskatalog und Tauri-Allowlist exakt gleich", () => {
    const permission = capability.permissions.find(
      (entry) =>
        typeof entry !== "string" &&
        entry.identifier === "opener:allow-open-url",
    );
    expect(permission).not.toBeUndefined();
    if (typeof permission === "string" || permission === undefined) return;
    expect(permission.allow.map((entry) => entry.url).sort()).toEqual(
      Object.values(sourceCatalog.sources)
        .map((source) => source.shopUrl)
        .sort(),
    );
  });
});
