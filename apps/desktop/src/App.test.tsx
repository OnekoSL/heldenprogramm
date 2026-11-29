import { StrictMode } from "react";
import {
  act,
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
  WizardPaketformularDto,
  WizardVorschauAntwortDto,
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
  destroyMock,
  onCloseRequestedMock,
  listenMock,
} = vi.hoisted(() => ({
  invokeMock: vi.fn(),
  openUrlMock: vi.fn(),
  openMock: vi.fn(),
  saveMock: vi.fn(),
  messageMock: vi.fn(),
  destroyMock: vi.fn(),
  onCloseRequestedMock: vi.fn().mockResolvedValue(() => undefined),
  listenMock: vi.fn().mockResolvedValue(() => undefined),
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));
vi.mock("@tauri-apps/api/event", () => ({ listen: listenMock }));
vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    destroy: destroyMock,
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
        basiswerte: { MU: 8, KL: 8, IN: 8, CH: 8, FF: 8, GE: 8, KO: 8, KK: 8 },
        sozialstatus: null,
        eigenschaft_minimum: 8,
        eigenschaft_maximum: 14,
        eigenschaftssumme_maximum: 100,
        sozialstatus_minimum: 5,
        sozialstatus_maximum: 10,
      };
    case "vor-nachteile-und-sonderfertigkeiten":
      return {
        typ: "vor-nachteile-und-sonderfertigkeiten",
        punktnachteile: [],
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
      return { typ: "kampfwerte", bestaetigt: false, angebote: [] };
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
): Extract<WizardInitialisierungDto, { status: "bereit" }> {
  return {
    status: "bereit",
    snapshot: wizardSnapshot,
    datei,
  };
}

function configureReady(wizardSnapshot = snapshot()) {
  invokeMock.mockImplementation((command: string) => {
    if (command === "mcp_status")
      return Promise.resolve({ aktiv: false, konfiguration: null });
    if (command === "get_app_info") {
      return Promise.resolve({
        name: "Heldenprogramm",
        version: "0.1.0",
      });
    }
    return Promise.resolve(readyResponse(wizardSnapshot));
  });
}

