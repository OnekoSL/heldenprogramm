import { StrictMode } from "react";
import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type {
  Erstellungsschritt,
  HldAltbestand,
  HeldendateisitzungDto,
  WizardInitialisierungDto,
  WizardFormularDto,
  WizardSnapshotDto,
} from "@heldenprogramm/contracts";
import sourceCatalog from "./sourceCatalog.json";
import capability from "../src-tauri/capabilities/default.json";
import App from "./App";

const {
  invokeMock,
  openUrlMock,
  openMock,
  saveMock,
  messageMock,
  closeMock,
  onCloseRequestedMock,
} = vi.hoisted(() => ({
  invokeMock: vi.fn(),
  openUrlMock: vi.fn(),
  openMock: vi.fn(),
  saveMock: vi.fn(),
  messageMock: vi.fn(),
  closeMock: vi.fn(),
  onCloseRequestedMock: vi.fn().mockResolvedValue(() => undefined),
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));
vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    close: closeMock,
    onCloseRequested: onCloseRequestedMock,
  }),
}));
vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: openMock,
  save: saveMock,
  message: messageMock,
}));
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

const QUELLE = {
  quelle_id: "wdh3",
  buchseiten: [{ von: 1, bis: 1 }],
  pdf_seiten: [{ von: 2, bis: 2 }],
  hinweis: null,
};

function formular(schritt: Erstellungsschritt): WizardFormularDto {
  const option = { id: "referenz", anzeig_name: "Referenz", quelle: QUELLE };
  switch (schritt) {
    case "konzept":
      return { typ: "konzept", rolle: "", notizen: null, geschlecht: null };
    case "rasse":
      return { typ: "rasse", option, ausgewaehlt: false, wuerfe: [] };
    case "kultur":
      return {
        typ: "kultur",
        option,
        ausgewaehlt: false,
        wahlgruppen_id: "fernkampfwahl",
        fernkampf_optionen: [
          { ...option, id: "armbrust", anzeig_name: "Armbrust" },
        ],
        gewaehlte_fertigkeit: null,
      };
    case "profession":
      return { typ: "profession", option, ausgewaehlt: false };
    case "eigenschaften-und-sozialstatus":
      return {
        typ: "eigenschaften-und-sozialstatus",
        basiswerte: {},
        sozialstatus: null,
        minimum: 8,
        maximum: 14,
      };
    case "vor-nachteile-und-sonderfertigkeiten":
      return {
        typ: "vor-nachteile-und-sonderfertigkeiten",
        veteran: false,
        gebildet: null,
        veteran_option: { ...option, id: "veteran", anzeig_name: "Veteran" },
        gebildet_option: { ...option, id: "gebildet", anzeig_name: "Gebildet" },
      };
    case "start-ap-fertigkeiten-zauber-und-alter":
      return {
        typ: "start-ap-fertigkeiten-zauber-und-alter",
        grundgruppe: option,
        minimum: 16,
        maximum: 40,
        wurf: {
          id: "alter",
          titel: "Alter",
          anzahl: 1,
          seiten: 6,
          bonus: 15,
          aktuelle_ergebnisse: [],
        },
        alterswahl: null,
      };
    case "abgeleitete-werte":
      return { typ: "abgeleitete-werte", berechnet: false };
    case "kampfwerte":
      return { typ: "kampfwerte", bestaetigt: false };
    case "ausruestung":
      return { typ: "ausruestung", bestaetigt: false };
    case "persoenlichkeit":
      return {
        typ: "persoenlichkeit",
        name: "",
        aussehen: null,
        hintergrund: null,
        motivation: null,
      };
    case "abschluss":
      return { typ: "abschluss" };
  }
}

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
      formular: formular(schritt),
    })),
    pruefergebnisse: [{ schritt: "kultur", ergebnis: result }],
    regelversion: "dsa-4.1-wdh3",
    paket_version: "0.1.0-alpha.1",
    schema_version: 2,
    verworfene_folgeentscheidungen: [],
  } as unknown as WizardSnapshotDto;
}

