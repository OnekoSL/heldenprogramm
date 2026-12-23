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

function paketformular(
  bereich: WizardPaketformularDto["bereich"],
): WizardPaketformularDto {
  const name =
    bereich === "profession"
      ? "Prüfberuf"
      : bereich === "rasse"
        ? "Prüfrasse"
        : "Prüfkultur";
  return {
    kataloghinweis: null,
    bereich,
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
        schluessel: {
          katalogart: bereich,
          id: name.toLowerCase().replace("ü", "ue"),
        },
        anzeig_name: name,
        kategorie: "Referenz",
        suchbegriffe: [],
        basis_id: null,
        kosten_gp: 0,
        status: "passend",
        gruende: [],
        quelle: QUELLE,
      },
    ],
    aktuelle_auswahl: {
      bereich,
      eintrag: null,
      varianten: [],
      paketwahlen: [],
      wuerfe: {},
      freigaben: [],
    },
  };
}

function altbestand(name = "Alt"): HldAltbestand {
  return {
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
        attribute: [{ name: { lokal: "Name", namensraum: null }, wert: name }],
        kinder: [],
      },
    },
    bereiche: [
      { id: "stammdaten", titel: "Stammdaten", knoten_ids: ["xml-root"] },
    ],
    importbericht: [],
  };
}

const sicherungsangebot = {
  status: "wiederherstellung-verfuegbar",
  fehler: {
    code: "datei-ungueltig",
    meldung: "Die Hauptdatei ist beschädigt.",
    pfaddetail: null,
  },
  sicherungsname: "Alrik.held.json.bak",
};