function entwurfOhneProfession(): WizardSnapshotDto {
  const start = snapshot();
  start.sitzungsrevision = "7";
  start.schritte[0].status = "abgeschlossen";
  start.schritte[3].status = "aktuell";
  start.schritte[3].formular = {
    typ: "paketauswahl",
    formular: {
      kataloghinweis: null,
      bereich: "profession",
      varianten: [],
      gebundene_varianten: [],
      wahlgruppen: [],
      wuerfe: [],
      voraussetzungen: [],
      wirkungen: [],
      gp_kosten: null,
      freigaben: [],
      optionen: [
        {
          schluessel: { katalogart: "profession", id: "pruefberuf" },
          anzeig_name: "Prüfberuf",
          kategorie: "Berufe",
          suchbegriffe: [],
          basis_id: null,
          kosten_gp: 0,
          status: "passend",
          gruende: [],
          quelle: QUELLE,
        },
      ],
      aktuelle_auswahl: {
        bereich: "profession",
        eintrag: null,
        varianten: [],
        paketwahlen: [],
        wuerfe: {},
        freigaben: [],
      },
    },
  };
  return start;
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
    listenMock.mockReset();
    listenMock.mockResolvedValue(() => undefined);
    invokeMock.mockReset();
    openUrlMock.mockReset();
    openMock.mockReset();
    saveMock.mockReset();
    messageMock.mockReset();
    destroyMock.mockReset();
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

  it("zeigt freies Grundalter ohne Obergrenze und das ausgewertete Startalter", async () => {
    const stand = snapshot();
    const schritt = stand.schritte.find(
      (wert) => wert.schritt === "start-ap-fertigkeiten-zauber-und-alter",
    );
    if (schritt?.formular.typ !== "start-ap-fertigkeiten-zauber-und-alter")
      throw new Error("Altersformular fehlt");
    schritt.formular.maximum = null;
    schritt.formular.wurf.seiten = 3;
    schritt.formular.alterswahl = { art: "frei", alter: 30 };
    stand.heldenentwurf.alter = {
      grundgruppe: {
        status: "aufgeloest",
        katalogart: "altersgrundgruppe",
        id: schritt.formular.grundgruppe.id,
        anzeig_name: schritt.formular.grundgruppe.anzeig_name,
        katalogversion: "0.1.0",
        quelle: schritt.formular.grundgruppe.quelle,
      },
      minimum: 16,
      maximum: 18,
      zufallsformel: "1W3+15",
      wahl: { art: "frei", alter: 30 },
      modifikatoren: [],
      endalter: 33,
    };
    configureReady(stand);
    render(<App />);
    fireEvent.click(
      await screen.findByRole("button", {
        name: /Start-AP, Fertigkeiten, Zauber & Alter/,
      }),
    );
    const grundalter = await screen.findByRole("spinbutton", {
      name: "Grundalter",
    });
    expect(grundalter.getAttribute("min")).toBe("16");
    expect(grundalter.getAttribute("max")).toBeNull();
    expect(screen.getByText("33", { selector: "strong" })).toBeTruthy();

    fireEvent.click(screen.getByRole("radio", { name: "Alter würfeln" }));
    expect(screen.getByRole("spinbutton").getAttribute("max")).toBe("3");
  });

  const sendeMcpStand = async (stand: WizardSnapshotDto) => {
    const callback = listenMock.mock.calls
      .filter(([name]) => name === "mcp-held-geaendert")
      .slice(-1)[0]?.[1] as (event: {
      payload: {
        status: "bereit";
        snapshot: WizardSnapshotDto;
        datei: HeldendateisitzungDto;
      };
    }) => void;
    expect(callback).toBeDefined();
    await act(async () =>
      callback({
        payload: {
          status: "bereit",
          snapshot: stand,
          datei: {
            dateiname: null,
            gebunden: false,
            ungespeichert: true,
            aus_sicherung: false,
            migrationen: [],
          },
        },
      }),
    );
  };

  const mitRolle = (
    basis: WizardSnapshotDto,
    revision: string,
    rolle: string,
  ) => {
    const neu = structuredClone(basis);
    neu.sitzungsrevision = revision;
    neu.schritte[0].formular = {
      typ: "konzept",
      rolle,
      geschlecht: "divers",
      notizen: null,
    };
    return neu;
  };

  it("zeigt MCP-Änderungen sofort und ignoriert verspätete ältere Stände", async () => {
    const start = mitRolle(snapshot(), "1", "Ausgangsheld");
    configureReady(start);
    renderApp();
    await screen.findByRole("textbox", { name: "Rolle" });
    await sendeMcpStand(mitRolle(start, "3", "KI-Held"));
    expect(screen.getByRole("textbox", { name: "Rolle" })).toHaveValue(
      "KI-Held",
    );
    await sendeMcpStand(mitRolle(start, "2", "Veralteter Stand"));
    expect(screen.getByRole("textbox", { name: "Rolle" })).toHaveValue(
      "KI-Held",
    );
    expect(screen.getByText(/Ungespeichert/)).toBeVisible();
  });

  it("erhält offene Eingaben bei MCP-Änderungen und verhindert veraltetes Übernehmen", async () => {
    const start = mitRolle(snapshot(), "1", "Ausgangsheld");
    configureReady(start);
    renderApp();
    const rolle = await screen.findByRole("textbox", { name: "Rolle" });
    fireEvent.change(rolle, { target: { value: "Mein offener Entwurf" } });
    await sendeMcpStand(mitRolle(start, "2", "KI-Held"));
    expect(rolle).toHaveValue("Mein offener Entwurf");
    expect(
      screen.getByText("Der Held wurde inzwischen geändert"),
    ).toBeVisible();
    fireEvent.click(
      screen.getByRole("button", { name: "Übernehmen und weiter" }),
    );
    expect(
      invokeMock.mock.calls.some(([name]) => name === "aktualisiere_wizard"),
    ).toBe(false);
    fireEvent.click(
      screen.getByRole("button", {
        name: "Formular auf aktuellen Stand setzen",
      }),
    );
    expect(rolle).toHaveValue("KI-Held");
  });

  it("aktiviert und trennt die KI-Verbindung mit den angezeigten Einstellungen", async () => {
    const stand = snapshot();
    const konfiguration = JSON.stringify({
      mcpServers: { heldenprogramm: { command: "node" } },
    });
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_app_info")
        return Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" });
      if (command === "mcp_starten")
        return Promise.resolve({ aktiv: true, konfiguration });
      if (command === "mcp_status" || command === "mcp_trennen")
        return Promise.resolve({ aktiv: false, konfiguration: null });
      return Promise.resolve(readyResponse(stand));
    });
    renderApp();
    fireEvent.click(await screen.findByText("KI-Steuerung · Aus"));
    fireEvent.click(
      screen.getByRole("button", { name: "KI-Steuerung aktivieren" }),
    );
    expect(await screen.findByDisplayValue(konfiguration)).toBeVisible();
    fireEvent.click(
      screen.getByRole("button", { name: "KI-Verbindung trennen" }),
    );
    await waitFor(() =>
      expect(screen.queryByDisplayValue(konfiguration)).not.toBeInTheDocument(),
    );
  });

  it("erhält offene Eingaben auch bei einer nach dem MCP-Ereignis eintreffenden UI-Antwort", async () => {
    const start = mitRolle(snapshot(), "1", "Ausgangsheld");
    const alt = mitRolle(start, "2", "Meine Änderung");
    let abschliessen: (value: unknown) => void = () => undefined;
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_app_info")
        return Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" });
      if (command === "mcp_status")
        return Promise.resolve({ aktiv: false, konfiguration: null });
      if (command === "aktualisiere_wizard")
        return new Promise((resolve) => {
          abschliessen = resolve;
        });
      return Promise.resolve(readyResponse(start));
    });
    renderApp();
    const rolle = await screen.findByRole("textbox", { name: "Rolle" });
    fireEvent.change(rolle, { target: { value: "Meine Änderung" } });
    fireEvent.click(
      screen.getByRole("button", { name: "Übernehmen und weiter" }),
    );
    await sendeMcpStand(mitRolle(start, "3", "Neuester KI-Stand"));
    await act(async () =>
      abschliessen({
        status: "bereit",
        snapshot: alt,
        datei: readyResponse(start).datei,
      }),
    );
    expect(rolle).toHaveValue("Meine Änderung");
    expect(
      screen.getByRole("button", {
        name: "Formular auf aktuellen Stand setzen",
      }),
    ).toBeVisible();
    fireEvent.click(
      screen.getByRole("button", {
        name: "Formular auf aktuellen Stand setzen",
      }),
    );
    expect(rolle).toHaveValue("Neuester KI-Stand");
  });

  it("zeigt den Ladezustand und initialisiert unter StrictMode genau einmal", () => {
    invokeMock.mockImplementation((command: string) =>
      command === "get_app_info"
        ? Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" })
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

  it("erhält Würfelfelder und zeigt nur Ergebnisse der aktuellen Paketvorschau", async () => {
    const start = snapshot();
    start.sitzungsrevision = "7";
    const schluessel = { katalogart: "rasse" as const, id: "pruefrasse" };
    const f: WizardPaketformularDto = {
      kataloghinweis: null,
      bereich: "rasse",
      varianten: [],
      gebundene_varianten: [],
      wahlgruppen: [],
      wuerfe: [],
      voraussetzungen: [],
      wirkungen: [],
      gp_kosten: 0,
      freigaben: [],
      optionen: [
        {
          schluessel,
          anzeig_name: "Prüfrasse",
          kategorie: "Rassen",
          suchbegriffe: [],
          basis_id: null,
          kosten_gp: 0,
          status: "passend",
          gruende: [],
          quelle: QUELLE,
        },
      ],
      aktuelle_auswahl: {
        bereich: "rasse",
        eintrag: null,
        varianten: [],
        paketwahlen: [],
        wuerfe: {},
        freigaben: [],
      },
    };
    start.schritte[1].formular = { typ: "paketauswahl", formular: f };
    const vorschau = structuredClone(start);
    vorschau.schritte[1].formular = {
      typ: "paketauswahl",
      formular: {
        ...f,
        aktuelle_auswahl: { ...f.aktuelle_auswahl, eintrag: schluessel },
        wuerfe: ["augenfarbe", "haarfarbe", "groesse"].map((id) => ({
          id,
          titel: id,
          anzahl: id === "groesse" ? 2 : 1,
          seiten: 20,
          bonus: 0,
          aktuelle_ergebnisse: [],
        })),
      },
    };
    let anfragen = 0;
    let beantworteVorschau:
      ((antwort: WizardVorschauAntwortDto) => void) | null = null;
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_app_info")
        return Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" });
      if (command === "vorschau_wizard") {
        return anfragen++ === 0
          ? Promise.resolve({
              status: "bereit",
              basisrevision: "7",
              snapshot: vorschau,
            })
          : new Promise<WizardVorschauAntwortDto>((resolve) => {
              beantworteVorschau = resolve;
            });
      }
      return Promise.resolve(readyResponse(start));
    });
    renderApp();
    const navigation = await screen.findByRole("navigation", {
      name: "Erstellungsschritte",
    });
    fireEvent.click(within(navigation).getAllByRole("button")[1]);
    fireEvent.click(await screen.findByRole("radio", { name: /Prüfrasse/ }));
    const felder = await screen.findAllByRole("spinbutton", { name: "Wurf 1" });
    felder[0].focus();
    fireEvent.change(felder[0], { target: { value: "11" } });
    expect(screen.getAllByRole("spinbutton", { name: "Wurf 1" })[0]).toBe(
      felder[0],
    );
    expect(felder[0]).toHaveFocus();
    fireEvent.change(felder[1], { target: { value: "1" } });
    fireEvent.change(felder[2], { target: { value: "10" } });
    fireEvent.change(screen.getByRole("spinbutton", { name: "Wurf 2" }), {
      target: { value: "12" },
    });
    expect(felder[0]).toHaveValue(11);
    expect(felder[1]).toHaveValue(1);
    expect(felder[2]).toHaveValue(10);
    await waitFor(() =>
      expect(invokeMock).toHaveBeenLastCalledWith(
        "vorschau_wizard",
        expect.objectContaining({
          aenderung: expect.objectContaining({
            auswahl: expect.objectContaining({
              wuerfe: { augenfarbe: [11], haarfarbe: [1], groesse: [10, 12] },
            }),
          }),
        }),
      ),
    );
    const berechnet = structuredClone(vorschau);
    berechnet.heldenentwurf.aussehen = {
      wuerfe: [
        { tabelle_id: "augenfarbe", ergebnisse: [11] },
        { tabelle_id: "haarfarbe", ergebnisse: [1] },
        { tabelle_id: "groesse", ergebnisse: [10, 12] },
      ],
      tabellenwerte: { augenfarbe: "Prüfgrün", haarfarbe: "Prüfrot" },
      groesse_cm: 179,
      gewicht_stein: 79,
    };
    await act(async () => {
      beantworteVorschau?.({
        status: "bereit",
        basisrevision: "7",
        snapshot: berechnet,
      });
    });
    expect(
      screen.getByRole("status", { name: "Ergebnis augenfarbe" }),
    ).toHaveTextContent("Ergebnis: Prüfgrün");
    const haarfarbe = screen.getByRole("status", {
      name: "Ergebnis haarfarbe",
    });
    const groesse = screen.getByRole("status", { name: "Ergebnis groesse" });
    expect(haarfarbe).toHaveTextContent("Ergebnis: Prüfrot");
    expect(groesse).toHaveTextContent("Ergebnis: 179 cm");

    fireEvent.change(felder[1], { target: { value: "2" } });
    expect(haarfarbe).toHaveTextContent("Ergebnis: –");
    const neuBerechnet = structuredClone(berechnet);
    neuBerechnet.heldenentwurf.aussehen!.wuerfe[1].ergebnisse = [2];
    neuBerechnet.heldenentwurf.aussehen!.tabellenwerte.haarfarbe = "Prüfblond";
    await act(async () => {
      beantworteVorschau?.({
        status: "bereit",
        basisrevision: "7",
        snapshot: neuBerechnet,
      });
    });
    expect(haarfarbe).toHaveTextContent("Ergebnis: Prüfblond");
    expect(felder[0]).toHaveFocus();

    const zufall = vi
      .spyOn(crypto, "getRandomValues")
      .mockImplementation((werte) => {
        if (werte instanceof Uint32Array) werte.fill(4);
        return werte;
      });
    try {
      fireEvent.click(
        within(screen.getByRole("group", { name: "haarfarbe" })).getByRole(
          "button",
          { name: "Würfeln" },
        ),
      );
      expect(felder[1]).toHaveValue(5);
      expect(haarfarbe).toHaveTextContent("Ergebnis: –");
      const gewuerfelt = structuredClone(neuBerechnet);
      gewuerfelt.heldenentwurf.aussehen!.wuerfe[1].ergebnisse = [5];
      gewuerfelt.heldenentwurf.aussehen!.tabellenwerte.haarfarbe = "Prüfbraun";
      await act(async () => {
        beantworteVorschau?.({
          status: "bereit",
          basisrevision: "7",
          snapshot: gewuerfelt,
        });
      });
      expect(haarfarbe).toHaveTextContent("Ergebnis: Prüfbraun");
    } finally {
      zufall.mockRestore();
    }

    fireEvent.change(screen.getByRole("spinbutton", { name: "Wurf 2" }), {
      target: { value: "" },
    });
    expect(groesse).toHaveTextContent("Ergebnis: –");
    expect(felder[0]).toHaveValue(11);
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
        ? Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" })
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

  it.each(["Speichern", "Speichern unter"])(
    "%s bewahrt einen Entwurf bei unveränderter leerer Professionsauswahl",
    async (aktion) => {
      const start = entwurfOhneProfession();
      const datei = {
        dateiname: "Teilheld.held.json",
        gebunden: true,
        ungespeichert: true,
        aus_sicherung: false,
        migrationen: [],
      } satisfies HeldendateisitzungDto;
      saveMock.mockResolvedValue("J:\\Helden\\Kopie.held.json");
      invokeMock.mockImplementation((command: string) => {
        if (command === "get_app_info")
          return Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" });
        if (command === "vorschau_wizard" || command === "aktualisiere_wizard")
          return Promise.resolve({
            status: "fehler",
            fehler: { meldung: "Bitte einen Eintrag wählen." },
          });
        if (
          command === "speichere_heldendatei" ||
          command === "speichere_heldendatei_unter"
        )
          return Promise.resolve({
            status: "bereit",
            dokument: { art: "wizard", snapshot: start },
            datei: { ...datei, ungespeichert: false },
          });
        return Promise.resolve(readyResponse(start, datei));
      });
      renderApp();
      expect(
        await screen.findByRole("heading", { name: "Profession" }),
      ).toBeVisible();
      expect(
        screen.getByRole("radio", { name: /Prüfberuf/ }),
      ).not.toBeChecked();

      fireEvent.click(screen.getByRole("button", { name: aktion }));

      await waitFor(() =>
        expect(invokeMock).toHaveBeenCalledWith(
          aktion === "Speichern"
            ? "speichere_heldendatei"
            : "speichere_heldendatei_unter",
          ...(aktion === "Speichern"
            ? []
            : [{ pfad: "J:\\Helden\\Kopie.held.json" }]),
        ),
      );
      expect(
        invokeMock.mock.calls.filter(([name]) =>
          ["vorschau_wizard", "aktualisiere_wizard"].includes(name as string),
        ),
      ).toHaveLength(0);
      expect(
        screen.queryByText("Bitte einen Eintrag wählen."),
      ).not.toBeInTheDocument();
      expect(
        screen.getByRole("radio", { name: /Prüfberuf/ }),
      ).not.toBeChecked();
    },
  );

  it("blockiert Speichern weiter bei einer geänderten ungültigen Professionsauswahl", async () => {
    const start = entwurfOhneProfession();
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_app_info")
        return Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" });
      if (command === "vorschau_wizard")
        return Promise.resolve({
          status: "fehler",
          fehler: {
            meldung: "Die gewählte Profession benötigt eine Pflichtwahl.",
          },
        });
      return Promise.resolve(readyResponse(start));
    });
    renderApp();
    fireEvent.click(await screen.findByRole("radio", { name: /Prüfberuf/ }));
    await screen.findByText(
      "Die gewählte Profession benötigt eine Pflichtwahl.",
    );
    const vorschauenVorSpeichern = invokeMock.mock.calls.filter(
      ([name]) => name === "vorschau_wizard",
    ).length;

    fireEvent.click(screen.getByRole("button", { name: "Speichern" }));

    await waitFor(() =>
      expect(
        invokeMock.mock.calls.filter(([name]) => name === "vorschau_wizard"),
      ).toHaveLength(vorschauenVorSpeichern + 1),
    );
    expect(invokeMock).toHaveBeenLastCalledWith("vorschau_wizard", {
      basisrevision: "7",
      aenderung: {
        schritt: "paketauswahl",
        auswahl: expect.objectContaining({
          eintrag: { katalogart: "profession", id: "pruefberuf" },
        }),
      },
    });
    expect(
      invokeMock.mock.calls.filter(([name]) =>
        [
          "aktualisiere_wizard",
          "speichere_heldendatei",
          "speichere_heldendatei_unter",
        ].includes(name as string),
      ),
    ).toHaveLength(0);
    expect(saveMock).not.toHaveBeenCalled();
    expect(screen.getByRole("radio", { name: /Prüfberuf/ })).toBeChecked();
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
    await screen.findByRole("textbox", { name: "Rolle" });
    await waitFor(() => expect(closeHandler).toBeDefined());
    const preventDefault = vi.fn();

    await closeHandler?.({ preventDefault });

    expect(preventDefault).toHaveBeenCalledOnce();
    expect(destroyMock).toHaveBeenCalledOnce();
  });

  it("zeigt acht Startwerte und verwendet getrennte Grenzen für Eigenschaften und SO", async () => {
    configureReady();
    renderApp();
    fireEvent.click(
      await screen.findByRole("button", { name: /5Eigenschaften/ }),
    );
    for (const name of ["MU", "KL", "IN", "CH", "FF", "GE", "KO", "KK"]) {
      const input = await screen.findByRole("spinbutton", { name });
      expect(input).toHaveValue(8);
      expect(input).toHaveAttribute("min", "8");
      expect(input).toHaveAttribute("max", "14");
      expect(input).toHaveAttribute("step", "1");
    }
    expect(screen.getByText(/Eigenschaftssumme:/)).toHaveTextContent(
      "64 / 100",
    );
    const so = screen.getByRole("spinbutton", { name: "Sozialstatus" });
    expect(so).toHaveValue(5);
    expect(so).toHaveAttribute("min", "5");
    expect(so).toHaveAttribute("max", "10");
    const mu = screen.getByRole("spinbutton", {
      name: "MU",
    }) as HTMLInputElement;
    fireEvent.change(mu, { target: { value: "10" } });
    mu.stepUp();
    expect(mu).toHaveValue(11);
    mu.stepUp(10);
    expect(mu).toHaveValue(14);
    mu.stepDown(20);
    expect(mu).toHaveValue(8);
    fireEvent.change(mu, { target: { value: "15" } });
    expect(mu).toBeInvalid();
  });

  it("erhält geladene Eigenschaftswerte bei Rücknavigation und zeigt Budgetüberschreitungen", async () => {
    const loaded = snapshot();
    const fields = loaded.schritte[4].formular;
    if (fields.typ !== "eigenschaften-und-sozialstatus")
      throw new Error("Falsches Formular");
    fields.basiswerte.MU = 14;
    configureReady(loaded);
    renderApp();
    fireEvent.click(
      await screen.findByRole("button", { name: /5Eigenschaften/ }),
    );
    expect(await screen.findByRole("spinbutton", { name: "MU" })).toHaveValue(
      14,
    );
    fireEvent.click(screen.getByRole("button", { name: /1Konzept/ }));
    await screen.findByRole("heading", { name: "Konzept" });
    fireEvent.click(screen.getByRole("button", { name: /5Eigenschaften/ }));
    expect(await screen.findByRole("spinbutton", { name: "MU" })).toHaveValue(
      14,
    );
    for (const name of ["KL", "IN", "CH", "FF", "GE", "KO", "KK"]) {
      fireEvent.change(screen.getByRole("spinbutton", { name }), {
        target: { value: "14" },
      });
    }
    expect(screen.getByText(/Eigenschaftssumme:/)).toHaveTextContent(
      "112 / 100",
    );
    expect(screen.getByRole("alert")).toHaveTextContent("höchstens 100");
  });

  it("beendet einen unveränderten Entwurf mit der erlaubten Fensteraktion", async () => {
    configureReady();
    renderApp();
    await screen.findByRole("textbox", { name: "Rolle" });
    const handler = onCloseRequestedMock.mock.lastCall![0];
    const preventDefault = vi.fn();
    await act(() => handler({ preventDefault }));
    expect(preventDefault).toHaveBeenCalledOnce();
    expect(messageMock).not.toHaveBeenCalled();
    expect(destroyMock).toHaveBeenCalledOnce();
    expect(capability.windows).toEqual(["main"]);
    expect(capability.permissions).toContain("core:window:allow-destroy");
  });

  it("verhindert parallele Schließdialoge und erhält den Entwurf bei Abbruch", async () => {
    configureReady();
    renderApp();
    fireEvent.change(await screen.findByRole("textbox", { name: "Rolle" }), {
      target: { value: "Noch nicht übernommen" },
    });
    let antwort!: (value: string) => void;
    messageMock.mockReturnValueOnce(
      new Promise((resolve) => (antwort = resolve)),
    );
    const handler = onCloseRequestedMock.mock.lastCall![0];
    const preventDefault = vi.fn();
    await act(async () => {
      const ersterVersuch = handler({ preventDefault });
      await handler({ preventDefault });
      expect(messageMock).toHaveBeenCalledOnce();
      antwort("Im Schritt bleiben");
      await ersterVersuch;
    });
    expect(preventDefault).toHaveBeenCalledTimes(2);
    expect(destroyMock).not.toHaveBeenCalled();
    expect(screen.getByRole("textbox", { name: "Rolle" })).toHaveValue(
      "Noch nicht übernommen",
    );
    messageMock.mockResolvedValueOnce("Verwerfen");
    await act(() => handler({ preventDefault }));
    expect(destroyMock).toHaveBeenCalledOnce();
  });

  it("fragt nach einem Fensterfehler erneut nach ungespeicherten Änderungen", async () => {
    invokeMock.mockResolvedValue(
      readyResponse(snapshot(), {
        dateiname: null,
        gebunden: false,
        ungespeichert: true,
        aus_sicherung: false,
        migrationen: [],
      }),
    );
    messageMock.mockResolvedValueOnce("No").mockResolvedValueOnce("Cancel");
    destroyMock.mockRejectedValueOnce(new Error("Fenster nicht verfügbar"));
    renderApp();
    await screen.findByRole("textbox", { name: "Rolle" });
    const handler = onCloseRequestedMock.mock.lastCall![0];
    await act(() => handler({ preventDefault: vi.fn() }));
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "Fenster nicht verfügbar",
    );
    await act(() => handler({ preventDefault: vi.fn() }));
    expect(messageMock).toHaveBeenCalledTimes(2);
    expect(destroyMock).toHaveBeenCalledOnce();
  });

  it("erhält offene Eingaben nach einem Dialogfehler und erlaubt einen neuen Versuch", async () => {
    configureReady();
    renderApp();
    fireEvent.change(await screen.findByRole("textbox", { name: "Rolle" }), {
      target: { value: "Testentwurf" },
    });
    messageMock.mockRejectedValueOnce(new Error("Dialogfehler"));
    const handler = onCloseRequestedMock.mock.lastCall![0];
    await act(() => handler({ preventDefault: vi.fn() }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Dialogfehler");
    expect(screen.getByRole("textbox", { name: "Rolle" })).toHaveValue(
      "Testentwurf",
    );
    messageMock.mockResolvedValueOnce("No");
    await act(() => handler({ preventDefault: vi.fn() }));
    expect(destroyMock).toHaveBeenCalledOnce();
  });

  it("schließt erst nach erfolgreichem Speichern und bleibt bei Speicherabbruch offen", async () => {
    const dirty = {
      dateiname: null,
      gebunden: false,
      ungespeichert: true,
      aus_sicherung: false,
      migrationen: [],
    } satisfies HeldendateisitzungDto;
    invokeMock.mockImplementation((command) =>
      Promise.resolve(
        command === "speichere_heldendatei_unter"
          ? {
              status: "bereit",
              dokument: { art: "wizard", snapshot: snapshot() },
              datei: {
                ...dirty,
                dateiname: "Test.held.json",
                gebunden: true,
                ungespeichert: false,
              },
            }
          : readyResponse(snapshot(), dirty),
      ),
    );
    messageMock.mockResolvedValue("Speichern");
    saveMock
      .mockResolvedValueOnce(null)
      .mockResolvedValueOnce("C:/Test.held.json");
    renderApp();
    await screen.findByRole("textbox", { name: "Rolle" });
    const handler = onCloseRequestedMock.mock.lastCall![0];
    await act(() => handler({ preventDefault: vi.fn() }));
    expect(destroyMock).not.toHaveBeenCalled();
    await act(() => handler({ preventDefault: vi.fn() }));
    expect(invokeMock).toHaveBeenCalledWith("speichere_heldendatei_unter", {
      pfad: "C:/Test.held.json",
    });
    expect(destroyMock).toHaveBeenCalledOnce();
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
        basisrevision: null,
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