function readyResponse(
  wizardSnapshot = snapshot(),
  datei: HeldendateisitzungDto = {
    dateiname: null,
    gebunden: false,
    ungespeichert: false,
    aus_sicherung: false,
    migrationen: [],
  },
): WizardInitialisierungDto {
  return {
    status: "bereit",
    snapshot: wizardSnapshot,
    datei,
  };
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
    openMock.mockReset();
    saveMock.mockReset();
    messageMock.mockReset();
    closeMock.mockReset();
    onCloseRequestedMock.mockReset();
    onCloseRequestedMock.mockResolvedValue(() => undefined);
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
    expect(screen.getByRole("textbox", { name: "Rolle" })).toBeVisible();

    fireEvent.click(
      screen.getByRole("button", { name: "Übernehmen und weiter" }),
    );
    expect(await screen.findByRole("heading", { name: "Rasse" })).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Zurück" }));
    expect(
      await screen.findByRole("heading", { name: "Konzept" }),
    ).toBeVisible();
  });

  it("öffnet vom Prüfergebnis den zugeordneten Schritt", async () => {
    configureReady();
    renderApp();

    fireEvent.click(
      await screen.findByRole("button", { name: "Zu Schritt 3" }),
    );
    expect(
      await screen.findByRole("heading", { name: "Kultur" }),
    ).toBeVisible();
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

  it("öffnet eine gewählte Heldendatei und übernimmt den Sitzungsnamen", async () => {
    configureReady();
    openMock.mockResolvedValue("J:\\Helden\\Alrik.held.json");
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_app_info") {
        return Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" });
      }
      if (command === "oeffne_heldendatei") {
        return Promise.resolve({
          status: "bereit",
          dokument: { art: "wizard", snapshot: snapshot() },
          datei: {
            dateiname: "Alrik.held.json",
            gebunden: true,
            ungespeichert: false,
            aus_sicherung: false,
            migrationen: [],
          },
        });
      }
      return Promise.resolve(readyResponse());
    });
    renderApp();

    fireEvent.click(await screen.findByRole("button", { name: "Öffnen" }));
    expect(await screen.findByText("Alrik.held.json")).toBeVisible();
    expect(invokeMock).toHaveBeenCalledWith("oeffne_heldendatei", {
      pfad: "J:\\Helden\\Alrik.held.json",
    });
  });

  it("speichert ungebundene Entwürfe über Speichern unter", async () => {
    configureReady();
    saveMock.mockResolvedValue("J:\\Helden\\Alrik.json");
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_app_info") {
        return Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" });
      }
      if (command === "speichere_heldendatei_unter") {
        return Promise.resolve({
          status: "bereit",
          dokument: { art: "wizard", snapshot: snapshot() },
          datei: {
            dateiname: "Alrik.held.json",
            gebunden: true,
            ungespeichert: false,
            aus_sicherung: false,
            migrationen: [],
          },
        });
      }
      return Promise.resolve(readyResponse());
    });
    renderApp();

    fireEvent.click(await screen.findByRole("button", { name: "Speichern" }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("speichere_heldendatei_unter", {
        pfad: "J:\\Helden\\Alrik.held.json",
      }),
    );
  });

  it("bietet eine geprüfte Sicherung bewusst als Rettungsstand an", async () => {
    configureReady();
    openMock.mockResolvedValue("J:\\Helden\\Alrik.held.json");
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_app_info") {
        return Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" });
      }
      if (command === "oeffne_heldendatei") {
        return Promise.resolve({
          status: "wiederherstellung-verfuegbar",
          fehler: {
            code: "datei-ungueltig",
            meldung: "Die Hauptdatei ist beschädigt.",
            pfaddetail: "J:\\Helden\\Alrik.held.json",
          },
          sicherungsname: "Alrik.held.json.bak",
        });
      }
      if (command === "oeffne_heldendatei_sicherung") {
        return Promise.resolve({
          status: "bereit",
          dokument: { art: "wizard", snapshot: snapshot() },
          datei: {
            dateiname: null,
            gebunden: false,
            ungespeichert: true,
            aus_sicherung: true,
            migrationen: [],
          },
        });
      }
      return Promise.resolve(readyResponse());
    });
    renderApp();

    fireEvent.click(await screen.findByRole("button", { name: "Öffnen" }));
    expect(await screen.findByText("Sicherung verfügbar")).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Sicherung öffnen" }));
    expect(await screen.findByText(/Ungespeichert/)).toBeVisible();
    expect(invokeMock).toHaveBeenCalledWith("oeffne_heldendatei_sicherung", {
      ursprungspfad: "J:\\Helden\\Alrik.held.json",
    });
  });

  it("verwirft ungespeicherte Änderungen nur nach ausdrücklicher Wahl", async () => {
    const dirty = {
      dateiname: "Alt.held.json",
      gebunden: true,
      ungespeichert: true,
      aus_sicherung: false,
      migrationen: [{ von: 2, nach: 3 }],
    } satisfies HeldendateisitzungDto;
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_app_info") {
        return Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" });
      }
      if (command === "erstelle_neuen_heldenentwurf") {
        return Promise.resolve({
          status: "bereit",
          dokument: { art: "wizard", snapshot: snapshot() },
          datei: {
            ...dirty,
            dateiname: null,
            gebunden: false,
            ungespeichert: false,
          },
        });
      }
      return Promise.resolve(readyResponse(snapshot(), dirty));
    });
    messageMock.mockResolvedValueOnce("Cancel").mockResolvedValueOnce("No");
    renderApp();

    expect(await screen.findByText(/von Format v2 migriert/)).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Neu" }));
    await waitFor(() => expect(messageMock).toHaveBeenCalledTimes(1));
    expect(invokeMock).not.toHaveBeenCalledWith("erstelle_neuen_heldenentwurf");

    fireEvent.click(screen.getByRole("button", { name: "Neu" }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("erstelle_neuen_heldenentwurf"),
    );
  });

  it("schützt ein beschädigtes Ziel und öffnet Speichern unter erneut", async () => {
    configureReady();
    saveMock
      .mockResolvedValueOnce("J:\\Helden\\kaputt.held.json")
      .mockResolvedValueOnce("J:\\Helden\\neu.held.json");
    messageMock.mockResolvedValue("Ok");
    let versuch = 0;
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_app_info") {
        return Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" });
      }
      if (command === "speichere_heldendatei_unter") {
        versuch += 1;
        if (versuch === 1) {
          return Promise.resolve({
            status: "fehler",
            fehler: {
              code: "ziel-nicht-gueltig",
              meldung: "Das Ziel ist beschädigt.",
              pfaddetail: "J:\\Helden\\kaputt.held.json",
            },
          });
        }
        return Promise.resolve({
          status: "bereit",
          dokument: { art: "wizard", snapshot: snapshot() },
          datei: {
            dateiname: "neu.held.json",
            gebunden: true,
            ungespeichert: false,
            aus_sicherung: false,
            migrationen: [],
          },
        });
      }
      return Promise.resolve(readyResponse());
    });
    renderApp();

    fireEvent.click(
      await screen.findByRole("button", { name: "Speichern unter" }),
    );
    await waitFor(() => expect(saveMock).toHaveBeenCalledTimes(2));
    expect(messageMock).toHaveBeenCalledWith(
      expect.stringContaining("nicht überschrieben"),
      expect.objectContaining({ kind: "warning" }),
    );
    expect(await screen.findByText("neu.held.json")).toBeVisible();
  });

  it("schützt das Schließen einer ungespeicherten Sitzung", async () => {
    const dirty = {
      dateiname: "Alt.held.json",
      gebunden: true,
      ungespeichert: true,
      aus_sicherung: false,
      migrationen: [],
    } satisfies HeldendateisitzungDto;
    let closeHandler:
      ((event: { preventDefault: () => void }) => Promise<void>) | undefined;
    onCloseRequestedMock.mockImplementation((handler) => {
      closeHandler = handler;
      return Promise.resolve(() => undefined);
    });
    invokeMock.mockImplementation((command: string) =>
      command === "get_app_info"
        ? Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" })
        : Promise.resolve(readyResponse(snapshot(), dirty)),
    );
    messageMock.mockResolvedValue("No");
    renderApp();
    await screen.findByText(/Ungespeichert/);
    await waitFor(() => expect(closeHandler).toBeDefined());
    const preventDefault = vi.fn();

    await closeHandler?.({ preventDefault });

    expect(preventDefault).toHaveBeenCalledOnce();
    expect(closeMock).toHaveBeenCalledOnce();
  });

  it("übernimmt einen vollständigen Schritt genau einmal in Rust", async () => {
    const ausgang = snapshot();
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_app_info") {
        return Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" });
      }
      if (command === "aktualisiere_wizard") {
        const neu = snapshot();
        neu.heldenentwurf.konzept = { rolle: "Handwerker", notizen: null };
        return Promise.resolve(
          readyResponse(neu, {
            dateiname: null,
            gebunden: false,
            ungespeichert: true,
            aus_sicherung: false,
            migrationen: [],
          }),
        );
      }
      return Promise.resolve(readyResponse(ausgang));
    });
    renderApp();
    fireEvent.change(await screen.findByRole("textbox", { name: "Rolle" }), {
      target: { value: "Handwerker" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Übernehmen" }));

    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("aktualisiere_wizard", {
        aenderung: {
          schritt: "konzept",
          rolle: "Handwerker",
          notizen: null,
          geschlecht: "divers",
        },
      }),
    );
    expect(
      invokeMock.mock.calls.filter(([name]) => name === "aktualisiere_wizard"),
    ).toHaveLength(1);
    expect(await screen.findByText(/Ungespeichert/)).toBeVisible();
  });

  it("navigiert nach dem Übernehmen ohne erneuten Entwurfsschutz weiter", async () => {
    const ausgang = snapshot();
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_app_info") {
        return Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" });
      }
      if (command === "aktualisiere_wizard") {
        const neu = snapshot();
        neu.schritte[0].status = "abgeschlossen";
        neu.schritte[1].status = "aktuell";
        return Promise.resolve(readyResponse(neu));
      }
      return Promise.resolve(readyResponse(ausgang));
    });
    renderApp();
    fireEvent.change(await screen.findByRole("textbox", { name: "Rolle" }), {
      target: { value: "Handwerker" },
    });
    fireEvent.click(
      screen.getByRole("button", { name: "Übernehmen und weiter" }),
    );

    expect(await screen.findByRole("heading", { name: "Rasse" })).toBeVisible();
    expect(messageMock).not.toHaveBeenCalled();
    expect(
      invokeMock.mock.calls.filter(([name]) => name === "aktualisiere_wizard"),
    ).toHaveLength(1);
  });

  it("schützt einen offenen Schrittentwurf beim Navigieren", async () => {
    configureReady();
    messageMock.mockResolvedValueOnce("Cancel");
    renderApp();
    fireEvent.change(await screen.findByRole("textbox", { name: "Rolle" }), {
      target: { value: "Handwerker" },
    });
    fireEvent.click(screen.getByRole("button", { name: /2Rasse/ }));
    await waitFor(() => expect(messageMock).toHaveBeenCalledOnce());
    expect(screen.getByRole("heading", { name: "Konzept" })).toBeVisible();

    messageMock.mockResolvedValueOnce("No");
    fireEvent.click(screen.getByRole("button", { name: /2Rasse/ }));
    expect(await screen.findByRole("heading", { name: "Rasse" })).toBeVisible();
  });

  it("behandelt vor Neu zuerst den Schrittentwurf und dann die Heldendatei", async () => {
    const dirty = {
      dateiname: null,
      gebunden: false,
      ungespeichert: true,
      aus_sicherung: false,
      migrationen: [],
    } satisfies HeldendateisitzungDto;
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_app_info") {
        return Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" });
      }
      if (command === "aktualisiere_wizard") {
        return Promise.resolve(readyResponse(snapshot(), dirty));
      }
      return Promise.resolve(readyResponse());
    });
    messageMock.mockResolvedValueOnce("Yes").mockResolvedValueOnce("No");
    renderApp();
    fireEvent.change(await screen.findByRole("textbox", { name: "Rolle" }), {
      target: { value: "Handwerker" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Neu" }));

    await waitFor(() => expect(messageMock).toHaveBeenCalledTimes(2));
    expect(invokeMock.mock.calls.map(([name]) => name)).toEqual(
      expect.arrayContaining([
        "aktualisiere_wizard",
        "erstelle_neuen_heldenentwurf",
      ]),
    );
  });

  it("würfelt clientseitig und hält die Ergebnisse bearbeitbar", async () => {
    const wizardSnapshot = snapshot();
    wizardSnapshot.schritte[0].status = "abgeschlossen";
    wizardSnapshot.schritte[1].status = "aktuell";
    wizardSnapshot.schritte[1].formular = {
      typ: "rasse",
      option: {
        id: "mittellaender",
        anzeig_name: "Mittelländer",
        quelle: QUELLE,
      },
      ausgewaehlt: false,
      wuerfe: [
        {
          id: "groesse",
          titel: "Größe",
          anzahl: 2,
          seiten: 20,
          bonus: 0,
          aktuelle_ergebnisse: [],
        },
      ],
    };
    vi.stubGlobal("crypto", {
      getRandomValues: vi.fn((werte: Uint32Array) => {
        werte[0] = 9;
        return werte;
      }),
    });
    configureReady(wizardSnapshot);
    renderApp();
    fireEvent.click(await screen.findByRole("button", { name: "Würfeln" }));
    const felder = screen.getAllByRole("spinbutton");
    expect(felder).toHaveLength(2);
    expect(felder[0]).toHaveValue(10);
    expect(felder[1]).toHaveValue(10);
    fireEvent.change(felder[1], { target: { value: "11" } });
    expect(felder[1]).toHaveValue(11);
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

  it("erlaubt nur die benötigten nativen Dateidialoge", () => {
    expect(capability.permissions).toEqual(
      expect.arrayContaining([
        "dialog:allow-open",
        "dialog:allow-save",
        "dialog:allow-message",
      ]),
    );
    expect(capability.permissions).not.toContain("fs:default");
  });

  it("importiert im eingeschränkten Modus einen Altbestand ohne Regelpaket", async () => {
    const altbestand = {
      id: "hld-neutral",
      herkunft: {
        archivdateiname: "neutral.hld",
        archiv_pruefsumme: "0".repeat(64),
        eintragsname: "held.xml",
        eintrag_pruefsumme: "1".repeat(64),
        xml_version: "5.5.3",
        legacy_key: "neutral",
        regelsysteme: ["DSA 4.1"],
      },
      xml_baum: {
        id: "xml-root",
        inhalt: {
          art: "element",
          name: { lokal: "held", namensraum: null },
          attribute: [],
          kinder: [],
        },
      },
      bereiche: [{ id: "stammdaten", titel: "Stammdaten", knoten_ids: [] }],
      importbericht: [],
    } as HldAltbestand;
    openMock.mockResolvedValue("J:\\Alt\\neutral.hld");
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_app_info")
        return Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" });
      if (command === "initialisiere_wizard")
        return Promise.resolve({
          status: "eingeschraenkt",
          grund: "Regelpaket fehlt.",
          datei: {
            dateiname: null,
            gebunden: false,
            ungespeichert: false,
            aus_sicherung: false,
            migrationen: [],
          },
        });
      if (command === "analysiere_hld_archiv")
        return Promise.resolve({
          status: "bereit",
          analyse: {
            archiv_pruefsumme: "0".repeat(64),
            eintraege: [
              {
                eintragsname: "held.xml",
                eintrag_pruefsumme: "1".repeat(64),
                importierbar: true,
                anzeigename: "Neutraler Held",
                xml_version: "5.5.3",
                legacy_key: "neutral",
                regelsysteme: ["DSA 4.1"],
                fehlercode: null,
                meldung: null,
              },
            ],
          },
        });
      if (command === "importiere_hld_eintrag")
        return Promise.resolve({
          status: "bereit",
          dokument: { art: "hld-altbestand", altbestand },
          datei: {
            dateiname: null,
            gebunden: false,
            ungespeichert: true,
            aus_sicherung: false,
            migrationen: [],
          },
        });
      throw new Error(`unerwarteter Befehl ${command}`);
    });
    renderApp();

    expect(
      await screen.findByText("Altbestände bleiben verfügbar"),
    ).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "HLD importieren" }));
    fireEvent.click(
      screen.getByRole("button", { name: "HLD-Archiv auswählen" }),
    );
    expect(await screen.findByText("Neutraler Held")).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Importieren" }));
    expect(
      await screen.findByRole("heading", { name: "HLD-Altbestand" }),
    ).toBeVisible();
    expect(screen.getByText(/Ungespeichert/)).toBeVisible();
    expect(invokeMock).toHaveBeenCalledWith(
      "importiere_hld_eintrag",
      expect.objectContaining({ pfad: "J:\\Alt\\neutral.hld" }),
    );
  });
});