function formular(schritt: Erstellungsschritt): WizardFormularDto {
  const option = { id: "referenz", anzeig_name: "Referenz", quelle: QUELLE };
  switch (schritt) {
    case "konzept":
      return { typ: "konzept", rolle: "", notizen: null, geschlecht: null };
    case "rasse":
    case "kultur":
    case "profession":
      return { typ: "paketauswahl", formular: paketformular(schritt) };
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

  it.each([false, true])(
    "zeigt eine enthaltene Spezialisierung mit Preis und umkehrbarer Vorschau (gesteigert %s)",
    async (gesteigert) => {
      const start = snapshot();
      start.sitzungsrevision = "9";
      const ap = start.schritte[6].formular;
      if (ap.typ !== "start-ap-fertigkeiten-zauber-und-alter")
        throw new Error("Altersformular fehlt");
      const wahl = {
        talent: "prueftalent",
        variante: "gebiet",
        name: "Prüftalent",
        gebiet: "Prüfgebiet",
        start: 6,
        ziel: 7,
        ap: 11,
        gesteigert,
      };
      ap.spezialisierungen = [wahl];
      const vorschau = structuredClone(start);
      const nachher = vorschau.schritte[6].formular;
      if (nachher.typ !== ap.typ) throw new Error("Altersformular fehlt");
      nachher.spezialisierungen = [{ ...wahl, gesteigert: !gesteigert }];
      vorschau.heldenentwurf.ap_konto = {
        waehrung: "ap",
        startwert: 100,
        buchungen: [],
        saldo: gesteigert ? 100 : 89,
      };
      invokeMock.mockImplementation((command: string) => {
        if (command === "get_app_info")
          return Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" });
        if (command === "vorschau_wizard")
          return Promise.resolve({
            status: "bereit",
            basisrevision: "9",
            snapshot: vorschau,
          });
        return Promise.resolve(readyResponse(start));
      });
      renderApp();
      fireEvent.click(
        await screen.findByRole("button", {
          name: /Start-AP, Fertigkeiten, Zauber & Alter/,
        }),
      );
      const feld = await screen.findByRole("checkbox", {
        name: /Prüftalent von 6 auf 7 steigern \(11 Start-AP\)/,
      });
      expect(feld).toHaveProperty("checked", gesteigert);
      fireEvent.click(feld);
      expect(
        await screen.findByText(
          gesteigert
            ? /Prüfgebiet ruht bis Talentwert 7/
            : /Prüfgebiet ist einsetzbar/,
        ),
      ).toBeVisible();
      expect(
        screen.getByRole("region", {
          name: "Prüfung der Talentspezialisierung",
        }),
      ).toHaveTextContent(gesteigert ? "100" : "89");
      fireEvent.click(feld);
      expect(feld).toHaveProperty("checked", gesteigert);
      fireEvent.click(feld);
      fireEvent.click(screen.getByRole("button", { name: "Übernehmen" }));
      await waitFor(() =>
        expect(invokeMock).toHaveBeenCalledWith("aktualisiere_wizard", {
          basisrevision: "9",
          aenderung: {
            schritt: "spezialisierung-steigern",
            alterswahl: { art: "frei", alter: 16 },
            talent: "prueftalent",
            variante: "gebiet",
            steigern: !gesteigert,
          },
        }),
      );
    },
  );

  it.each([
    [3, 11],
    [11, 3],
  ])(
    "prüft die Ritualkenntnis von %i auf %i vor der Übernahme",
    async (wert, ziel) => {
      const start = snapshot();
      start.sitzungsrevision = "9";
      const ap = start.schritte[6].formular;
      if (ap.typ !== "start-ap-fertigkeiten-zauber-und-alter")
        throw new Error("Altersformular fehlt");
      ap.ritualkenntnis = {
        talent: "ritualprobe",
        name: "Ritualkunde",
        start: 3,
        wert,
        maximum: 16,
        ap: wert === 3 ? 0 : 362,
        sperrgrund: null,
      };
      const vorschau = structuredClone(start);
      const saldo = ziel === 3 ? 500 : 138;
      vorschau.heldenentwurf.ap_konto = {
        waehrung: "ap",
        startwert: 500,
        buchungen: [],
        saldo,
      };
      invokeMock.mockImplementation((command: string) => {
        if (command === "get_app_info")
          return Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" });
        if (command === "vorschau_wizard")
          return Promise.resolve({
            status: "bereit",
            basisrevision: "9",
            snapshot: vorschau,
          });
        return Promise.resolve(readyResponse(start));
      });
      renderApp();
      fireEvent.click(
        await screen.findByRole("button", {
          name: /Start-AP, Fertigkeiten, Zauber & Alter/,
        }),
      );
      const feld = await screen.findByRole("combobox", { name: "Ritualkunde" });
      expect(feld).toHaveValue(String(wert));
      expect(feld.querySelectorAll("option")).toHaveLength(14);
      fireEvent.change(feld, { target: { value: String(ziel) } });
      expect(
        await screen.findByRole("region", {
          name: "Prüfung der Ritualkenntnis",
        }),
      ).toHaveTextContent(String(saldo));
      fireEvent.click(screen.getByRole("button", { name: "Übernehmen" }));
      await waitFor(() =>
        expect(invokeMock).toHaveBeenCalledWith("aktualisiere_wizard", {
          basisrevision: "9",
          aenderung: {
            schritt: "ritualkenntnis-steigern",
            alterswahl: { art: "frei", alter: 16 },
            talent: "ritualprobe",
            erwartet: wert,
            ziel,
          },
        }),
      );
    },
  );

  it("teilt die Talentplätze zwischen beiden Gruppen und zeigt den AP-Saldo vor der Übernahme", async () => {
    const start = snapshot();
    start.sitzungsrevision = "9";
    const ap = start.schritte[6].formular;
    if (ap.typ !== "start-ap-fertigkeiten-zauber-und-alter")
      throw new Error("Altersformular fehlt");
    ap.talentgrenzen = {
      merkmal: "Stubenhocker",
      maximum: 5,
      belegt: 4,
      grundlagen: [
        {
          talent: "wissen",
          name: "Beispielwissen",
          start: 0,
          wert: 0,
          ziele: [0, 1, 2, 3, 4],
          ap: 0,
        },
      ],
      talente: [
        {
          talent: "tanz",
          name: "Tanzen",
          start: 1,
          wert: 1,
          ziele: [1, 2, 3],
          ap: 0,
        },
        {
          talent: "rauf",
          name: "Raufen",
          start: 3,
          wert: 3,
          ziele: [3, 4, 5],
          ap: 0,
        },
      ],
    };
    const saldo = 482;
    const vorschau = structuredClone(start);
    vorschau.heldenentwurf.ap_konto = {
      waehrung: "ap",
      startwert: 500,
      buchungen: [],
      saldo,
    };
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_app_info")
        return Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" });
      if (command === "vorschau_wizard")
        return Promise.resolve({
          status: "bereit",
          basisrevision: "9",
          snapshot: vorschau,
        });
      return Promise.resolve(readyResponse(start));
    });
    renderApp();
    fireEvent.click(
      await screen.findByRole("button", {
        name: /Start-AP, Fertigkeiten, Zauber & Alter/,
      }),
    );
    const feld = await screen.findByRole("combobox", {
      name: "TaW für Tanzen",
    });
    const raufen = screen.getByRole("combobox", { name: "TaW für Raufen" });
    expect(feld.querySelectorAll("option")).toHaveLength(3);
    fireEvent.change(feld, { target: { value: "3" } });
    expect(raufen).toBeDisabled();
    const grundlage = screen.getByRole("combobox", {
      name: "TaW für Beispielwissen",
    });
    expect(grundlage).toBeEnabled();
    fireEvent.change(grundlage, { target: { value: "4" } });
    expect(screen.getByText(/5 von 5 Talenten/)).toBeInTheDocument();
    fireEvent.change(grundlage, { target: { value: "0" } });
    fireEvent.change(feld, { target: { value: "1" } });
    expect(raufen).toBeEnabled();
    fireEvent.change(raufen, { target: { value: "4" } });
    expect(
      await screen.findByRole("region", {
        name: "Prüfung der Talentwerte",
      }),
    ).toHaveTextContent(String(saldo));
    fireEvent.click(screen.getByRole("button", { name: "Übernehmen" }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("aktualisiere_wizard", {
        basisrevision: "9",
        aenderung: {
          schritt: "talentwerte-steigern",
          alterswahl: { art: "frei", alter: 16 },
          ziele: { rauf: { erwartet: 3, ziel: 4 } },
        },
      }),
    );
  });

  it("steigert Lehrzauber ab Aktivierung oder Paketwert und behält die Ausgangswerte bis zur Übernahme", async () => {
    const start = snapshot();
    start.sitzungsrevision = "11";
    const f = paketformular("profession");
    f.historische_ausbildung = {
      profil: "schule",
      zeit: null,
      lehrzauber: [],
      regel: {
        ab_bf: 200,
        schliessung_bf: 200,
        ereignis: "Umsturz",
        hinweis: "Lehrplan",
        uebliche_kulturen: [],
        lehrangebot: null,
      },
      lehrsteigerungen: [
        {
          zauber: "probe",
          name: "Zusatzformel",
          repraesentation: "Fremde",
          eigene_repraesentation: false,
          start: 0,
          wert: 2,
          maximum: 12,
          aktivierung_ap: 4,
          steigerung_ap: 10,
          spalte: "d",
          selbststudium: true,
          hauszauber: false,
          sperrgrund: null,
        },
        {
          zauber: "haus",
          name: "Hausformel",
          repraesentation: "Eigene",
          eigene_repraesentation: true,
          start: 6,
          wert: 6,
          maximum: 14,
          aktivierung_ap: 0,
          steigerung_ap: 0,
          spalte: "c",
          selbststudium: true,
          hauszauber: true,
          sperrgrund: null,
        },
        {
          zauber: "alt",
          name: "Altformel",
          repraesentation: "Eigene",
          eigene_repraesentation: true,
          start: 0,
          wert: 1,
          maximum: 12,
          aktivierung_ap: 3,
          steigerung_ap: 2,
          spalte: "c",
          selbststudium: false,
          hauszauber: false,
          sperrgrund: "Fremde Steigerung",
        },
      ],
    };
    start.schritte[3].formular = { typ: "paketauswahl", formular: f };
    const vorschau = structuredClone(start);
    const beruf = vorschau.schritte[3].formular;
    if (beruf.typ !== "paketauswahl") throw new Error("Profession fehlt");
    const neu = beruf.formular.historische_ausbildung!.lehrsteigerungen![0];
    neu.wert = 0;
    neu.steigerung_ap = 0;
    vorschau.heldenentwurf.ap_konto = {
      waehrung: "ap",
      startwert: 100,
      buchungen: [],
      saldo: 91,
    };
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_app_info")
        return Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" });
      if (command === "vorschau_wizard")
        return Promise.resolve({
          status: "bereit",
          basisrevision: "11",
          snapshot: vorschau,
        });
      return Promise.resolve(readyResponse(start));
    });
    renderApp();
    fireEvent.click(
      await screen.findByRole("button", {
        name: /Start-AP, Fertigkeiten, Zauber & Alter/,
      }),
    );
    const zusatz = await screen.findByRole("combobox", {
      name: "ZfW für Zusatzformel",
    });
    expect(
      screen.getByText(/Fremde · Fremdrepräsentation.*Höchstens ZfW 12/),
    ).toBeVisible();
    expect(zusatz).toHaveValue("2");
    expect(
      screen.getByText(/Aktivierung 4 AP · Steigerung 10 AP/),
    ).toBeVisible();
    expect(
      screen.getByRole("combobox", { name: "ZfW für Altformel" }),
    ).toBeDisabled();
    fireEvent.change(zusatz, { target: { value: "0" } });
    expect(
      await screen.findByRole("region", { name: "Prüfung der Lehrzauber" }),
    ).toHaveTextContent("91");
    const haus = screen.getByRole("combobox", { name: "ZfW für Hausformel" });
    expect(haus.querySelector('option[value="5"]')).toBeNull();
    expect(haus.querySelector('option[value="15"]')).toBeNull();
    fireEvent.change(haus, { target: { value: "7" } });
    fireEvent.click(screen.getByRole("button", { name: "Übernehmen" }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("aktualisiere_wizard", {
        basisrevision: "11",
        aenderung: {
          schritt: "lehrzauber-steigern",
          alterswahl: { art: "frei", alter: 16 },
          ziele: {
            probe: { erwartet: 2, ziel: 0 },
            haus: { erwartet: 6, ziel: 7 },
          },
        },
      }),
    );
  });

  it("erhält bei der Steigerung von Tiergestalten den Ausgangswert über mehrere Vorschauen", async () => {
    const start = snapshot();
    start.sitzungsrevision = "7";
    const ap = start.schritte[6].formular;
    if (ap.typ !== "start-ap-fertigkeiten-zauber-und-alter")
      throw new Error("Altersformular fehlt");
    ap.tiergestalten = ["Eule", "Luchs", "Otter"].map((tierart, i) => ({
      zauber: `form-${i}`,
      tierart,
      start: [6, 3, 2][i],
      wert: [6, 3, 2][i],
      maximum: 10,
      ap: 0,
      sperrgrund: i === 2 ? "Fremde Steigerung" : null,
    }));
    const vorschau = structuredClone(start);
    const nachher = vorschau.schritte[6].formular;
    if (nachher.typ !== "start-ap-fertigkeiten-zauber-und-alter")
      throw new Error("Altersformular fehlt");
    nachher.tiergestalten![1].wert = 5;
    nachher.tiergestalten![1].ap = 13;
    vorschau.heldenentwurf.ap_konto = {
      waehrung: "ap",
      startwert: 100,
      buchungen: [],
      saldo: 87,
    };
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_app_info")
        return Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" });
      if (command === "vorschau_wizard")
        return Promise.resolve({
          status: "bereit",
          basisrevision: "7",
          snapshot: vorschau,
        });
      return Promise.resolve(readyResponse(start));
    });
    renderApp();
    fireEvent.click(
      await screen.findByRole("button", {
        name: /Start-AP, Fertigkeiten, Zauber & Alter/,
      }),
    );
    const luchs = await screen.findByRole("combobox", {
      name: "ZfW für Luchs",
    });
    expect(luchs).toHaveValue("3");
    expect(
      screen.getByRole("combobox", { name: "ZfW für Otter" }),
    ).toBeDisabled();
    expect(luchs.querySelector('option[value="11"]')).toBeNull();
    fireEvent.change(luchs, { target: { value: "5" } });
    expect(await screen.findByText("13 AP")).toBeVisible();
    expect(screen.getByText("87", { selector: "strong" })).toBeVisible();
    fireEvent.change(luchs, { target: { value: "6" } });
    fireEvent.click(screen.getByRole("button", { name: "Übernehmen" }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("aktualisiere_wizard", {
        basisrevision: "7",
        aenderung: {
          schritt: "tiergestalten-steigern",
          alterswahl: { art: "frei", alter: 16 },
          ziele: { "form-1": { tierart: "Luchs", erwartet: 3, ziel: 6 } },
        },
      }),
    );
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
    let statusAufloesen: ((status: unknown) => void) | undefined;
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_app_info")
        return Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" });
      if (command === "mcp_starten")
        return Promise.resolve({ aktiv: true, konfiguration });
      if (command === "mcp_status")
        return new Promise((resolve) => {
          statusAufloesen = resolve;
        });
      if (command === "mcp_trennen")
        return Promise.resolve({ aktiv: false, konfiguration: null });
      return Promise.resolve(readyResponse(stand));
    });
    renderApp();
    fireEvent.click(await screen.findByText("KI-Steuerung · Aus"));
    fireEvent.click(
      screen.getByRole("button", { name: "KI-Steuerung aktivieren" }),
    );
    expect(await screen.findByDisplayValue(konfiguration)).toBeVisible();
    await act(async () => {
      statusAufloesen?.({ aktiv: false, konfiguration: null });
    });
    expect(screen.getByDisplayValue(konfiguration)).toBeVisible();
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

  it.each([
    ["regelkonform", "abgeschlossen", true],
    ["freigegeben", "abgeschlossen", true],
    ["pruefbar", "blockiert", false],
    ["entwurf", "offen", false],
  ] as const)(
    "beachtet bei %s den Abschlussstatus aus Rust",
    async (status, schrittstatus, erlaubt) => {
      const stand = snapshot();
      stand.heldenentwurf.status = status;
      stand.schritte[11].status = schrittstatus;
      configureReady(stand);
      saveMock.mockResolvedValue(null);
      renderApp();
      fireEvent.click(
        await screen.findByRole("button", { name: /12Abschluss/ }),
      );
      const speichern = await screen.findByRole("button", {
        name: "Held speichern",
      });
      fireEvent.click(speichern);
      if (erlaubt) {
        expect(speichern).toBeEnabled();
        expect(saveMock).toHaveBeenCalledOnce();
      } else {
        expect(speichern).toBeDisabled();
        expect(saveMock).not.toHaveBeenCalled();
      }
    },
  );

  it("führt den Profiltreffer über die Basis zur historischen Ausbildung und speichert beide Jahre", async () => {
    const start = entwurfOhneProfession();
    const f = paketformular("profession");
    const basis = f.optionen[0].schluessel;
    const schule = { katalogart: "professionsvariante" as const, id: "schule" };
    const zweig = { katalogart: "professionsvariante" as const, id: "zweig" };
    const treffer = {
      ...f.optionen[0],
      schluessel: zweig,
      anzeig_name: "Prüfberuf → Schule → Nordzweig",
      status: "offen" as const,
      gruende: ["Zeitpunkt offen"],
      profilpfad: [basis, schule, zweig],
    };
    f.profilsuche = [
      treffer,
      {
        ...treffer,
        schluessel: { ...zweig, id: "sued" },
        anzeig_name: "Prüfberuf → Schule → Südzweig",
        status: "gesperrt",
        gruende: ["Kultur nicht zugelassen"],
      },
    ];
    start.schritte[3].formular = { typ: "paketauswahl", formular: f };
    const vorschau = structuredClone(start);
    vorschau.pruefergebnisse.push({
      schritt: "start-ap-fertigkeiten-zauber-und-alter",
      ergebnis: {
        ...snapshot().pruefergebnisse[0].ergebnis,
        pfad: "/zauber",
        code: "ZAUBER_AKTIVIERUNGSLIMIT",
        meldung: "Das Aktivierungslimit ist überschritten.",
      },
    });
    const gewaehlt = {
      ...f.aktuelle_auswahl,
      eintrag: basis,
      varianten: [schule, zweig],
    };
    vorschau.schritte[3].formular = {
      typ: "paketauswahl",
      formular: {
        ...f,
        aktuelle_auswahl: gewaehlt,
        varianten: [{ ...treffer, anzeig_name: "Nordzweig" }],
        historische_ausbildung: {
          profil: zweig.id,
          zeit: null,
          lehrzauber: [
            {
              id: "testzauber",
              anzeig_name: "Prüfformel",
              ap: 5,
              repraesentation: "Schulform",
              spalte: "a-plus",
              freigabe: false,
            },
            {
              id: "rar",
              anzeig_name: "Seltene Formel",
              ap: 10,
              repraesentation: "Schulform",
              spalte: "c",
              freigabe: true,
            },
          ],
          regel: {
            ab_bf: 900,
            schliessung_bf: 1000,
            ereignis: "Ende der Schule am 17. Tsa 1000 BF",
            hinweis: "Die Pflichten der Absolventen bleiben bestehen.",
            uebliche_kulturen: [],
            lehrangebot: {
              repraesentation: {
                status: "aufgeloest",
                katalogart: "repraesentation",
                id: "test",
              },
              ab_verbreitung: 5,
              ausgeschlossen: [],
              gilde_ab_bf: 998,
              gildenzauber: [
                {
                  status: "aufgeloest",
                  katalogart: "zauber",
                  id: "testzauber",
                },
              ],
              hinweis: "Seltene Formeln verlangen einen Nachweis.",
            },
          },
        },
      },
    };
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_app_info")
        return Promise.resolve({ name: "Heldenprogramm", version: "0.1.0" });
      if (command === "vorschau_wizard")
        return Promise.resolve({
          status: "bereit",
          basisrevision: "7",
          snapshot: vorschau,
        });
      return Promise.resolve(readyResponse(start));
    });
    renderApp();
    const suche = await screen.findByRole("searchbox");
    expect(
      screen.queryByRole("button", { name: /Nordzweig/ }),
    ).not.toBeInTheDocument();
    fireEvent.change(suche, { target: { value: "Schule" } });
    expect(
      screen.getByRole("button", { name: /Südzweig.*Kultur nicht zugelassen/ }),
    ).toBeDisabled();
    fireEvent.click(
      screen.getByRole("button", { name: /Nordzweig.*Zeitpunkt offen/ }),
    );
    const abschluss = await screen.findByRole("spinbutton", {
      name: "Ausbildungsabschluss (BF)",
    });
    expect(
      screen.getByText("Ende der Schule am 17. Tsa 1000 BF"),
    ).toBeVisible();
    expect(screen.getByText(/Pflichten der Absolventen/)).toBeVisible();
    expect(screen.getByText(/Seltene Formeln/)).toBeVisible();
    expect(screen.getByText(/Gildenabhängige Formeln/)).toHaveTextContent(
      "998 BF",
    );
    expect(abschluss).toHaveValue(null);
    expect(
      screen.queryByRole("combobox", { name: /Zeitpunkt des Abschlusses/ }),
    ).not.toBeInTheDocument();
    fireEvent.change(abschluss, { target: { value: "1000" } });
    const einordnung = screen.getByRole("combobox", {
      name: /Zeitpunkt des Abschlusses/,
    });
    expect(einordnung).toHaveValue("");
    fireEvent.change(einordnung, { target: { value: "nach" } });
    expect(einordnung).toHaveValue("nach");
    fireEvent.change(abschluss, { target: { value: "999" } });
    expect(
      screen.queryByRole("combobox", { name: /Zeitpunkt des Abschlusses/ }),
    ).not.toBeInTheDocument();
    fireEvent.change(abschluss, { target: { value: "1000" } });
    const neu = screen.getByRole("combobox", {
      name: /Zeitpunkt des Abschlusses/,
    });
    expect(neu).toHaveValue("");
    fireEvent.change(neu, { target: { value: "vor" } });
    fireEvent.change(
      screen.getByRole("spinbutton", { name: "Abenteuerbeginn (BF)" }),
      { target: { value: "1010" } },
    );
    const angebot = screen.getByRole("combobox", {
      name: /Zusatzzauber für Start-AP/,
    });
    expect(
      screen.getByRole("option", {
        name: /Seltene Formel · 10 AP · Schulform · Spalte C · Freigabe erforderlich/,
      }),
    ).toBeInTheDocument();
    fireEvent.change(angebot, { target: { value: "testzauber" } });
    expect(
      screen.queryByRole("option", { name: /Prüfformel/ }),
    ).not.toBeInTheDocument();
    fireEvent.click(
      screen.getByRole("button", {
        name: "Prüfformel als Zusatzzauber abwählen",
      }),
    );
    expect(
      screen.getByRole("option", { name: /Prüfformel · 5 AP/ }),
    ).toBeInTheDocument();
    fireEvent.change(angebot, { target: { value: "rar" } });
    const eingabe = {
      basisrevision: "7",
      aenderung: {
        schritt: "professionszeit",
        auswahl: expect.objectContaining({
          eintrag: basis,
          varianten: [schule, zweig],
        }),
        zeit: {
          profil: "zweig",
          abschluss_bf: 1000,
          spielbeginn_bf: 1010,
          vor_schliessung: true,
          zusatzzauber: ["rar"],
        },
      },
    };
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("vorschau_wizard", eingabe),
    );
    expect(
      await screen.findByText("Das Aktivierungslimit ist überschritten."),
    ).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Übernehmen" }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("aktualisiere_wizard", eingabe),
    );
  });

  it("erhält Würfelfelder und zeigt nur Ergebnisse der aktuellen Paketvorschau", async () => {
    const start = snapshot();
    start.sitzungsrevision = "7";

    const f = paketformular("rasse");
    const schluessel = f.optionen[0].schluessel;
    start.schritte[1].formular = { typ: "paketauswahl", formular: f };
    const vorschau = structuredClone(start);
    vorschau.schritte[1].formular = {
      typ: "paketauswahl",
      formular: {
        ...f,
        aktuelle_auswahl: { ...f.aktuelle_auswahl, eintrag: schluessel },
        wuerfe: Object.entries({
          augenfarbe: "Augenfarbe",
          haarfarbe: "Haarfarbe",
          groesse: "Größe",
        }).map(([id, titel]) => ({
          id,
          titel,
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
      screen.getByRole("status", { name: "Ergebnis Augenfarbe" }),
    ).toHaveTextContent("Ergebnis: Prüfgrün");
    const haarfarbe = screen.getByRole("status", {
      name: "Ergebnis Haarfarbe",
    });
    const groesse = screen.getByRole("status", { name: "Ergebnis Größe" });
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
        within(screen.getByRole("group", { name: "Haarfarbe" })).getByRole(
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
    expect(screen.getAllByText("Auswahl offen")).toHaveLength(2);
    expect(screen.queryByText("Fehler")).not.toBeInTheDocument();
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

  it("fragt auch mit passender Vorschau vor Verlusten und übernimmt nur die geprüfte Revision", async () => {
    const start = entwurfOhneProfession();
    const vorschau = structuredClone(start);
    vorschau.verworfene_folgeentscheidungen = [
      {
        schritt: "profession",
        art: "paketwahl",
        grund: "ursprung-entfallen",
        urspruenglicher_pfad: "/auswahlen/paketwahlen/0",
        anzeig_name: "Wahl",
        regel_id: "gen-schritt-04-profession",
        quelle: QUELLE,
        meldung: "Die bisherige Wahl entfällt.",
      },
    ];
    invokeMock.mockImplementation(async (command: string) => {
      if (command === "vorschau_wizard")
        return { status: "bereit", basisrevision: "7", snapshot: vorschau };
      if (command === "aktualisiere_wizard")
        return { status: "fehler", fehler: { meldung: "Veraltete Revision." } };
      return readyResponse(start);
    });
    messageMock
      .mockResolvedValueOnce("Abbrechen")
      .mockResolvedValueOnce("Änderung übernehmen");
    renderApp();
    fireEvent.click(await screen.findByRole("radio", { name: /Prüfberuf/ }));
    await screen.findByText("Die bisherige Wahl entfällt.");
    const uebernehmen = screen.getByRole("button", { name: "Übernehmen" });
    fireEvent.click(uebernehmen);
    await waitFor(() => expect(uebernehmen).toBeEnabled());
    expect(messageMock).toHaveBeenCalledWith(
      "Die bisherige Wahl entfällt.",
      expect.anything(),
    );
    expect(invokeMock.mock.calls.map(([name]) => name)).not.toContain(
      "aktualisiere_wizard",
    );
    fireEvent.click(uebernehmen);
    expect(await screen.findByText("Veraltete Revision.")).toBeVisible();
    expect(
      invokeMock.mock.calls.filter(([name]) => name === "vorschau_wizard"),
    ).toHaveLength(1);
    expect(invokeMock).toHaveBeenCalledWith(
      "aktualisiere_wizard",
      expect.objectContaining({ basisrevision: "7" }),
    );
    expect(screen.getByRole("radio", { name: /Prüfberuf/ })).toBeChecked();
  });

  it("setzt den Suchbegriff beim Wechsel zwischen RKP-Schritten zurück", async () => {
    configureReady();
    renderApp();
    fireEvent.click(await screen.findByRole("button", { name: /2Rasse/ }));
    fireEvent.change(await screen.findByRole("searchbox"), {
      target: { value: "Rasse" },
    });
    fireEvent.click(screen.getByRole("button", { name: /3Kultur/ }));
    expect(
      await screen.findByRole("radio", { name: /Prüfkultur/ }),
    ).toBeVisible();
    expect(screen.getByRole("searchbox")).toHaveValue("");
  });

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
        return Promise.resolve(sicherungsangebot);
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

  it("prüft neue Formulareingaben und ihren Speicherstand erneut vor der Wiederherstellung", async () => {
    const stand = snapshot();
    stand.sitzungsrevision = "1";
    const neu = mitRolle(stand, "2", "Nach der Rückfrage");
    openMock.mockResolvedValue("C:/Alrik.held.json");
    invokeMock.mockImplementation(async (command: string) => {
      if (command === "oeffne_heldendatei") return sicherungsangebot;
      if (command === "aktualisiere_wizard")
        return readyResponse(neu, {
          ...readyResponse().datei,
          ungespeichert: true,
        });
      if (command === "oeffne_heldendatei_sicherung")
        return {
          status: "bereit",
          dokument: {
            art: "wizard",
            snapshot: mitRolle(stand, "3", "Gerettet"),
          },
          datei: {
            ...readyResponse().datei,
            ungespeichert: true,
            aus_sicherung: true,
          },
        };
      return readyResponse(stand);
    });
    renderApp();
    fireEvent.click(await screen.findByRole("button", { name: "Öffnen" }));
    const retten = await screen.findByRole("button", {
      name: "Sicherung öffnen",
    });
    const rolle = screen.getByRole("textbox", { name: "Rolle" });
    fireEvent.change(rolle, { target: { value: "Nach der Rückfrage" } });
    messageMock.mockResolvedValueOnce("Im Schritt bleiben");
    fireEvent.click(retten);
    await waitFor(() => expect(messageMock).toHaveBeenCalledTimes(1));
    expect(rolle).toHaveValue("Nach der Rückfrage");
    expect(invokeMock.mock.calls.map(([name]) => name)).not.toContain(
      "aktualisiere_wizard",
    );
    messageMock
      .mockResolvedValueOnce("Übernehmen")
      .mockResolvedValueOnce("Abbrechen");
    fireEvent.click(retten);
    await waitFor(() => expect(messageMock).toHaveBeenCalledTimes(3));
    expect(rolle).toHaveValue("Nach der Rückfrage");
    expect(screen.getByText(/Ungespeichert/)).toBeVisible();
    messageMock.mockResolvedValueOnce("Speichern");
    saveMock.mockResolvedValueOnce(null);
    fireEvent.click(retten);
    await waitFor(() => expect(saveMock).toHaveBeenCalledOnce());
    expect(invokeMock.mock.calls.map(([name]) => name)).not.toContain(
      "oeffne_heldendatei_sicherung",
    );
    expect(rolle).toHaveValue("Nach der Rückfrage");
    messageMock.mockResolvedValueOnce("Verwerfen");
    fireEvent.click(retten);
    expect(await screen.findByDisplayValue("Gerettet")).toBeVisible();
  });

  it("meldet Dateifehler und öffnet eine Sicherung auch ohne Regelpaket", async () => {
    const datei = readyResponse().datei;
    openMock.mockResolvedValue("C:/Alrik.held.json");
    let defekt = true;
    invokeMock.mockImplementation(async (command: string) => {
      if (command === "initialisiere_wizard")
        return { status: "eingeschraenkt", grund: "Fehlendes Paket", datei };
      if (command === "oeffne_heldendatei")
        return defekt
          ? { status: "fehler", fehler: sicherungsangebot.fehler }
          : sicherungsangebot;
      if (command === "oeffne_heldendatei_sicherung")
        return {
          status: "bereit",
          dokument: {
            art: "hld-altbestand",
            altbestand: altbestand("Gerettet"),
          },
          datei: { ...datei, ungespeichert: true, aus_sicherung: true },
        };
    });
    renderApp();
    const oeffnen = await screen.findByRole("button", {
      name: "Altbestand öffnen",
    });
    fireEvent.click(oeffnen);
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "Die Hauptdatei ist beschädigt.",
    );
    defekt = false;
    fireEvent.click(oeffnen);
    fireEvent.click(await screen.findByRole("button", { name: "Abbrechen" }));
    expect(screen.queryByText("Sicherung verfügbar")).not.toBeInTheDocument();
    expect(invokeMock.mock.calls.map(([name]) => name)).not.toContain(
      "oeffne_heldendatei_sicherung",
    );
    fireEvent.click(oeffnen);
    fireEvent.click(
      await screen.findByRole("button", { name: "Sicherung öffnen" }),
    );
    expect(await screen.findByDisplayValue("Gerettet")).toBeVisible();
    expect(screen.getByText(/Ungespeichert/)).toBeVisible();
    saveMock.mockResolvedValueOnce(null);
    fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
    await waitFor(() => expect(saveMock).toHaveBeenCalledOnce());
  });

  it("wartet beim Retten auf die letzte XML-Änderung und setzt den Editor nach Dokumentwechsel zurück", async () => {
    const antwort = (name: string, geaendert = false) => ({
      status: "bereit",
      dokument: { art: "hld-altbestand", altbestand: altbestand(name) },
      datei: {
        ...readyResponse().datei,
        gebunden: true,
        ungespeichert: geaendert,
      },
    });
    let beendeAenderung!: (wert: ReturnType<typeof antwort>) => void;
    openMock
      .mockResolvedValueOnce("C:/Alt.held.json")
      .mockResolvedValue("C:/Alrik.held.json");
    invokeMock.mockImplementation(
      async (command: string, args?: { pfad: string }) => {
        if (command === "oeffne_heldendatei")
          return args?.pfad === "C:/Alt.held.json"
            ? antwort("Vorher")
            : sicherungsangebot;
        if (command === "aktualisiere_hld_altbestand")
          return new Promise((resolve) => {
            beendeAenderung = resolve;
          });
        if (command === "oeffne_heldendatei_sicherung")
          return antwort("Gerettet", true);
        return readyResponse();
      },
    );
    renderApp();
    fireEvent.click(await screen.findByRole("button", { name: "Öffnen" }));
    const feld = await screen.findByDisplayValue("Vorher");
    fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    const retten = await screen.findByRole("button", {
      name: "Sicherung öffnen",
    });
    feld.focus();
    fireEvent.change(feld, { target: { value: "Nachher" } });
    messageMock
      .mockResolvedValueOnce("Abbrechen")
      .mockResolvedValueOnce("Verwerfen");
    fireEvent.click(retten);
    expect(invokeMock).toHaveBeenCalledWith(
      "aktualisiere_hld_altbestand",
      expect.anything(),
    );
    expect(messageMock).not.toHaveBeenCalled();
    await act(async () => beendeAenderung(antwort("Nachher", true)));
    expect(messageMock).toHaveBeenCalledOnce();
    expect(screen.getByDisplayValue("Nachher")).toBeVisible();
    expect(invokeMock.mock.calls.map(([name]) => name)).not.toContain(
      "oeffne_heldendatei_sicherung",
    );
    fireEvent.click(retten);
    expect(await screen.findByDisplayValue("Gerettet")).toBeVisible();
    expect(screen.queryByDisplayValue("Nachher")).not.toBeInTheDocument();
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

  it("setzt erst den gewählten Namen ein und übergibt die vollständige bearbeitete Biografie", async () => {
    const stand = snapshot();
    const biografie = {
      name: "Mein bisheriger Name",
      aussehen: "Sommersprossen",
      hintergrund: "Vom Hafen",
      motivation: "Eine eigene Werft",
    };
    stand.schritte[10].status = "abgeschlossen";
    stand.schritte[10].formular = { typ: "persoenlichkeit", ...biografie };
    stand.heldenentwurf.geschlecht = "weiblich";
    stand.heldenentwurf.auswahlen = {
      kultur: {
        status: "aufgeloest",
        katalogart: "kultur",
        id: "thorwal",
        anzeig_name: "Thorwal",
        katalogversion: "1",
        quelle: QUELLE,
      },
      rasse: {
        status: "aufgeloest",
        katalogart: "rasse",
        id: "mittellaender",
        anzeig_name: "Mittelländer",
        katalogversion: "1",
        quelle: QUELLE,
      },
      rassenvarianten: [],
      kulturvarianten: [],
      profession: null,
      professionsvarianten: [],
      weitere_professionen: [],
      paketwahlen: [],
    };
    configureReady(stand);
    renderApp();
    fireEvent.click(
      await screen.findByRole("button", { name: /Persönlichkeit/ }),
    );
    const name = await screen.findByRole("textbox", { name: "Name" });
    const oeffnen = screen.getByRole("button", { name: "Namensgenerator" });
    const anwenden = screen.getByRole("button", { name: "Übernehmen" });
    fireEvent.click(oeffnen);
    const gruppe = screen.getByRole("group", { name: "Namen einsetzen" });
    const vorschlaege = () => within(gruppe).getAllByRole("button");
    const erste = vorschlaege().map((button) => button.textContent!);
    expect(erste).toHaveLength(4);
    expect(erste.every((text) => text.endsWith("dottir"))).toBe(true);
    expect(screen.getByLabelText("Namensstil")).toHaveValue("Thorwal");
    expect(screen.getByLabelText("Vornamen")).toHaveValue("weiblich");
    fireEvent.click(screen.getByLabelText("Nur Vorname"));
    expect(vorschlaege().map((b) => b.textContent)).toEqual(
      erste.map((text) => text.split(" ")[0]),
    );
    fireEvent.click(screen.getByRole("button", { name: "Neu würfeln" }));
    for (const button of vorschlaege()) {
      expect(
        erste.some((text) => text.startsWith(button.textContent! + " ")),
      ).toBe(false);
    }
    fireEvent.keyDown(gruppe, { key: "Escape" });
    expect(oeffnen).toHaveAttribute("aria-expanded", "false");
    expect(name).toHaveValue(biografie.name);
    expect(anwenden).toBeDisabled();
    fireEvent.change(screen.getByLabelText("Hintergrund"), {
      target: { value: "Auf See" },
    });
    fireEvent.click(oeffnen);
    fireEvent.click(screen.getByLabelText("Nur Vorname"));
    fireEvent.change(screen.getByLabelText("Namensstil"), {
      target: { value: "Zwerge" },
    });
    fireEvent.change(screen.getByLabelText("Vornamen"), {
      target: { value: "maennlich" },
    });
    const vorschlag = vorschlaege()[0].textContent!;
    expect(vorschlag).toContain(" Sohn des ");
    expect(name).toHaveValue(biografie.name);
    fireEvent.click(vorschlaege()[0]);
    expect(name).toHaveFocus();
    expect(name).toHaveValue(vorschlag);
    expect(invokeMock).not.toHaveBeenCalledWith(
      "aktualisiere_wizard",
      expect.anything(),
    );
    const angepasst = vorschlag + " aus dem Norden";
    fireEvent.change(name, { target: { value: angepasst } });
    fireEvent.click(anwenden);
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("aktualisiere_wizard", {
        basisrevision: null,
        aenderung: {
          schritt: "persoenlichkeit",
          ...biografie,
          name: angepasst,
          hintergrund: "Auf See",
        },
      }),
    );
  });

  it("würfelt clientseitig und hält die Ergebnisse bearbeitbar", async () => {
    const wizardSnapshot = snapshot();
    wizardSnapshot.schritte[0].status = "abgeschlossen";
    wizardSnapshot.schritte[1].status = "aktuell";

    const rasse = paketformular("rasse");
    rasse.aktuelle_auswahl.eintrag = rasse.optionen[0].schluessel;
    rasse.wuerfe = [
      {
        id: "groesse",
        titel: "Größe",
        anzahl: 2,
        seiten: 20,
        bonus: 0,
        aktuelle_ergebnisse: [],
      },
    ];
    wizardSnapshot.schritte[1].formular = {
      typ: "paketauswahl",
      formular: rasse,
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
          dokument: { art: "hld-altbestand", altbestand: altbestand() },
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

    const herkunft = within(screen.getByLabelText("Herkunft"));
    for (const wert of [
      "neutral.hld",
      "held.xml",
      "0".repeat(64),
      "1".repeat(64),
      "5.5.3",
      "neutral",
      "DSA 4.1",
    ]) {
      expect(herkunft.getByText(wert)).toBeVisible();
    }
    expect(invokeMock).toHaveBeenCalledWith(
      "importiere_hld_eintrag",
      expect.objectContaining({ pfad: "J:\\Alt\\neutral.hld" }),
    );
  });
});
