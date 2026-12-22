import { fireEvent, render, screen, within } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import type {
  Heldenentwurf,
  WizardAenderungDto,
  WizardAusbildungszeitDto,
  WizardFormularDto,
  WizardPaketformularDto,
  WizardPaketaenderungDto,
  WizardPaketoptionDto,
  Zauberzustand,
} from "@heldenprogramm/contracts";
import { PaketwahlForm } from "./PaketwahlForm";
import { WizardStepForm } from "./WizardStepForm";
import { erstelleFormularentwurf } from "./wizardDraft";

const quelle = {
  quelle_id: "neutral",
  buchseiten: [{ von: 1, bis: 1 }],
  pdf_seiten: [{ von: 2, bis: 2 }],
  hinweis: null,
};
const option = (
  id: string,
  status: WizardPaketoptionDto["status"] = "passend",
): WizardPaketoptionDto => ({
  schluessel: { katalogart: "profession", id },
  anzeig_name: id,
  kategorie: "Berufe",
  suchbegriffe: ["Schreibvariante"],
  basis_id: null,
  kosten_gp: 0,
  status,
  gruende: status === "gesperrt" ? ["Expliziter Ausschluss"] : [],
  quelle,
});
const formular = (): WizardPaketformularDto => ({
  kataloghinweis: null,
  bereich: "profession",
  optionen: [
    option("zulaessig"),
    option("freigabe", "freigabe-erforderlich"),
    option("gesperrt", "gesperrt"),
  ],
  varianten: [],
  gebundene_varianten: [],
  wahlgruppen: [],
  wuerfe: [],
  voraussetzungen: [],
  wirkungen: [],
  gp_kosten: null,
  freigaben: [],
  aktuelle_auswahl: {
    bereich: "profession",
    eintrag: null,
    varianten: [],
    paketwahlen: [],
    wuerfe: {},
    freigaben: [],
  },
});

function pruefschule(): WizardAusbildungszeitDto {
  const rep = {
    status: "aufgeloest",
    katalogart: "repraesentation",
    id: "eigene",
  } as const;
  const spruch = (id: string) =>
    ({ status: "aufgeloest", katalogart: "zauber", id }) as const;
  const merkmal = (id: string) =>
    ({ status: "aufgeloest", katalogart: "merkmal", id }) as const;
  return {
    profil: "zulaessig",
    zeit: null,
    lehrzauber: [],
    bezeichnungen: {
      grund: "Prüfzauber",
      a: "Abneigung",
      b: "Unkenntnis",
      extra: "Formel A",
      mehr: "Formel B",
      fremd: "Andere Schule",
      mut: "Mutprobe",
    },
    regel: {
      ab_bf: null,
      schliessung_bf: 200,
      ereignis: "Schließung",
      hinweis: "Vorgaben der Prüfschule.",
      uebliche_kulturen: [],
      wandelschule: {
        grundzauber: spruch("grund"),
        formen: [spruch("erste"), spruch("zweite"), spruch("dritte")],
        tierarten: ["Eule", "Luchs", "Falke", "Otter"],
        nachteile: [
          { merkmal: merkmal("a"), wert: 8, bezug: "Zielgruppe A" },
          { merkmal: merkmal("b"), wert: 5, bezug: "Lebensbereich B" },
        ],
        verbotene_merkmale: [],
        erschwerte_merkmale: [],
        ausnahmen: [],
        ausgeschlossen: [],
        besondere_lehre: [spruch("mut")],
        mu_minimum: 12,
        in_minimum: 14,
        leiterzauber: [spruch("extra"), spruch("mehr")],
        leiterrepraesentation: { ...rep, id: "fremd" },
      },
      lehrangebot: {
        repraesentation: rep,
        ab_verbreitung: 4,
        gilde_ab_bf: null,
        gildenzauber: [],
        ausgeschlossen: [],
        hinweis: "Lehrangebot der Prüfschule.",
      },
    },
  };
}

function zeigeSchule(
  schule: WizardAusbildungszeitDto,
  wahlgruppen: WizardPaketformularDto["wahlgruppen"] = [],
) {
  const f = formular();
  f.historische_ausbildung = schule;
  f.wahlgruppen = wahlgruppen;
  f.aktuelle_auswahl.eintrag = f.optionen[0].schluessel;
  const form: WizardFormularDto = { typ: "paketauswahl", formular: f };
  const onChange = vi.fn<(d: WizardAenderungDto) => void>();
  const anzeigen = (draft: WizardAenderungDto | null) => (
    <WizardStepForm
      formular={form}
      draft={draft}
      entwurf={{ zauber: null } as Heldenentwurf}
      aussehen={null}
      onChange={onChange}
      renderSource={() => null}
    />
  );
  const { rerender } = render(anzeigen(erstelleFormularentwurf(form)));
  const aktualisieren = () => rerender(anzeigen(onChange.mock.lastCall![0]));
  const aendere = (name: RegExp, value: string) => {
    fireEvent.change(screen.getByLabelText(name), { target: { value } });
    aktualisieren();
  };
  const klicke = (name: RegExp) => {
    fireEvent.click(screen.getByLabelText(name));
    aktualisieren();
  };
  return { onChange, aktualisieren, aendere, klicke };
}

it("trennt gemeinsame Lehre, allgemeine Formeln und Freigabe und entfernt die aktivierte Formel aus der Liste", () => {
  const schule = pruefschule();
  delete schule.regel.wandelschule;
  schule.regel.gemeinsame_lehre = {
    verpflichtungen: {
      status: "aufgeloest",
      katalogart: "merkmal",
      id: "pflicht",
    },
    gegenueber: "Lehrgemeinschaft",
    weitere_zauber: [
      { status: "aufgeloest", katalogart: "zauber", id: "extra" },
    ],
    spaetere_zauber: [
      { status: "aufgeloest", katalogart: "zauber", id: "spaeter" },
    ],
  };
  schule.lehrzauber = ["extra", "mehr", "mut"].map((id) => ({
    id,
    anzeig_name: schule.bezeichnungen![id],
    ap: 4,
    spalte: "d",
    freigabe: id === "mut",
    repraesentation: "Eigene",
  }));
  const { aendere, onChange } = zeigeSchule(schule);
  aendere(/Ausbildungsabschluss/, "190");
  aendere(/Abenteuerbeginn/, "201");
  for (const [name, text] of [
    ["Gemeinsame Lehre beider Zweige", "Formel A"],
    ["Frei zugängliche Formeln", "Formel B"],
    ["Mit Zustimmung der Spielleitung", "Mutprobe"],
  ]) {
    const gruppe = screen.getByRole("group", { name });
    expect(within(gruppe).getByRole("option")).toHaveTextContent(text);
  }
  aendere(/Zusatzzauber für Start-AP/, "extra");
  expect(onChange.mock.lastCall![0]).toMatchObject({
    schritt: "professionszeit",
    zeit: { zusatzzauber: ["extra"] },
  });
  expect(
    screen.queryByRole("group", { name: "Gemeinsame Lehre beider Zweige" }),
  ).not.toBeInTheDocument();
});

function regulaereSchule() {
  const s = pruefschule();
  delete s.regel.wandelschule;
  s.regel.ab_bf = null;
  s.regel.schliessung_bf = null;
  s.zeit = null;
  s.regel.regulaere_lehre = {
    verpflichtungen: {
      status: "aufgeloest",
      katalogart: "merkmal",
      id: "pflicht",
    },
    gegenueber: "Akademie",
    weitere_zauber: [
      { status: "aufgeloest", katalogart: "zauber", id: "extra" },
    ],
    bester_ruf: [{ status: "aufgeloest", katalogart: "zauber", id: "mut" }],
    ausgeschlossen: [],
    ritualunterricht: {
      kenntnis: {
        status: "aufgeloest",
        katalogart: "fertigkeit",
        id: "kenntnis",
      },
      ritual: { status: "aufgeloest", katalogart: "ritual", id: "ritual" },
      sonderfertigkeit: {
        status: "aufgeloest",
        katalogart: "sonderfertigkeit",
        id: "kauf",
      },
      leiteigenschaft: "kl",
    },
  };
  s.lehrzauber = ["extra", "mut"].map((id) => ({
    id,
    anzeig_name: s.bezeichnungen![id],
    ap: 4,
    spalte: "d",
    freigabe: id === "mut",
    repraesentation: "Eigene",
  }));
  return s;
}

it("bindet die Stichtagswahl an das jeweilige Gildenereignis", () => {
  const s = regulaereSchule();
  s.regel.regulaere_lehre!.gildenwechsel = {
    bisher: "Erste Gilde",
    danach: "Zweite Gilde",
    austritt_bf: 900,
    beitritt_bf: 902,
    austritt: "Austrittsdatum",
    beitritt: "Aufnahmebeschluss",
    neues_geloebnis: "Neue Ordnung",
    quelle,
  };
  const { aendere, onChange } = zeigeSchule(s);
  expect(
    screen.queryByLabelText(/Zeitpunkt des Abschlusses/),
  ).not.toBeInTheDocument();
  aendere(/Abschlussjahr in BF/, "900");
  aendere(/Zeitpunkt des Abschlusses.*Austrittsdatum/, "false");
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: { aufnahme: { ab_stichtag: false } },
  });
  aendere(/Abschlussjahr in BF/, "902");
  expect(
    screen.getByLabelText(/Zeitpunkt des Abschlusses.*Aufnahmebeschluss/),
  ).toHaveValue("");
  aendere(/Zeitpunkt des Abschlusses/, "true");
  aendere(/Abschlussjahr in BF/, "901");
  expect(
    screen.queryByLabelText(/Zeitpunkt des Abschlusses/),
  ).not.toBeInTheDocument();
  expect(onChange.mock.lastCall![0]).not.toHaveProperty(
    "zeit.aufnahme.ab_stichtag",
  );
});

it("zeigt den früheren Unterricht mit beiden Grenzjahren und erlaubt die Rückkehr zum heutigen Lehrplan", () => {
  const s = regulaereSchule();
  s.regel.regulaere_lehre!.frueherer_unterricht = {
    ab_bf: 900,
    bis_bf: 912,
    repraesentation: {
      status: "aufgeloest",
      katalogart: "repraesentation",
      id: "fremd",
    },
    zauber: [{ status: "aufgeloest", katalogart: "zauber", id: "extra" }],
  };
  const { aendere, onChange } = zeigeSchule(s);
  expect(
    screen.getByText(/von 900 bis einschließlich 912 BF/),
  ).toBeInTheDocument();
  expect(screen.getByLabelText(/Abschlussjahr in BF/)).toHaveAttribute(
    "min",
    "900",
  );
  aendere(/Abschlussjahr in BF/, "912");
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: { abschluss_bf: 912 },
  });
  aendere(/Abschlussjahr in BF/, "");
  expect(onChange.mock.lastCall![0]).toMatchObject({ zeit: null });
});

it("bindet eine Lehrplanerweiterung an das optionale Abschlussjahr und nennt die Aufnahmebedingung", () => {
  const s = regulaereSchule();
  const lehre = s.regel.regulaere_lehre!;
  lehre.ausnahmepruefung =
    "Bei unüblicher Herkunft muss die Eignung bestätigt werden.";
  lehre.lehrplanerweiterung = {
    ab_bf: 1033,
    zauber: [{ status: "aufgeloest", katalogart: "zauber", id: "extra" }],
  };
  const { aendere, onChange } = zeigeSchule(s);
  expect(screen.getByText(/Bei unüblicher Herkunft/)).toBeInTheDocument();
  expect(screen.getByText(/Ab dem Abschlussjahr 1033 BF/)).toBeInTheDocument();
  expect(screen.queryByLabelText(/Spielbeginn/)).not.toBeInTheDocument();
  aendere(/Abschlussjahr in BF/, "1033");
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: { abschluss_bf: 1033, spielbeginn_bf: null },
  });
  aendere(/Abschlussjahr in BF/, "");
  expect(onChange.mock.lastCall![0]).toMatchObject({ zeit: null });
});

it("fragt die Tierart nur für den gewählten Startzauber und entfernt sie beim Wechsel", () => {
  const s = regulaereSchule();
  const lehre = s.regel.regulaere_lehre!;
  lehre.tiergestalt_wahlgruppe = "wahl";
  lehre.tiergestalt = {
    zauber: { status: "aufgeloest", katalogart: "zauber", id: "form" },
    tierarten: ["Luchs"],
  };
  const ursprung = formular().optionen[0].schluessel;
  const { klicke, aendere, onChange } = zeigeSchule(s, [
    {
      ursprung,
      id: "wahl",
      titel: "Startformel",
      minimum: 1,
      maximum: 1,
      verschieden: true,
      punktebudget: null,
      maximum_pro_option: null,
      aktuelle_wahl: {
        ursprung,
        wahlgruppen_id: "wahl",
        gewaehlt: [],
        punkteverteilung: null,
      },
      optionen: ["form", "traum"].map((id) => ({
        ...option(id),
        schluessel: { katalogart: "zauber", id },
      })),
    },
  ]);
  expect(screen.queryByLabelText(/Tierart für/)).toBeNull();
  klicke(/^form/);
  aendere(/Tierart für/, "Luchs");
  aendere(/Zusatzzauber für Start-AP/, "extra");
  klicke(/^traum/);
  expect(screen.queryByLabelText(/Tierart für/)).toBeNull();
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: { zusatzzauber: ["extra"] },
  });
  expect(onChange.mock.lastCall![0]).not.toHaveProperty("zeit.aufnahme");
});
it("begrenzt die gemeinsame Fremdwahl und lässt andere Formeln frei", () => {
  const s = regulaereSchule();
  const lehre = s.regel.regulaere_lehre!;
  const formel = (id: string) =>
    ({ status: "aufgeloest", katalogart: "zauber", id }) as const;
  lehre.weitere_zauber = [];
  lehre.bester_ruf = [];
  lehre.fremdzauber_einzelwahl = [formel("extra"), formel("mut")];
  lehre.fremdunterricht = ["extra", "mut", "mehr"].map((id) => ({
    repraesentation: {
      status: "aufgeloest",
      katalogart: "repraesentation",
      id,
    },
    zauber: [formel(id)],
  }));
  s.lehrzauber[1].freigabe = false;
  s.lehrzauber.push({
    ...s.lehrzauber[0],
    id: "mehr",
    anzeig_name: "Formel B",
  });
  const { aendere, aktualisieren } = zeigeSchule(s);
  aendere(/Zusatzzauber für Start-AP/, "extra");
  expect(screen.queryByRole("option", { name: /Mutprobe/ })).toBeNull();
  expect(screen.getByRole("option", { name: /Formel B/ })).toBeInTheDocument();
  fireEvent.click(
    screen.getByRole("button", { name: /Formel A als Zusatzzauber abwählen/ }),
  );
  aktualisieren();
  expect(screen.getByRole("option", { name: /Mutprobe/ })).toBeInTheDocument();
});

it("hält die feste Tierart beim Ändern der Jahresangaben fest", () => {
  const s = regulaereSchule();
  s.regel.ab_bf = 1001;
  const lehre = s.regel.regulaere_lehre!;
  delete lehre.ritualunterricht;
  lehre.tiergestalt = {
    zauber: { status: "aufgeloest", katalogart: "zauber", id: "fest" },
    tierarten: ["Luchs"],
  };
  const { aendere, onChange } = zeigeSchule(s);
  aendere(/Tierart für/, "Luchs");
  aendere(/Ausbildungsabschluss/, "1002");
  aendere(/Abenteuerbeginn/, "1003");
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: {
      abschluss_bf: 1002,
      spielbeginn_bf: 1003,
      aufnahme: { tierart: "Luchs" },
    },
  });
  aendere(/Ausbildungsabschluss/, "");
  aendere(/Abenteuerbeginn/, "");
  expect(screen.getByLabelText(/Tierart für/)).toHaveValue("Luchs");
});

it("trennt Fremdunterricht, Selbststudium und Gastlehre bei fester Tierart ohne Aufnahmefrage", () => {
  const s = regulaereSchule();
  const lehre = s.regel.regulaere_lehre!;
  delete lehre.ritualunterricht;
  const formel = (id: string) =>
    ({ status: "aufgeloest", katalogart: "zauber", id }) as const;
  const repraesentation = {
    status: "aufgeloest",
    katalogart: "repraesentation",
    id: "fremd",
  } as const;
  lehre.weitere_zauber = [];
  lehre.bester_ruf = [];
  lehre.tiergestalt = { zauber: formel("fest"), tierarten: ["Luchs"] };
  lehre.selbststudium = [formel("lesen")];
  lehre.fremdunterricht = [
    { repraesentation, zauber: [formel("extra")] },
    {
      repraesentation,
      zauber: [formel("mut")],
      bedingung: "Nur unter Aufsicht.",
    },
  ];
  s.lehrzauber.push({
    ...s.lehrzauber[0],
    id: "lesen",
    anzeig_name: "Lesen",
    selbststudium: true,
  });
  const { aendere, onChange } = zeigeSchule(s);
  expect(screen.queryByText(/Bekennt sich/)).not.toBeInTheDocument();
  aendere(/Tierart für/, "Luchs");
  const gruppe = (id: string) => {
    const zeilen = document.querySelectorAll(`option[value="${id}"]`);
    expect(zeilen).toHaveLength(1);
    return zeilen[0].parentElement?.getAttribute("label");
  };
  expect(gruppe("extra")).toBe("Unterricht in fremder Repräsentation");
  expect(gruppe("mut")).toBe(
    "Unterricht in fremder Repräsentation mit Zustimmung",
  );
  expect(gruppe("lesen")).toBe("Nur im Selbststudium");
  aendere(/Zusatzzauber für Start-AP/, "mut");
  expect(screen.getByText(/Nur unter Aufsicht/)).toBeInTheDocument();
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: {
      aufnahme: { tierart: "Luchs", bekenntnis: null },
      zusatzzauber: ["mut"],
    },
  });
});

it("fragt die Tierart nur für die gewählte Zusatzformel ab und entfernt sie bei Abwahl", () => {
  const s = regulaereSchule();
  const lehre = s.regel.regulaere_lehre!;
  delete lehre.ritualunterricht;
  lehre.lehrfreigabe = {
    ab_verbreitung: 3,
    seltene_zauber: [],
    bedingung: "Eignung bestätigen",
    tiergestalt: {
      zauber: { status: "aufgeloest", katalogart: "zauber", id: "mut" },
      tierarten: ["Luchs", "Fuchs"],
    },
  };
  lehre.bester_ruf = [];
  const { aendere, klicke, onChange } = zeigeSchule(s);
  expect(screen.queryByLabelText(/Tierart für/)).not.toBeInTheDocument();
  aendere(/Zusatzzauber für Start-AP/, "mut");
  expect(screen.queryByText(/Bekennt sich/)).not.toBeInTheDocument();
  aendere(/Tierart für/, "Luchs");
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: {
      aufnahme: { tierart: "Luchs", bekenntnis: null, zusatzbindung: false },
    },
  });
  klicke(/als Zusatzzauber abwählen/);
  expect(screen.queryByLabelText(/Tierart für/)).not.toBeInTheDocument();
  expect(onChange.mock.lastCall![0]).not.toHaveProperty("zeit.aufnahme");
});

it("trennt seltene Lehrformeln von der allgemeinen Einzelentscheidung und zeigt die feste Verpflichtung", () => {
  const s = regulaereSchule();
  const lehre = s.regel.regulaere_lehre!;
  delete lehre.ritualunterricht;
  lehre.lehrfreigabe = {
    ab_verbreitung: 3,
    seltene_zauber: lehre.bester_ruf,
    bedingung: "Die Spielleitung prüft die Eignung.",
  };
  lehre.bester_ruf = [];
  s.lehrzauber.push({
    ...s.lehrzauber[1],
    id: "dritte-formel",
    anzeig_name: "Dritte Formel",
  });
  const { aendere, onChange } = zeigeSchule(s);
  expect(
    screen.getByText(/Verpflichtungen gegenüber Akademie/),
  ).toBeInTheDocument();
  expect(screen.getByText(/prüft die Eignung/)).toBeInTheDocument();
  expect(screen.queryByText(/Bekennt sich/)).not.toBeInTheDocument();
  const gruppe = (id: string) =>
    document
      .querySelector(`option[value="${id}"]`)
      ?.parentElement?.getAttribute("label");
  expect(gruppe("mut")).toBe("Seltene Formeln mit Zustimmung der Spielleitung");
  expect(gruppe("dritte-formel")).toBe("Mit Zustimmung der Spielleitung");
  aendere(/Zusatzzauber für Start-AP/, "mut");
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: { zusatzzauber: ["mut"] },
  });
});

it("speichert die Aufnahme und die wählbare Bindung unabhängig vom Lehrzauber", () => {
  const s = regulaereSchule();
  const lehre = s.regel.regulaere_lehre!;
  lehre.aufnahme = {
    bekenntnis: "Beispielglauben",
    zusatzbindung: "dem Orden",
    reisekleidung: {
      status: "aufgeloest",
      katalogart: "ausruestung",
      id: "standard",
    },
    reisegewand: {
      status: "aufgeloest",
      katalogart: "ausruestung",
      id: "gewand",
    },
    bedingte_zauber: lehre.bester_ruf,
    lehrbedingung: "Guten Ruf bestätigen.",
  };
  lehre.bester_ruf = [];
  const { aendere, onChange, klicke } = zeigeSchule(s);
  expect(screen.getByLabelText(/Bekennt sich/)).toHaveValue("");
  aendere(/Bekennt sich/, "false");
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: { aufnahme: { bekenntnis: false } },
  });
  aendere(/Bekennt sich/, "true");
  klicke(/Zusätzliche Verpflichtung/);
  expect(
    screen.getByRole("group", { name: "Besondere Unterrichtsbedingungen" }),
  ).toHaveTextContent("Mutprobe");
  aendere(/Zusatzzauber für Start-AP/, "mut");
  expect(onChange.mock.lastCall![0]).toMatchObject({
    schritt: "professionszeit",
    zeit: {
      aufnahme: { bekenntnis: true, zusatzbindung: true },
      zusatzzauber: ["mut"],
    },
  });
});

it("fragt die persönliche Aufnahmebedingung ohne Bekenntnis oder Ordensbindung ab", () => {
  const s = regulaereSchule();
  s.regel.regulaere_lehre!.aufnahme = {
    aufnahmefrage: "Gehört die Figur zur Familie?",
    bedingte_zauber: [],
  };
  const { aendere, onChange } = zeigeSchule(s);
  expect(screen.queryByLabelText(/Bekennt sich/)).not.toBeInTheDocument();
  expect(screen.getByLabelText(/Gehört die Figur/)).toHaveValue("");
  for (const wert of ["true", "false", ""]) {
    aendere(/Gehört die Figur/, wert);
    expect(onChange.mock.lastCall![0]).toMatchObject({
      schritt: "professionszeit",
      zeit: {
        aufnahme: {
          bekenntnis: wert === "" ? null : wert === "true",
          zusatzbindung: false,
        },
      },
    });
  }
});

it("fragt das Bekenntnis auch bei einer Schule ohne Ordensbindung ab", () => {
  const s = regulaereSchule();
  const lehre = s.regel.regulaere_lehre!;
  lehre.aufnahme = {
    bekenntnis: "Beispielglauben",
    bedingte_zauber: lehre.bester_ruf,
    lehrbedingung: "Unterricht bestätigen.",
  };
  lehre.bester_ruf = [];
  delete lehre.gegenueber;
  delete lehre.verpflichtungen;
  delete lehre.ritualunterricht;
  const { aendere, onChange } = zeigeSchule(s);
  expect(screen.getByRole("group", { name: "Aufnahme" })).toBeInTheDocument();
  expect(screen.queryByText(/Verpflichtung/)).not.toBeInTheDocument();
  expect(
    screen.queryByLabelText(/Ausbildungsabschluss/),
  ).not.toBeInTheDocument();
  aendere(/Bekennt sich/, "true");
  aendere(/Zusatzzauber für Start-AP/, "mut");
  expect(onChange.mock.lastCall![0]).toMatchObject({
    schritt: "professionszeit",
    zeit: {
      aufnahme: { bekenntnis: true, zusatzbindung: false },
      zusatzzauber: ["mut"],
    },
  });
});

it("zeigt den Schulkodex und ein Bekenntnis ohne weitere Unterrichtsbedingung", () => {
  const s = regulaereSchule();
  const lehre = s.regel.regulaere_lehre!;
  lehre.aufnahme = {
    bekenntnis: "Beispielglauben",
    bedingte_zauber: [],
    tiergestalt: {
      zauber: { status: "aufgeloest", katalogart: "zauber", id: "form" },
      tierarten: ["Luchs", "Fuchs"],
    },
  };
  lehre.kodex = {
    prinzipientreue: {
      status: "aufgeloest",
      katalogart: "merkmal",
      id: "treue",
    },
    prinzipien: "Das überlieferte Wissen bewahren.",
  };
  lehre.lehrliste = lehre.bester_ruf;
  lehre.bester_ruf = [];
  delete lehre.gegenueber;
  delete lehre.verpflichtungen;
  delete lehre.ritualunterricht;
  s.lehrzauber = s.lehrzauber.map((z) => ({ ...z, freigabe: false }));
  const { aendere, onChange } = zeigeSchule(s);
  expect(screen.getByText(/Das überlieferte Wissen/)).toBeInTheDocument();
  expect(
    screen.queryByText(/Besondere Unterrichtsbedingungen/),
  ).not.toBeInTheDocument();
  expect(screen.queryByText(/Verpflichtung/)).not.toBeInTheDocument();
  aendere(/Tierart für/, "Luchs");
  aendere(/Bekennt sich/, "true");
  aendere(/Zusatzzauber für Start-AP/, "extra");
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: {
      aufnahme: { bekenntnis: true, zusatzbindung: false, tierart: "Luchs" },
      zusatzzauber: ["extra"],
    },
  });
});

it("erfasst den ersten Bordjahrgang ohne Schließung und trennt das zusätzliche Lehrangebot", () => {
  const s = regulaereSchule();
  s.regel.ab_bf = 1001;
  s.regel.ereignis = "Erste Abschlüsse";
  const l = s.regel.regulaere_lehre!;
  delete l.ritualunterricht;
  l.bordunterricht = {
    fremdsprachenwahl: "sprache",
    sprachbedingungen: {},
    bordzauber: l.weitere_zauber,
  };
  l.weitere_zauber = [];
  const { aendere, onChange } = zeigeSchule(s);
  expect(screen.getByText(/beginnt 1001 BF/)).toBeInTheDocument();
  expect(screen.queryByText(/null BF|Schließung/)).not.toBeInTheDocument();
  expect(
    screen.getByText(/Verpflichtungen gegenüber Akademie/),
  ).toBeInTheDocument();
  aendere(/Ausbildungsabschluss/, "1001");
  aendere(/Abenteuerbeginn/, "1003");
  expect(
    screen.getByRole("group", { name: "Zusätzliche Formeln des Schulschiffs" }),
  ).toBeInTheDocument();
  aendere(/Zusatzzauber für Start-AP/, "extra");
  expect(onChange.mock.lastCall![0]).toMatchObject({
    schritt: "professionszeit",
    zeit: {
      abschluss_bf: 1001,
      spielbeginn_bf: 1003,
      vor_schliessung: null,
      zusatzzauber: ["extra"],
    },
  });
});

it("erläutert die Lernerschwernis bei regulärer Lehre ohne Aufnahmefragen", () => {
  const s = regulaereSchule();
  s.regel.regulaere_lehre = {
    weitere_zauber: s.regel.regulaere_lehre!.weitere_zauber,
    bester_ruf: [],
    ausgeschlossen: [],
    lernerschwernis: { merkmale: ["schaden"], ausnahmen: ["antimagie"] },
  };
  const { aendere, onChange } = zeigeSchule(s);
  expect(
    screen.getByText(/Zuschlag zählt pro Formel nur einmal/),
  ).toBeInTheDocument();
  expect(
    screen.queryByLabelText(/Bekennt sich|Ausbildungsabschluss/),
  ).not.toBeInTheDocument();
  aendere(/Zusatzzauber für Start-AP/, "extra");
  const schritt = onChange.mock.lastCall![0];
  if (schritt.schritt !== "professionszeit")
    throw new Error("Falscher Schritt");
  const { zeit } = schritt;
  expect(zeit).toMatchObject({ zusatzzauber: ["extra"] });
  expect(zeit).not.toHaveProperty("aufnahme");
});

it("zeigt regulären Unterricht und Freigaben ohne Zeitfelder und aktiviert einen Zusatzzauber", () => {
  const s = regulaereSchule();
  const { aendere, onChange } = zeigeSchule(s);
  expect(
    screen.queryByLabelText(
      /Ausbildungsabschluss|Abenteuerbeginn|Zusätzliche Lehrjahre/,
    ),
  ).not.toBeInTheDocument();
  expect(
    screen.getByRole("group", { name: "Erweiterter Lehrplan der Akademie" }),
  ).toHaveTextContent("Formel A");
  expect(
    screen.getByRole("group", { name: "Mit Zustimmung der Spielleitung" }),
  ).toHaveTextContent("Mutprobe");
  aendere(/Zusatzzauber für Start-AP/, "extra");
  expect(onChange.mock.lastCall![0]).toMatchObject({
    schritt: "professionszeit",
    zeit: { abschluss_bf: null, spielbeginn_bf: null, zusatzzauber: ["extra"] },
  });
});

function pruefzauber() {
  return {
    katalog: {
      status: "aufgeloest",
      katalogart: "zauber",
      id: "spruch",
      anzeig_name: "Testzauber",
      katalogversion: "1",
      quelle,
    },
    aktiviert: true,
    startwert_aus_paketen: 3,
    steigerungen: [],
    endwert: 3,
    komplexitaet: "c",
    effektive_steigerungsspalte: "e",
    repraesentation: {
      status: "aufgeloest",
      katalogart: "repraesentation",
      id: "fremd",
      anzeig_name: "Andere Schule",
      katalogversion: "1",
      quelle,
    },
    eigene_repraesentation: false,
    hauszauber: false,
    merkmale: [],
    begabung_zauber: false,
  } satisfies Zauberzustand;
}

function pruefkonzil(mitHexalogien = false) {
  const schule = pruefschule();
  delete schule.regel.wandelschule;
  schule.regel.schliessung_bf = null;
  schule.regel.konzil = {
    hexalogien: mitHexalogien
      ? [
          ["a", "b", "c", "d", "e", "f"].map(
            (id) =>
              ({
                status: "aufgeloest",
                katalogart: "zauber",
                id,
              }) as const,
          ),
        ]
      : [],
    mindestjahre: 3,
    uebliche_jahre: 5,
    prinzipientreue: {
      status: "aufgeloest",
      katalogart: "merkmal",
      id: "pflicht",
    },
    prinzipien: "Beispielpflicht",
    druidisch: {
      status: "aufgeloest",
      katalogart: "repraesentation",
      id: "fremd",
    },
    druidische_zauber: [
      { status: "aufgeloest", katalogart: "zauber", id: "extra" },
    ],
    weitere_zauber: [
      { status: "aufgeloest", katalogart: "zauber", id: "mehr" },
    ],
    ausgeschlossen: [{ status: "aufgeloest", katalogart: "zauber", id: "mut" }],
    verbotene_merkmale: ["daemonisch"],
    abgeratene_merkmale: ["einfluss"],
  };
  schule.lehrzauber = [
    {
      id: "extra",
      anzeig_name: "Formel A",
      ap: 5,
      spalte: "e",
      freigabe: false,
      repraesentation: "Andere Schule",
    },
    {
      id: "mehr",
      anzeig_name: "Formel B",
      ap: 3,
      spalte: "c",
      freigabe: false,
      repraesentation: "Eigene",
      abgeraten: true,
    },
  ];
  return schule;
}

it("bietet die Konzilslehre am Elternprofil ohne Zeitpflicht mit frei ergänzbaren Lehrjahren und druidischer Auswahl an", () => {
  const { aendere, onChange, aktualisieren, klicke } =
    zeigeSchule(pruefkonzil());
  expect(screen.queryByLabelText(/Expertenregel für Hexalogien/)).toBeNull();
  expect(screen.queryByLabelText(/Ausbildungsabschluss/)).toBeNull();
  expect(screen.queryByLabelText(/Abenteuerbeginn/)).toBeNull();
  expect(screen.queryByText(/null BF|Schließung/)).toBeNull();
  expect(screen.getByText(/Beispielpflicht/)).toBeVisible();
  const feld = screen.getByRole("spinbutton", {
    name: "Zusätzliche Lehrjahre am Konzil",
  });
  expect(feld).toHaveAttribute("min", "3");
  expect(feld).toHaveAttribute("placeholder", "5");
  expect(
    within(
      screen.getByRole("group", { name: "Druidische Formeln des Konzils" }),
    ).getByRole("option"),
  ).toHaveTextContent("Formel A · 5 AP · Andere Schule · Spalte E");
  expect(
    within(
      screen.getByRole("group", { name: "Weitere Formeln des Konzils" }),
    ).getByRole("option"),
  ).toHaveTextContent("Vom Konzil abgeraten");
  aendere(/Zusätzliche Lehrjahre/, "4");
  aendere(/Zusatzzauber für Start-AP/, "extra");
  expect(onChange.mock.lastCall![0]).toMatchObject({
    schritt: "professionszeit",
    zeit: {
      abschluss_bf: null,
      spielbeginn_bf: null,
      zusaetzliche_lehrjahre: 4,
      zusatzzauber: ["extra"],
    },
  });
  fireEvent.click(
    screen.getByRole("button", { name: "Übliche Lehrzeit verwenden" }),
  );
  aktualisieren();
  expect(feld).toHaveValue(null);
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: { zusatzzauber: ["extra"] },
  });
  klicke(/Formel A als Zusatzzauber abwählen/);
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: { zusatzzauber: [] },
  });
});

it("übernimmt die freiwillige Hexalogieregel unabhängig von Lehrjahren und Zusatzzaubern", () => {
  const schule = pruefkonzil(true);
  const { onChange, aendere, klicke } = zeigeSchule(schule);
  const name = /Expertenregel für Hexalogien/;
  expect(screen.getByLabelText(name)).not.toBeChecked();
  expect(screen.getByText(/eine Spalte günstiger.*Gegenelement/)).toBeVisible();
  klicke(name);
  aendere(/Zusätzliche Lehrjahre/, "3");
  aendere(/Zusätzliche Lehrjahre/, "");
  expect(screen.getByLabelText(name)).toBeChecked();
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: { hexalogien_anwenden: true, zusatzzauber: [] },
  });
  klicke(name);
  expect(onChange.mock.lastCall![0]).toMatchObject({ zeit: null });
  aendere(/Zusatzzauber für Start-AP/, "extra");
  klicke(name);
  klicke(name);
  expect(screen.getByLabelText(name)).not.toBeChecked();
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: { hexalogien_anwenden: undefined, zusatzzauber: ["extra"] },
  });
});

it("zeigt eine im neuen Element enthaltene Zusatzformel nur als Paketzauber und behält die Eingabe für den Rückwechsel", () => {
  const schule = pruefkonzil(true);
  const f = formular();
  f.aktuelle_auswahl.eintrag = f.optionen[0].schluessel;
  f.historische_ausbildung = schule;
  const zeit = {
    profil: schule.profil,
    abschluss_bf: null,
    spielbeginn_bf: null,
    vor_schliessung: null,
    zusatzzauber: ["spruch"],
    hexalogien_anwenden: true,
  };
  schule.zeit = { ...zeit, zusatzzauber: [] };
  const onChange = vi.fn<(d: WizardAenderungDto) => void>();
  const anzeigen = (aktuell: boolean, start: number | null) => {
    const entwurf: Pick<Heldenentwurf, "zauber"> = {
      zauber: { spruch: { ...pruefzauber(), startwert_aus_paketen: start } },
    };
    return (
      <WizardStepForm
        formular={{ typ: "paketauswahl", formular: f }}
        draft={{
          schritt: "professionszeit",
          auswahl: f.aktuelle_auswahl,
          zeit,
        }}
        entwurf={entwurf as Heldenentwurf}
        vorschauAktuell={aktuell}
        aussehen={null}
        onChange={onChange}
        renderSource={() => null}
      />
    );
  };
  const abwaehlen = /Testzauber als Zusatzzauber abwählen/;
  const { rerender } = render(anzeigen(false, 3));
  expect(screen.getByLabelText(abwaehlen)).toBeEnabled();
  rerender(anzeigen(true, 3));
  expect(screen.queryByLabelText(abwaehlen)).toBeNull();
  expect(screen.queryByText(/Lehrangebot prüfen/)).toBeNull();
  expect(
    screen.getByRole("region", { name: "Übernommene Startzauber" }),
  ).toHaveTextContent("Testzauber");
  fireEvent.change(screen.getByLabelText(/Zusätzliche Lehrjahre/), {
    target: { value: "4" },
  });
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: { ...zeit, zusaetzliche_lehrjahre: 4 },
  });
  schule.zeit = zeit;
  rerender(anzeigen(true, null));
  expect(screen.getByLabelText(abwaehlen)).toBeEnabled();
});

it("ordnet den Abschluss nach dem Umsturz ein und weist den Zuschlag vor der Aktivierung aus", () => {
  const schule = pruefschule();
  delete schule.regel.wandelschule;
  schule.regel.ereignis = "Umsturz 200 BF";
  schule.regel.ab_bf = 200;
  schule.regel.elementarschule = {
    verpflichtungen: {
      status: "aufgeloest",
      katalogart: "merkmal",
      id: "pflicht",
    },
    gegenueber: "der neuen Leitung",
    weitere_zauber: [
      { status: "aufgeloest", katalogart: "zauber", id: "extra" },
    ],
    selbststudium: ["hellsicht"],
  };
  schule.lehrzauber = [
    {
      id: "extra",
      anzeig_name: "Formel A",
      ap: 4,
      spalte: "d",
      freigabe: false,
      selbststudium: true,
      repraesentation: "Eigene",
    },
  ];
  const { aendere, onChange, klicke } = zeigeSchule(schule);
  aendere(/Ausbildungsabschluss/, "200");
  expect(screen.getByRole("option", { name: "Nach dem Umsturz" })).toHaveValue(
    "nach",
  );
  aendere(/Zeitpunkt des Abschlusses/, "nach");
  aendere(/Abenteuerbeginn/, "211");
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: { vor_schliessung: false },
  });
  const gruppe = screen.getByRole("group", {
    name: "Besonderes Lehrangebot nach dem Umsturz",
  });
  expect(within(gruppe).getByRole("option")).toHaveTextContent(
    "Formel A · 4 AP · Eigene · Spalte D · Selbststudium (+1 Spalte)",
  );
  aendere(/Zusatzzauber für Start-AP/, "extra");
  klicke(/Formel A als Zusatzzauber abwählen/);
  aendere(/Ausbildungsabschluss/, "201");
  expect(
    screen.queryByLabelText(/Zeitpunkt des Abschlusses/),
  ).not.toBeInTheDocument();
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: { vor_schliessung: null, zusatzzauber: [] },
  });
});

it("zeigt die ausgeschlossenen Tierarten und den Zeitraum für persönlichen Unterricht aus dem Paket", () => {
  const schule = pruefschule();
  schule.regel.wandelschule!.ordnung = {
    verpflichtungen: {
      status: "aufgeloest",
      katalogart: "merkmal",
      id: "pflicht",
    },
    gegenueber: "Schule",
    reisekleidung: {
      status: "aufgeloest",
      katalogart: "ausruestung",
      id: "kleidung",
    },
    kulturkleidung: {
      status: "aufgeloest",
      katalogart: "ausruestung",
      id: "umhang",
    },
    verbotene_tierarten: ["Prüftier", "Musterart"],
    unterricht_fruehestens_bf: 188,
    unterricht_hinweis: "Privatunterricht frühestens 188 BF.",
  };
  zeigeSchule(schule);
  expect(screen.getByText(/Prüftier, Musterart/)).toBeVisible();
  expect(screen.getByText(/Privatunterricht frühestens 188 BF/)).toBeVisible();
});

it("übermittelt die drei Tierarten, den Nachteil, die Haltung und die Glaubensangaben als eine Schulwahl", () => {
  const schule = pruefschule();
  const { onChange, aktualisieren, aendere, klicke } = zeigeSchule(schule);
  expect(screen.getByLabelText(/Haltung zur/)).toHaveValue("");
  expect(screen.getByLabelText(/Glaubt die Figur/)).toHaveValue("");
  expect(screen.getByLabelText(/Abneigung 8 · Zielgruppe/)).not.toBeChecked();
  expect(
    screen.getByLabelText(/Unkenntnis 5 · Lebensbereich/),
  ).not.toBeChecked();
  expect(screen.getByText(/Mutprobe.*MU 12.*IN 14/)).toBeVisible();
  expect(
    screen.queryByRole("button", { name: /Formel A auf/ }),
  ).not.toBeInTheDocument();
  aendere(/Tiergestalt 1/, "Eule");
  aendere(/Tiergestalt 2/, "Luchs");
  aendere(/Tiergestalt 3/, "Dachs");
  aendere(/Haltung zur/, "reichsfeindlich");
  aendere(/Glaubt die Figur/, "nein");
  aendere(/Rur-und-Gror/, "nein");
  klicke(/Abneigung 8/);
  klicke(/Unkenntnis 5/);
  aendere(/Ausbildungsabschluss/, "190");
  aendere(/Ausbildungsabschluss/, "");
  expect(screen.getByLabelText(/Tiergestalt 3/)).toHaveValue("Dachs");
  aendere(/Ausbildungsabschluss/, "190");
  aendere(/Abenteuerbeginn/, "201");
  klicke(/Unterricht beim früheren/);
  schule.lehrzauber = ["extra", "mehr"].map((id) => ({
    id,
    anzeig_name: schule.bezeichnungen![id],
    ap: 20,
    freigabe: false,
    spalte: "e",
    repraesentation: "Andere Schule",
  }));
  aktualisieren();
  expect(
    screen.getByText(/Formel A · 20 AP · Andere Schule · Spalte E/),
  ).toBeVisible();
  klicke(/Formel A auf ZfW 0/);
  klicke(/Formel B auf ZfW 0/);
  klicke(/Formel A als Zusatzzauber abwählen/);
  expect(onChange.mock.lastCall![0]).toMatchObject({
    schritt: "professionszeit",
    zeit: {
      profil: schule.profil,
      abschluss_bf: 190,
      spielbeginn_bf: 201,
      zusatzzauber: ["mehr"],
      wandelschule: {
        tierarten: ["Eule", "Luchs", "Dachs"],
        nachteil: "b",
        besatzung: "reichsfeindlich",
        rastullahglaeubig: false,
        rur_und_gror_feindlich: false,
        unterricht_beim_leiter: true,
      },
    },
  });
  schule.gebundene_tierformen = ["zweite"];
  aktualisieren();
  expect(screen.getByLabelText(/Tiergestalt 1/)).toBeEnabled();
  expect(screen.getByLabelText(/Tiergestalt 2/)).toBeDisabled();
  expect(screen.getByLabelText(/Tiergestalt 3/)).toBeEnabled();
});

it("behandelt Eröffnung und Schließung getrennt und entfernt Lehrmeister und Stichtage beim Wegwechsel", () => {
  const schule = pruefschule();
  delete schule.regel.wandelschule;
  schule.regel.ab_bf = 191;
  schule.regel.schmerzschule = {
    ordnung: {
      reisekleidung: {
        status: "aufgeloest",
        katalogart: "ausruestung",
        id: "reise",
      },
      kulturkleidung: {
        status: "aufgeloest",
        katalogart: "ausruestung",
        id: "kultur",
      },
      ausgeschlossene_lehrmeister: ["Musterperson"],
      fluchthinweis: "Nur eine bereits fast abgeschlossene Ausbildung.",
    },
    gesuchter_nachteil: {
      status: "aufgeloest",
      katalogart: "merkmal",
      id: "a",
    },
    gebiet: "Prüfgebiet",
    eroeffnung: "im Sommer 191 BF",
    kanon: {
      status: "aufgeloest",
      katalogart: "repraesentation",
      id: "andere",
    },
    gildenpflicht: [],
    weitere_zauber: [
      { status: "aufgeloest", katalogart: "zauber", id: "extra" },
    ],
  };
  const { onChange, aendere } = zeigeSchule(schule);
  const zeit = () => {
    const letzter = onChange.mock.lastCall![0];
    if (letzter.schritt !== "professionszeit") throw Error("Zeitangabe fehlt");
    return letzter.zeit;
  };
  const weg = /Wie hat die Figur/;
  const zeitpunkt = /Zeitpunkt des Abschlusses/;
  const lehrer = /Ausbildender Lehrmeister/;
  expect(screen.getByLabelText(weg)).toHaveValue("");
  expect(screen.getByText("Eröffnung im Sommer 191 BF")).toBeVisible();
  expect(screen.getByLabelText(/Belkelel-Kult/)).toHaveValue("");
  expect(screen.getByLabelText(/skrupellos/)).toHaveValue("");
  expect(screen.getByLabelText(/Gruppe geeignet/)).toHaveValue("");
  expect(screen.getByText(/Abneigung · Prüfgebiet/)).toBeVisible();
  expect(screen.queryByLabelText(/Tiergestalt/)).not.toBeInTheDocument();
  aendere(weg, "private-vorbildung");
  aendere(/Ausbildungsabschluss/, "191");
  expect(screen.getByLabelText(zeitpunkt)).toHaveValue("");
  aendere(zeitpunkt, "vor");
  expect(zeit()?.schmerzschule?.nach_eroeffnung).toBe(false);
  aendere(zeitpunkt, "nach");
  aendere(/Belkelel-Kult/, "ja");
  aendere(/skrupellos/, "ja");
  aendere(/Gruppe geeignet/, "nein");
  expect(zeit()).toMatchObject({
    vor_schliessung: null,
    schmerzschule: {
      nach_eroeffnung: true,
      weg: "private-vorbildung",
      lehrmeister: null,
      kult_aufgeschlossen: true,
      skrupellos: true,
      gruppe_geeignet: false,
    },
  });
  aendere(/Ausbildungsabschluss/, "200");
  expect(screen.getByLabelText(zeitpunkt)).toHaveValue("");
  aendere(zeitpunkt, "vor");
  expect(zeit()?.vor_schliessung).toBe(true);
  expect(zeit()?.schmerzschule?.nach_eroeffnung).toBeNull();
  const hinweis = "Nur eine bereits fast abgeschlossene Ausbildung.";
  expect(screen.queryByText(hinweis)).not.toBeInTheDocument();
  aendere(weg, "nach-flucht");
  expect(screen.getByText(hinweis)).toBeVisible();
  aendere(zeitpunkt, "nach");
  aendere(lehrer, "Prüfmeister");
  aendere(/Gruppe geeignet/, "ja");
  aendere(/Abenteuerbeginn/, "207");
  expect(zeit()).toMatchObject({
    abschluss_bf: 200,
    spielbeginn_bf: 207,
    vor_schliessung: false,
    schmerzschule: {
      weg: "nach-flucht",
      gruppe_geeignet: true,
      lehrmeister: "Prüfmeister",
    },
  });
  aendere(/Ausbildungsabschluss/, "201");
  expect(screen.queryByLabelText(zeitpunkt)).not.toBeInTheDocument();
  expect(zeit()?.vor_schliessung).toBeNull();
  expect(zeit()?.schmerzschule?.lehrmeister).toBe("Prüfmeister");
  aendere(weg, "private-vorbildung");
  expect(zeit()?.schmerzschule?.lehrmeister).toBeNull();
  expect(screen.queryByText(hinweis)).not.toBeInTheDocument();
  expect(screen.queryByLabelText(lehrer)).not.toBeInTheDocument();
  aendere(/Abenteuerbeginn/, "");
  aendere(/Ausbildungsabschluss/, "");
  expect(zeit()?.schmerzschule?.gruppe_geeignet).toBe(true);
  fireEvent.click(screen.getByRole("radio", { name: /^freigabe/i }));
  expect(onChange.mock.lastCall![0].schritt).toBe("paketauswahl");
  expect(onChange.mock.lastCall![0]).not.toHaveProperty("zeit");
});

describe("freie Paketauswahl", () => {
  function punktewahl(maximum: number, budget: number, grenze: number) {
    const f = formular();
    const ursprung = f.optionen[0].schluessel;
    f.aktuelle_auswahl.eintrag = ursprung;
    f.wahlgruppen = [
      {
        ursprung,
        id: "fernkampfwahl",
        titel: "Fernkampfwahl",
        minimum: 1,
        maximum,
        verschieden: true,
        punktebudget: budget,
        maximum_pro_option: grenze,
        optionen: ["Armbrust", "Bogen"].map((name) => ({
          ...option(name),
          schluessel: { katalogart: "fertigkeit", id: name.toLowerCase() },
        })),
        aktuelle_wahl: {
          ursprung,
          wahlgruppen_id: "fernkampfwahl",
          gewaehlt: [],
          punkteverteilung: {},
        },
      },
    ];
    return f;
  }

  function zeigePunktewahl(f: WizardPaketformularDto) {
    let neu = f.aktuelle_auswahl;
    function onChange(auswahl: WizardPaketaenderungDto) {
      neu = auswahl;
      rerender(feld(auswahl));
    }
    const feld = (auswahl: WizardPaketaenderungDto) => (
      <PaketwahlForm
        formular={f}
        auswahl={auswahl}
        onChange={onChange}
        renderSource={() => null}
      />
    );
    const { rerender } = render(feld(f.aktuelle_auswahl));
    return (name: string) => {
      fireEvent.click(screen.getByRole("checkbox", { name }));
      return neu.paketwahlen[0].punkteverteilung;
    };
  }

  it("überträgt das feste Budget beim Wechsel und entfernt es bei Abwahl", () => {
    const waehle = zeigePunktewahl(punktewahl(1, 1, 1));
    expect(
      screen.getByText("Eine Option wählen · 1 Punkt automatisch"),
    ).toBeVisible();
    expect(waehle("Armbrust")).toEqual({ armbrust: 1 });
    expect(screen.queryByRole("spinbutton")).not.toBeInTheDocument();
    expect(waehle("Bogen")).toEqual({ bogen: 1 });
    expect(waehle("Bogen")).toEqual({});
  });

  it("ergänzt feste Punkte in einem geöffneten Entwurf ohne die Vorlage zu ändern", () => {
    const f = punktewahl(1, 5, 5);
    const g = f.wahlgruppen[0];
    f.aktuelle_auswahl.paketwahlen = [
      {
        ...g.aktuelle_wahl,
        gewaehlt: [g.optionen[0].schluessel],
        punkteverteilung: { armbrust: 0 },
      },
    ];
    const entwurf = erstelleFormularentwurf({
      typ: "paketauswahl",
      formular: f,
    });
    expect(entwurf).toMatchObject({
      auswahl: { paketwahlen: [{ punkteverteilung: { armbrust: 5 } }] },
    });
    expect(f.aktuelle_auswahl.paketwahlen[0].punkteverteilung).toEqual({
      armbrust: 0,
    });
  });

  it("setzt bei eindeutig vorgegebenen Höchstwerten beide Beträge", () => {
    const waehle = zeigePunktewahl(punktewahl(2, 6, 3));
    waehle("Bogen");
    expect(waehle("Armbrust")).toEqual({ bogen: 3, armbrust: 3 });
    expect(screen.queryByRole("spinbutton")).not.toBeInTheDocument();
  });

  it("behält die freie Verteilung und die bereits eingegebenen Punkte bei", () => {
    const waehle = zeigePunktewahl(punktewahl(2, 6, 5));
    waehle("Armbrust");
    waehle("Bogen");
    fireEvent.change(screen.getByLabelText("Punkte für Armbrust"), {
      target: { value: "4" },
    });
    expect(waehle("Bogen")).toEqual({ armbrust: 4 });
    expect(screen.getByLabelText("Punkte für Armbrust")).toHaveValue(4);
  });

  it("zeigt den Profilpreis vor der GP-Buchung und unterscheidet den noch offenen Preis der Schule", () => {
    const f = formular();
    const basis = f.optionen[0];
    basis.kosten_gp = null;
    const schule = {
      ...option("Prüfschule"),
      schluessel: { katalogart: "professionsvariante", id: "schule" } as const,
      kosten_gp: null,
    };
    const zweig = {
      ...option("Prüfschule → Zweig", "offen"),
      schluessel: { katalogart: "professionsvariante", id: "zweig" } as const,
      kosten_gp: 29,
    };
    const pfad = [basis.schluessel, schule.schluessel, zweig.schluessel];
    f.profilsuche = [
      { ...schule, profilpfad: pfad.slice(0, 2) },
      { ...zweig, profilpfad: pfad },
    ];
    f.aktuelle_auswahl.eintrag = basis.schluessel;
    f.aktuelle_auswahl.varianten = pfad.slice(1);
    const anzeigen = (gebucht: number) => (
      <PaketwahlForm
        formular={{ ...f, gp_kosten: gebucht }}
        auswahl={f.aktuelle_auswahl}
        onChange={vi.fn()}
        renderSource={() => null}
      />
    );
    const { rerender } = render(anzeigen(0));
    const details = screen.getByRole("region", { name: "Auswahldetails" });
    expect(details).toHaveTextContent(
      "Profilpreis 29 GP · bisher gebucht 0 GP",
    );
    fireEvent.change(screen.getByRole("searchbox"), {
      target: { value: "Prüfschule" },
    });
    expect(
      screen.getByRole("button", { name: /Prüfschule\s*Kosten nach Profil/ }),
    ).toBeVisible();
    expect(screen.getByRole("button", { name: /Zweig\s*29 GP/ })).toBeVisible();
    rerender(anzeigen(29));
    expect(details).toHaveTextContent("Profilpreis 29 GP");
    expect(details).not.toHaveTextContent("bisher gebucht");
  });

  it("zeigt die berechneten Lernspalten und übermittelt nur die gewählte Referenz", () => {
    const f = formular();
    const ursprung = f.optionen[0].schluessel;
    f.aktuelle_auswahl.eintrag = ursprung;
    f.varianten = [
      {
        ...option("Historische Schule", "offen"),
        schluessel: { katalogart: "professionsvariante", id: "historisch" },
        gruende: ["Ungeprüfte Voraussetzung: begrenzter Zeitraum"],
      },
    ];
    const fremd = pruefzauber();
    const eigen: Zauberzustand = {
      ...fremd,
      katalog: { ...fremd.katalog, id: "haus", anzeig_name: "Anfangsformel" },
      repraesentation: {
        ...fremd.repraesentation,
        id: "eigen",
        anzeig_name: "Eigene Schule",
      },
      eigene_repraesentation: true,
      hauszauber: true,
      effektive_steigerungsspalte: "a-plus",
    };
    const schluessel = { katalogart: "zauber" as const, id: "spruch" };
    const aktuelle_wahl = {
      ursprung,
      wahlgruppen_id: "wahl",
      gewaehlt: [],
      punkteverteilung: null,
    };
    f.wahlgruppen = [
      {
        ursprung,
        id: aktuelle_wahl.wahlgruppen_id,
        titel: "Zauberwahl",
        minimum: 1,
        maximum: 1,
        verschieden: true,
        punktebudget: null,
        maximum_pro_option: null,
        optionen: [
          { ...option("Testzauber"), schluessel, startzauber_vorschau: fremd },
        ],
        aktuelle_wahl,
      },
    ];
    const onChange = vi.fn();
    render(
      <PaketwahlForm
        formular={f}
        auswahl={f.aktuelle_auswahl}
        zauber={{
          haus: eigen,
          zusatz: { ...fremd, startwert_aus_paketen: null },
        }}
        onChange={onChange}
        renderSource={() => null}
      />,
    );
    expect(
      screen.getByRole("checkbox", {
        name: /Historische Schule.*Ungeprüfte Voraussetzung: begrenzter Zeitraum/,
      }),
    ).toBeEnabled();
    const auswahl = screen.getByRole("checkbox", { name: "Testzauber" });
    expect(auswahl).toHaveAccessibleDescription(
      "Start-ZfW 3 · Fremdrepräsentation (Andere Schule) · Komplexität C · Lernspalte E",
    );
    const liste = screen.getByRole("region", {
      name: "Übernommene Startzauber",
    });
    expect(within(liste).getAllByRole("listitem")).toHaveLength(1);
    expect(liste).toHaveTextContent(
      /Anfangsformel.*Hauszauber.*Eigene Repräsentation.*Lernspalte A\+/,
    );
    fireEvent.click(auswahl);
    expect(onChange).toHaveBeenCalledWith({
      ...f.aktuelle_auswahl,
      paketwahlen: [{ ...aktuelle_wahl, gewaehlt: [schluessel] }],
    });
  });

  it("erhält beim Gruppieren die Reihenfolge aus Rust und zeigt beide Kostenarten", () => {
    const f = formular();
    const basis = {
      ...option("Basis"),
      kategorie: "A",
      schluessel: { katalogart: "rasse" as const, id: "basis" },
      kosten_gp: 3,
    };
    const variante = {
      ...option("Profil", "freigabe-erforderlich"),
      schluessel: { katalogart: "rassenvariante" as const, id: "profil" },
      kategorie: "B",
      kosten_gp: 7,
    };
    f.bereich = "rasse";
    f.optionen = [
      basis,
      variante,
      { ...option("Ungeklärt", "offen"), kategorie: "A" },
      { ...option("Unpassend", "gesperrt"), kategorie: "B" },
    ];
    f.varianten = [{ ...variante, kosten_gp: 4, gruende: ["Aufschlag"] }];
    f.aktuelle_auswahl.bereich = "rasse";
    f.aktuelle_auswahl.eintrag = basis.schluessel;
    render(
      <PaketwahlForm
        formular={f}
        auswahl={f.aktuelle_auswahl}
        onChange={vi.fn()}
        renderSource={() => null}
      />,
    );
    fireEvent.click(screen.getByRole("checkbox", { name: "Alle anzeigen" }));
    const eintraege = screen.getAllByRole("radio");
    expect(eintraege[0]).toHaveAccessibleName(/Basis.*3 GP/);
    expect(eintraege[1]).toHaveAccessibleName(
      /Profil.*7 GP.*Freigabe erforderlich/,
    );
    expect(eintraege[2]).toHaveAccessibleName(/Ungeklärt/);
    expect(eintraege[3]).toHaveAccessibleName(
      /Unpassend.*Expliziter Ausschluss/,
    );
    expect(
      screen.getByRole("checkbox", { name: /Profil.*4 GP.*Aufschlag/ }),
    ).toBeVisible();
    fireEvent.change(screen.getByRole("searchbox"), {
      target: { value: "Profil" },
    });
    expect(screen.getByRole("radio", { name: /Basis/ })).toBeChecked();
  });

  it("sperrt ausgeschlossene Ziele und lässt vorhandene Konflikte abwählen", () => {
    const f = formular();
    const kultur: WizardPaketoptionDto = {
      ...option("landkultur"),
      schluessel: { katalogart: "kultur", id: "landkultur" },
    };
    const talent: WizardPaketoptionDto = {
      ...option("Handwerk A", "gesperrt"),
      schluessel: { katalogart: "fertigkeit", id: "handwerk-a" },
      gruende: ["Bereits in einer anderen Wahlgruppe gewählt."],
    };
    const wahl = {
      ursprung: kultur.schluessel,
      wahlgruppen_id: "handwerk",
      gewaehlt: [],
      punkteverteilung: null,
    };
    f.bereich = "kultur";
    f.optionen = [kultur];
    f.aktuelle_auswahl = {
      ...f.aktuelle_auswahl,
      bereich: "kultur",
      eintrag: kultur.schluessel,
    };
    f.wahlgruppen = [
      {
        ursprung: kultur.schluessel,
        id: wahl.wahlgruppen_id,
        titel: "Handwerk",
        minimum: 1,
        maximum: 1,
        verschieden: true,
        punktebudget: null,
        maximum_pro_option: null,
        optionen: [talent],
        aktuelle_wahl: wahl,
      },
    ];
    const onChange = vi.fn();
    const feld = (auswahl: WizardPaketaenderungDto) => (
      <PaketwahlForm
        formular={f}
        auswahl={auswahl}
        onChange={onChange}
        renderSource={() => null}
      />
    );
    const { rerender } = render(feld(f.aktuelle_auswahl));
    const checkbox = screen.getByRole("checkbox", { name: "Handwerk A" });
    expect(checkbox).toBeDisabled();
    expect(checkbox).toHaveAccessibleDescription(talent.gruende[0]);

    rerender(
      feld({
        ...f.aktuelle_auswahl,
        paketwahlen: [{ ...wahl, gewaehlt: [talent.schluessel] }],
      }),
    );
    expect(checkbox).toBeEnabled();
    expect(checkbox).toBeChecked();
    fireEvent.click(checkbox);
    expect(onChange).toHaveBeenCalledWith({
      ...f.aktuelle_auswahl,
      paketwahlen: [wahl],
    });
  });

  it("wählt auch eine eindeutige Schrift ausdrücklich und bewahrt entfallene Ziele bis zum Abgleich", () => {
    const f = formular();
    const ursprung = f.optionen[0].schluessel;
    f.aktuelle_auswahl.eintrag = ursprung;
    const schrift: WizardPaketoptionDto = {
      ...option("schrift-a"),
      schluessel: { katalogart: "fertigkeit", id: "schrift-a" },
    };
    const wahl = {
      ursprung,
      wahlgruppen_id: "neutrale-mutterschrift",
      gewaehlt: [],
      punkteverteilung: null,
    };
    f.wahlgruppen = [
      {
        ursprung,
        id: wahl.wahlgruppen_id,
        titel: "Schrift der Muttersprache – ausdrücklich wählen",
        minimum: 1,
        maximum: 1,
        verschieden: true,
        punktebudget: null,
        maximum_pro_option: null,
        optionen: [schrift],
        aktuelle_wahl: wahl,
      },
    ];
    const onChange = vi.fn();
    const { rerender } = render(
      <PaketwahlForm
        formular={f}
        auswahl={f.aktuelle_auswahl}
        onChange={onChange}
        renderSource={() => null}
      />,
    );
    const field = screen.getByRole("group", {
      name: /Schrift der Muttersprache/,
    });
    expect(within(field).getByRole("checkbox")).not.toBeChecked();
    fireEvent.click(within(field).getByRole("checkbox"));
    const auswahl = onChange.mock.lastCall![0] as WizardPaketaenderungDto;
    expect(auswahl.paketwahlen[0].gewaehlt).toEqual([schrift.schluessel]);
    f.wahlgruppen[0].optionen = [];
    f.wahlgruppen[0].titel =
      "Schrift der Muttersprache – keine belegte Zuordnung verfügbar";
    onChange.mockClear();
    rerender(
      <PaketwahlForm
        formular={f}
        auswahl={auswahl}
        onChange={onChange}
        renderSource={() => null}
      />,
    );
    expect(screen.getByText(/keine belegte Zuordnung/)).toBeInTheDocument();
    expect(
      within(
        screen.getByRole("group", { name: /Schrift der Muttersprache/ }),
      ).queryByRole("checkbox"),
    ).toBeNull();
    expect(auswahl.paketwahlen[0].gewaehlt).toEqual([schrift.schluessel]);
    expect(onChange).not.toHaveBeenCalled();
  });
  it("zeigt gekoppelte Talentfelder und sendet die Zielwahl ohne eigene Punkteberechnung", () => {
    const f = formular();
    const ursprung = f.optionen[0].schluessel;
    f.aktuelle_auswahl.eintrag = ursprung;
    const talent: WizardPaketoptionDto = {
      ...option("talent-b"),
      schluessel: { katalogart: "fertigkeit", id: "talent-b" },
    };
    const wahl = {
      ursprung,
      wahlgruppen_id: "neutrale-wahl-umverteilung-talent-a",
      gewaehlt: [],
      punkteverteilung: null,
    };
    f.wahlgruppen = [
      {
        ursprung,
        id: wahl.wahlgruppen_id,
        titel:
          "Neutrale Talentwahl: vorhandene +2 aus Talent A auf ein anderes Talent verschieben",
        minimum: 1,
        maximum: 1,
        verschieden: true,
        punktebudget: null,
        maximum_pro_option: null,
        optionen: [talent],
        aktuelle_wahl: wahl,
      },
    ];
    const onChange = vi.fn();
    render(
      <PaketwahlForm
        formular={f}
        auswahl={f.aktuelle_auswahl}
        onChange={onChange}
        renderSource={() => null}
      />,
    );
    const field = screen.getByRole("group", {
      name: /vorhandene \+2 aus Talent A/,
    });
    expect(within(field).getByRole("checkbox")).not.toBeChecked();
    expect(within(field).queryByRole("spinbutton")).toBeNull();
    fireEvent.click(within(field).getByRole("checkbox"));
    expect(onChange.mock.lastCall![0].paketwahlen).toEqual([
      { ...wahl, gewaehlt: [talent.schluessel] },
    ]);
  });
  it("bewahrt geänderte Eingaben bisher aktiver Vergaben bis zum bestätigten Profilabgleich", () => {
    const f = formular();
    f.aktuelle_auswahl.eintrag = f.optionen[0].schluessel;
    const profil: WizardPaketoptionDto = {
      ...option("profil-a"),
      schluessel: { katalogart: "professionsvariante", id: "profil-a" },
    };
    f.varianten = [profil];
    f.aktuelle_auswahl.varianten = [profil.schluessel];
    const alt = "paket-sf:professionsvariante:profil-a:alter-slot";
    const neu = "paket-sf:professionsvariante:profil-a:neuer-slot";
    const gespeichert = {
      ursprung: profil.schluessel,
      wahlgruppen_id: "gruppe",
      gewaehlt: [option("vorher").schluessel],
      punkteverteilung: null,
    };
    const beleg = {
      monate: 18,
      laengere_unterbrechungen: false,
      anerkannt: false,
      begruendung: "Noch nicht übernommene Änderung.",
    };
    const auswahl = {
      ...f.aktuelle_auswahl,
      paketwahlen: [
        { ...gespeichert, gewaehlt: [option("nachher").schluessel] },
      ],
      sonderfertigkeitswahlen: { [alt]: "eis", [neu]: "meer" },
      sonderfertigkeitsbelege: { [alt]: beleg, [neu]: { ...beleg, monate: 1 } },
    };
    const onChange = vi.fn();
    render(
      <PaketwahlForm
        formular={f}
        auswahl={auswahl}
        vorherigeSfInstanzen={[alt]}
        vorherigePaketwahlen={[gespeichert]}
        onChange={onChange}
        renderSource={() => null}
      />,
    );
    fireEvent.click(screen.getByRole("checkbox", { name: /^profil-a ·/ }));
    const a = onChange.mock.lastCall![0] as WizardPaketaenderungDto;
    expect(a.varianten).toEqual([]);
    expect(a.paketwahlen).toEqual([gespeichert]);
    expect(a.sonderfertigkeitswahlen).toEqual({ [alt]: "eis" });
    expect(a.sonderfertigkeitsbelege).toEqual({ [alt]: beleg });
    expect(auswahl.sonderfertigkeitsbelege[neu].monate).toBe(1);
  });

  it.each(["Basis", "Variante"])(
    "verwirft beim Kulturwechsel lokale Wahlen der bisherigen %s und meldet gespeicherte unverändert zurück",
    (wechsel) => {
      const f = formular();
      f.bereich = "kultur";
      f.aktuelle_auswahl.bereich = "kultur";
      const land = { katalogart: "kultur", id: "land" } as const;
      const stadt = { katalogart: "kultur", id: "stadt" } as const;
      const variante = { katalogart: "kulturvariante", id: "dorf" } as const;
      f.optionen = [
        { ...option("Land"), schluessel: land },
        { ...option("Stadt"), schluessel: stadt },
      ];
      f.varianten = [{ ...option("Dorf"), schluessel: variante }];
      const gespeichert = {
        ursprung: wechsel === "Basis" ? land : variante,
        wahlgruppen_id: "talentwahl-4",
        gewaehlt: [{ katalogart: "fertigkeit" as const, id: "ackerbau" }],
        punkteverteilung: null,
      };
      const lokal = {
        ...gespeichert,
        gewaehlt: [{ katalogart: "fertigkeit" as const, id: "viehzucht" }],
      };
      const basiswahl = {
        ...lokal,
        ursprung: land,
        wahlgruppen_id: "talentwahl-1",
      };
      const auswahl = {
        ...f.aktuelle_auswahl,
        eintrag: land,
        varianten: [variante],
        paketwahlen: [basiswahl, lokal],
      };
      const onChange = vi.fn();
      render(
        <PaketwahlForm
          formular={f}
          auswahl={auswahl}
          vorherigePaketwahlen={[gespeichert]}
          onChange={onChange}
          renderSource={() => null}
        />,
      );
      const basiswechsel = wechsel === "Basis";
      fireEvent.click(
        basiswechsel
          ? screen.getByRole("radio", { name: /Stadt/ })
          : screen.getByRole("checkbox", { name: /^Dorf ·/ }),
      );
      const a = onChange.mock.lastCall![0] as WizardPaketaenderungDto;
      expect(a.eintrag).toEqual(basiswechsel ? stadt : land);
      expect(a.varianten).toEqual([]);
      expect(a.paketwahlen).toEqual(
        basiswechsel ? [gespeichert] : [basiswahl, gespeichert],
      );
    },
  );

  it("bewahrt bei einem Basiseintragswechsel nur Eingaben tatsächlich vorher aktiver Vergaben", () => {
    const f = formular();
    f.aktuelle_auswahl.eintrag = f.optionen[0].schluessel;
    const alt = "paket-sf:profession:zulaessig:alter-slot";
    const nurLokal = "paket-sf:profession:freigabe:neuer-slot";
    const beleg = {
      monate: 18,
      laengere_unterbrechungen: false,
      anerkannt: false,
      begruendung: "",
    };
    const auswahl = {
      ...f.aktuelle_auswahl,
      sonderfertigkeitswahlen: { [alt]: "eis", [nurLokal]: "meer" },
      sonderfertigkeitsbelege: { [alt]: beleg, [nurLokal]: beleg },
    };
    const onChange = vi.fn();
    render(
      <PaketwahlForm
        formular={f}
        auswahl={auswahl}
        vorherigeSfInstanzen={[alt]}
        onChange={onChange}
        renderSource={() => null}
      />,
    );
    fireEvent.click(screen.getByRole("radio", { name: /freigabe/ }));
    const a = onChange.mock.lastCall![0] as WizardPaketaenderungDto;
    expect(a.sonderfertigkeitswahlen).toEqual({ [alt]: "eis" });
    expect(a.sonderfertigkeitsbelege).toEqual({ [alt]: beleg });
  });

  it("kennzeichnet ein verbilligtes Festangebot ohne behaupteten Erwerb", () => {
    const f = formular();
    f.aktuelle_auswahl.eintrag = f.optionen[0].schluessel;
    f.sonderfertigkeitswahlen = [
      {
        instanz_id: "paket-sf:profession:neutral:meer",
        titel: "Geländekunde",
        bindung_fest: true,
        vergabe: "verbilligt",
        erworben: false,
        optionen: [{ id: "meer", anzeig_name: "Meereskundig", quelle }],
        aktuelle_variante: "meer",
        aufenthalt_minimum_monate: 12,
        aktueller_lernbeleg: null,
      },
    ];
    const onChange = vi.fn();
    render(
      <PaketwahlForm
        formular={f}
        auswahl={f.aktuelle_auswahl}
        onChange={onChange}
        renderSource={() => null}
      />,
    );
    expect(
      screen.getByText("Verbilligtes Paketangebot; noch nicht erworben."),
    ).toBeInTheDocument();
    expect(
      screen.queryByText("Automatische Paketvergabe."),
    ).not.toBeInTheDocument();
    expect(screen.getByRole("spinbutton")).toHaveValue(null);
    expect(onChange).not.toHaveBeenCalled();
  });

  it("zeigt feste Geländetypen ohne Auswahl und erfasst Aufenthalte je Vergabe ohne Vorbelegung", () => {
    const f = formular();
    f.aktuelle_auswahl.eintrag = f.optionen[0].schluessel;
    f.sonderfertigkeitswahlen = ["eis", "gebirge"].map((id) => ({
      instanz_id: `paket-sf:profession:neutral:${id}`,
      titel: "Geländekunde",
      bindung_fest: true,
      vergabe: "automatisch" as const,
      erworben: true,
      optionen: [
        {
          id,
          anzeig_name: id === "eis" ? "Eiskundig" : "Gebirgskundig",
          quelle,
        },
      ],
      aktuelle_variante: id,
      aufenthalt_minimum_monate: 12,
      aktueller_lernbeleg: null,
    }));
    const onChange = vi.fn();
    const { container } = render(
      <PaketwahlForm
        formular={f}
        auswahl={f.aktuelle_auswahl}
        onChange={onChange}
        renderSource={() => null}
      />,
    );
    const slots = container.querySelectorAll(".paket-sf-vergabe");
    expect(slots).toHaveLength(2);
    expect(
      within(slots[0] as HTMLElement).getByText("Eiskundig"),
    ).toBeInTheDocument();
    expect(
      within(slots[1] as HTMLElement).getByText("Gebirgskundig"),
    ).toBeInTheDocument();
    for (const slot of slots) {
      expect(
        within(slot as HTMLElement).queryByRole("combobox"),
      ).not.toBeInTheDocument();
      expect(within(slot as HTMLElement).getByRole("spinbutton")).toHaveValue(
        null,
      );
    }
    expect(onChange).not.toHaveBeenCalled();
    fireEvent.change(within(slots[0] as HTMLElement).getByRole("spinbutton"), {
      target: { value: "12" },
    });
    const auswahl = onChange.mock.lastCall![0] as WizardPaketaenderungDto;
    expect(auswahl.sonderfertigkeitswahlen).toBeUndefined();
    expect(auswahl.sonderfertigkeitsbelege).toEqual({
      "paket-sf:profession:neutral:eis": {
        monate: 12,
        laengere_unterbrechungen: false,
        anerkannt: false,
        begruendung: "",
      },
    });
    expect(within(slots[1] as HTMLElement).getByRole("spinbutton")).toHaveValue(
      null,
    );
  });

  it("erhält eine abweichende alte Festbindung bis zur ausdrücklichen Wiederherstellung", () => {
    const f = formular();
    f.aktuelle_auswahl.eintrag = f.optionen[0].schluessel;
    const instanz = "paket-sf:profession:neutral:meer";
    const beleg = {
      monate: 12,
      laengere_unterbrechungen: false,
      anerkannt: false,
      begruendung: "Alter Beleg",
    };
    f.sonderfertigkeitswahlen = [
      {
        instanz_id: instanz,
        titel: "Geländekunde",
        bindung_fest: true,
        vergabe: "automatisch",
        erworben: true,
        optionen: [{ id: "meer", anzeig_name: "Meereskundig", quelle }],
        aktuelle_variante: "wald",
        aufenthalt_minimum_monate: 12,
        aktueller_lernbeleg: beleg,
      },
    ];
    const onChange = vi.fn();
    render(
      <PaketwahlForm
        formular={f}
        auswahl={f.aktuelle_auswahl}
        onChange={onChange}
        renderSource={() => null}
      />,
    );
    expect(onChange).not.toHaveBeenCalled();
    expect(screen.getByRole("alert")).toHaveTextContent(
      "weicht von der Paketvorgabe ab",
    );
    expect(screen.getByRole("spinbutton")).toHaveValue(12);
    expect(screen.getByRole("spinbutton")).toBeDisabled();
    fireEvent.click(
      screen.getByRole("button", { name: "Paketvorgabe übernehmen" }),
    );
    const auswahl = onChange.mock.lastCall![0] as WizardPaketaenderungDto;
    expect(auswahl.sonderfertigkeitswahlen).toEqual({ [instanz]: "meer" });
    expect(auswahl.sonderfertigkeitsbelege).toEqual({ [instanz]: null });
    expect(f.sonderfertigkeitswahlen[0].aktueller_lernbeleg).toEqual(beleg);
  });

  it("entfernt bei einem Eintragswechsel lokale SF-Wahlen und bewahrt andere Eingaben", () => {
    const f = formular();
    f.aktuelle_auswahl.eintrag = f.optionen[0].schluessel;
    const instanz = "paket-sf:profession:zulaessig:ort";
    const beleg = {
      monate: 6,
      laengere_unterbrechungen: false,
      anerkannt: false,
      begruendung: "",
    };
    f.aktuelle_auswahl.sonderfertigkeitswahlen = { [instanz]: "ort-a" };
    f.aktuelle_auswahl.sonderfertigkeitsbelege = { [instanz]: beleg };
    f.aktuelle_auswahl.wuerfe = { groesse: [4] };
    const onChange = vi.fn();
    render(
      <PaketwahlForm
        formular={f}
        auswahl={f.aktuelle_auswahl}
        onChange={onChange}
        renderSource={() => null}
      />,
    );
    fireEvent.click(screen.getByRole("radio", { name: /freigabe/ }));
    const neu = onChange.mock.lastCall![0] as WizardPaketaenderungDto;
    expect(neu.eintrag).toEqual(f.optionen[1].schluessel);
    expect(neu.sonderfertigkeitswahlen).toEqual({});
    expect(neu.sonderfertigkeitsbelege).toEqual({});
    expect(neu.wuerfe).toEqual({ groesse: [4] });
    expect(f.aktuelle_auswahl.sonderfertigkeitswahlen).toEqual({
      [instanz]: "ort-a",
    });
    expect(f.aktuelle_auswahl.sonderfertigkeitsbelege).toEqual({
      [instanz]: beleg,
    });
  });

  it("entfernt beim Abwählen eines Profils ausschließlich dessen lokale SF-Eingaben", () => {
    const f = formular();
    f.aktuelle_auswahl.eintrag = f.optionen[0].schluessel;
    const profil = (id: string): WizardPaketoptionDto => ({
      ...option(id),
      schluessel: { katalogart: "professionsvariante", id },
    });
    f.varianten = [profil("profil-a"), profil("profil-ab")];
    f.aktuelle_auswahl.varianten = f.varianten.map((p) => p.schluessel);
    const slotA = "paket-sf:professionsvariante:profil-a:ort";
    const slotB = "paket-sf:professionsvariante:profil-ab:ort";
    const basis = "paket-sf:profession:zulaessig:ort";
    const beleg = {
      monate: 12,
      laengere_unterbrechungen: true,
      anerkannt: true,
      begruendung: "Anerkannter Aufenthalt.",
    };
    f.aktuelle_auswahl.sonderfertigkeitswahlen = {
      [slotA]: "ort-a",
      [slotB]: "ort-b",
      [basis]: "basisort",
    };
    f.aktuelle_auswahl.sonderfertigkeitsbelege = {
      [slotA]: beleg,
      [slotB]: beleg,
      [basis]: beleg,
    };
    f.aktuelle_auswahl.wuerfe = { groesse: [4] };
    const onChange = vi.fn();
    render(
      <PaketwahlForm
        formular={f}
        auswahl={f.aktuelle_auswahl}
        onChange={onChange}
        renderSource={() => null}
      />,
    );
    fireEvent.click(screen.getByRole("checkbox", { name: /^profil-a ·/ }));
    const neu = onChange.mock.lastCall![0] as WizardPaketaenderungDto;
    expect(neu.varianten).toEqual([f.varianten[1].schluessel]);
    expect(neu.sonderfertigkeitswahlen).toEqual({
      [slotB]: "ort-b",
      [basis]: "basisort",
    });
    expect(neu.sonderfertigkeitsbelege).toEqual({
      [slotB]: beleg,
      [basis]: beleg,
    });
    expect(neu.wuerfe).toEqual({ groesse: [4] });
    expect(f.aktuelle_auswahl.sonderfertigkeitswahlen?.[slotA]).toBe("ort-a");
    expect(f.aktuelle_auswahl.sonderfertigkeitsbelege?.[slotA]).toEqual(beleg);
  });

  it("verlangt für einen anderen Ort einen neuen Aufenthaltsbeleg und erhält andere Herkunftsbelege", () => {
    const f = formular();
    f.aktuelle_auswahl.eintrag = f.optionen[0].schluessel;
    const instanz = "paket-sf:profession:zulaessig:ort";
    const andere = "paket-sf:professionsvariante:anderes-profil:ort";
    const beleg = {
      monate: 12,
      laengere_unterbrechungen: true,
      anerkannt: true,
      begruendung: "Nur für Ort A anerkannter Aufenthalt.",
    };
    f.aktuelle_auswahl.sonderfertigkeitswahlen = {
      [instanz]: "ort-a",
      [andere]: "anderer-ort",
    };
    f.aktuelle_auswahl.sonderfertigkeitsbelege = {
      [instanz]: beleg,
      [andere]: beleg,
    };
    f.sonderfertigkeitswahlen = [
      {
        instanz_id: instanz,
        titel: "Ortskenntnis",
        bindung_fest: false,
        vergabe: "automatisch",
        erworben: true,
        optionen: [
          { id: "ort-a", anzeig_name: "Ort A", quelle },
          { id: "ort-b", anzeig_name: "Ort B", quelle },
        ],
        aktuelle_variante: "ort-a",
        aufenthalt_minimum_monate: 6,
        aktueller_lernbeleg: beleg,
      },
    ];
    const onChange = vi.fn();
    const anzeigen = (auswahl: WizardPaketaenderungDto) => (
      <PaketwahlForm
        formular={f}
        auswahl={auswahl}
        onChange={onChange}
        renderSource={() => null}
      />
    );
    const { rerender } = render(anzeigen(f.aktuelle_auswahl));
    const auspraegung = screen.getByRole("combobox", { name: "Ausprägung" });
    fireEvent.change(auspraegung, { target: { value: "ort-a" } });
    const gleich = (onChange.mock.lastCall?.[0] ??
      f.aktuelle_auswahl) as WizardPaketaenderungDto;
    expect(gleich.sonderfertigkeitsbelege?.[instanz]).toEqual(beleg);
    rerender(anzeigen(gleich));
    fireEvent.change(auspraegung, { target: { value: "ort-b" } });
    const neu = onChange.mock.lastCall![0] as WizardPaketaenderungDto;
    expect(neu.sonderfertigkeitswahlen).toEqual({
      [instanz]: "ort-b",
      [andere]: "anderer-ort",
    });
    expect(neu.sonderfertigkeitsbelege).toEqual({
      [instanz]: null,
      [andere]: beleg,
    });
    rerender(anzeigen(neu));
    expect(
      screen.getByRole("spinbutton", {
        name: "Aufenthaltsmonate (mindestens 6)",
      }),
    ).toHaveValue(null);
    expect(
      screen.queryByRole("checkbox", {
        name: "Aufenthalt trotz Unterbrechungen anerkannt",
      }),
    ).not.toBeInTheDocument();
  });

  it("wählt SF-Ausprägungen bewusst und erhält ein ausdrückliches Leeren gegenüber der Vorschau", () => {
    const f = formular();
    f.aktuelle_auswahl.eintrag = f.optionen[0].schluessel;
    const instanz = "paket-sf:profession:neutral:ort";
    f.sonderfertigkeitswahlen = [
      {
        instanz_id: instanz,
        titel: "Ortskenntnis",
        bindung_fest: false,
        vergabe: "automatisch",
        erworben: true,
        optionen: [
          { id: "ort-a", anzeig_name: "Ort A", quelle },
          { id: "ort-b", anzeig_name: "Ort B", quelle },
        ],
        aktuelle_variante: null,
        aufenthalt_minimum_monate: 6,
        aktueller_lernbeleg: null,
      },
    ];
    const onChange = vi.fn();
    const anzeigen = (auswahl: WizardPaketaenderungDto) => (
      <PaketwahlForm
        formular={f}
        auswahl={auswahl}
        onChange={onChange}
        renderSource={() => null}
      />
    );
    const { rerender } = render(anzeigen(f.aktuelle_auswahl));
    const variante = screen.getByRole("combobox", { name: "Ausprägung" });
    const monate = screen.getByRole("spinbutton", {
      name: "Aufenthaltsmonate (mindestens 6)",
    });
    expect(variante).toHaveValue("");
    expect(monate).toHaveValue(null);
    expect(onChange).not.toHaveBeenCalled();
    fireEvent.change(variante, { target: { value: "ort-b" } });
    let auswahl = onChange.mock.lastCall![0] as WizardPaketaenderungDto;
    expect(auswahl.sonderfertigkeitswahlen).toEqual({ [instanz]: "ort-b" });
    expect(auswahl.sonderfertigkeitsbelege?.[instanz] ?? null).toBeNull();

    f.sonderfertigkeitswahlen[0].aktuelle_variante = "ort-b";
    rerender(anzeigen(auswahl));
    fireEvent.change(variante, { target: { value: "" } });
    auswahl = onChange.mock.lastCall![0] as WizardPaketaenderungDto;
    expect(auswahl.sonderfertigkeitswahlen).toEqual({ [instanz]: null });
    rerender(anzeigen(auswahl));
    expect(variante).toHaveValue("");
    expect(monate).toHaveValue(null);

    fireEvent.change(monate, { target: { value: "6" } });
    expect(onChange.mock.lastCall![0].sonderfertigkeitsbelege).toEqual({
      [instanz]: {
        monate: 6,
        laengere_unterbrechungen: false,
        anerkannt: false,
        begruendung: "",
      },
    });
  });

  it("zeigt Kontext und Quellen getrennt vom Lernbeleg und bewahrt veraltete Auswahlen sichtbar", () => {
    const f = formular();
    f.aktuelle_auswahl.eintrag = f.optionen[0].schluessel;
    const instanz = "paket-sf:profession:neutral:kontext";
    f.sonderfertigkeitswahlen = [
      {
        instanz_id: instanz,
        titel: "Neutrale Kenntnis",
        bindung_fest: false,
        vergabe: "verbilligt",
        erworben: false,
        optionen: [{ id: "ort-a", anzeig_name: "Ort A", quelle }],
        aktuelle_variante: "ort-alt",
        aufenthalt_minimum_monate: 12,
        aktueller_lernbeleg: {
          monate: 12,
          laengere_unterbrechungen: false,
          anerkannt: false,
          begruendung: "Alter Kontext",
        },
        kontext: {
          beschreibung: "Nur belegte Kontexte.",
          optionen: [{ id: "ort-a", anzeig_name: "Kontext A", quelle }],
        },
      },
    ];
    const onChange = vi.fn();
    render(
      <PaketwahlForm
        formular={f}
        auswahl={f.aktuelle_auswahl}
        onChange={onChange}
        renderSource={() => null}
      />,
    );
    const select = screen.getByRole("combobox", { name: "Kontext" });
    expect(select).toHaveValue("ort-alt");
    expect(screen.getByRole("alert")).toHaveTextContent("passt nicht mehr");
    expect(
      screen.getByRole("option", { name: "Kontext A – Ort A" }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("spinbutton", {
        name: "Aufenthaltsmonate (mindestens 12)",
      }),
    ).toHaveValue(12);
    expect(onChange).not.toHaveBeenCalled();
    fireEvent.change(select, { target: { value: "ort-a" } });
    expect(onChange.mock.lastCall![0].sonderfertigkeitswahlen).toEqual({
      [instanz]: "ort-a",
    });
    expect(onChange.mock.lastCall![0].sonderfertigkeitsbelege).toEqual({
      [instanz]: null,
    });
  });

  it("bewahrt beim Ändern von Aufenthaltsmonaten Unterbrechungsanerkennung und Begründung", () => {
    const f = formular();
    f.aktuelle_auswahl.eintrag = f.optionen[0].schluessel;
    const instanz = "paket-sf:profession:neutral:ort";
    const beleg = {
      monate: 12,
      laengere_unterbrechungen: true,
      anerkannt: true,
      begruendung: "Die dokumentierten Aufenthalte werden zusammen anerkannt.",
    };
    f.sonderfertigkeitswahlen = [
      {
        instanz_id: instanz,
        titel: "Ortskenntnis",
        bindung_fest: false,
        vergabe: "automatisch",
        erworben: true,
        optionen: [{ id: "ort-a", anzeig_name: "Ort A", quelle }],
        aktuelle_variante: "ort-a",
        aufenthalt_minimum_monate: 6,
        aktueller_lernbeleg: beleg,
      },
    ];
    const onChange = vi.fn();
    const anzeigen = (auswahl: WizardPaketaenderungDto) => (
      <PaketwahlForm
        formular={f}
        auswahl={auswahl}
        onChange={onChange}
        renderSource={() => null}
      />
    );
    const { rerender } = render(anzeigen(f.aktuelle_auswahl));
    const monate = screen.getByRole("spinbutton", {
      name: "Aufenthaltsmonate (mindestens 6)",
    });
    expect(
      screen.getByRole("checkbox", {
        name: "Aufenthalt trotz Unterbrechungen anerkannt",
      }),
    ).toBeChecked();
    expect(screen.getByRole("textbox", { name: "Begründung" })).toHaveValue(
      beleg.begruendung,
    );
    fireEvent.change(monate, { target: { value: "13" } });
    let auswahl = onChange.mock.lastCall![0] as WizardPaketaenderungDto;
    expect(auswahl.sonderfertigkeitsbelege).toEqual({
      [instanz]: { ...beleg, monate: 13 },
    });
    rerender(anzeigen(auswahl));
    fireEvent.change(monate, { target: { value: "" } });
    auswahl = onChange.mock.lastCall![0] as WizardPaketaenderungDto;
    expect(auswahl.sonderfertigkeitsbelege).toEqual({ [instanz]: null });
    rerender(anzeigen(auswahl));
    expect(monate).toHaveValue(null);
    expect(
      screen.queryByRole("checkbox", { name: "Längere Unterbrechungen" }),
    ).not.toBeInTheDocument();
  });

  it("zeigt zum gewählten Eintrag gehörende Profile bereits in der Vorschau als gebunden", () => {
    const f = formular();
    const profil = {
      ...option("Basisprofil"),
      schluessel: {
        katalogart: "professionsvariante" as const,
        id: "basisprofil",
      },
    };
    f.varianten = [profil];
    f.gebundene_varianten = [profil.schluessel];
    f.aktuelle_auswahl.eintrag = f.optionen[0].schluessel;
    render(
      <PaketwahlForm
        formular={f}
        auswahl={f.aktuelle_auswahl}
        onChange={vi.fn()}
        renderSource={() => null}
      />,
    );
    const feld = screen.getByRole("checkbox", { name: /Basisprofil/ });
    expect(feld).toBeChecked();
    expect(feld).toBeDisabled();
  });

  it("zeigt Freigaben, filtert gesperrte Optionen und findet Schreibvarianten", () => {
    const f = formular();
    render(
      <PaketwahlForm
        formular={f}
        auswahl={f.aktuelle_auswahl}
        onChange={vi.fn()}
        renderSource={() => null}
      />,
    );
    expect(screen.getByRole("radio", { name: /freigabe/ })).toBeInTheDocument();
    expect(
      screen.queryByRole("radio", { name: /gesperrt/ }),
    ).not.toBeInTheDocument();
    fireEvent.change(screen.getByRole("searchbox"), {
      target: { value: "SCHREIBVARIANTE" },
    });
    expect(screen.getAllByRole("radio")).toHaveLength(2);
    fireEvent.click(screen.getByRole("checkbox", { name: "Alle anzeigen" }));
    expect(screen.getAllByRole("radio")).toHaveLength(3);
  });

  it("bewahrt eine inzwischen gesperrte Auswahl samt Begründung", () => {
    const f = formular();
    f.aktuelle_auswahl.eintrag = f.optionen[2].schluessel;
    render(
      <PaketwahlForm
        formular={f}
        auswahl={f.aktuelle_auswahl}
        onChange={vi.fn()}
        renderSource={() => null}
      />,
    );
    expect(screen.getByRole("radio", { name: /gesperrt/ })).toBeChecked();
    expect(screen.getByText("Expliziter Ausschluss")).toBeInTheDocument();
  });

  it("entscheidet keine Pflichtwahl vor und bewahrt Eingaben bis zum Fachabgleich", () => {
    const f = formular();
    f.aktuelle_auswahl.eintrag = f.optionen[0].schluessel;
    f.aktuelle_auswahl.wuerfe = { groesse: [4] };
    f.wahlgruppen = [
      {
        ursprung: f.optionen[0].schluessel,
        id: "pflicht",
        titel: "Pflichtwahl",
        minimum: 1,
        maximum: 1,
        verschieden: true,
        punktebudget: null,
        maximum_pro_option: null,
        optionen: [option("erstes"), option("zweites")],
        aktuelle_wahl: {
          ursprung: f.optionen[0].schluessel,
          wahlgruppen_id: "pflicht",
          gewaehlt: [],
          punkteverteilung: null,
        },
      },
    ];
    const onChange = vi.fn();
    render(
      <PaketwahlForm
        formular={f}
        auswahl={f.aktuelle_auswahl}
        onChange={onChange}
        renderSource={() => null}
      />,
    );
    expect(screen.getByRole("checkbox", { name: "erstes" })).not.toBeChecked();
    expect(screen.getByRole("checkbox", { name: "zweites" })).not.toBeChecked();
    fireEvent.click(screen.getByRole("radio", { name: /freigabe/ }));
    expect(onChange.mock.lastCall?.[0].wuerfe).toEqual({ groesse: [4] });
  });
});

describe("Sonderfertigkeitsalternative und benannte Ausprägung", () => {
  const slot = "paket-sf:profession:zulaessig:alternative";
  const beleg = {
    monate: 6,
    laengere_unterbrechungen: false,
    anerkannt: false,
    begruendung: "Wohnbiografie",
  };
  const fall = (): WizardPaketformularDto => {
    const f = formular();
    f.aktuelle_auswahl.eintrag = f.optionen[0].schluessel;
    f.sonderfertigkeitsalternativen = [
      {
        instanz_id: slot,
        beschreibung: "Genau ein Angebot",
        aktuelle_wahl: null,
        erworben: false,
        quelle,
        optionen: [
          { id: "katalog", anzeig_name: "Katalogkenntnis", quelle },
          { id: "benannt", anzeig_name: "Benannte Kenntnis", quelle },
        ],
      },
    ];
    return f;
  };
  it("wählt nichts vor und setzt beim Zweigwechsel nur eigene Folgefelder zurück", () => {
    const f = fall();
    f.aktuelle_auswahl.sonderfertigkeitswahlen = {
      [slot]: "alt",
      fremd: "bleibt",
    };
    f.aktuelle_auswahl.sonderfertigkeitsbelege = {
      [slot]: beleg,
      fremd: beleg,
    };
    const onChange = vi.fn();
    render(
      <PaketwahlForm
        formular={f}
        auswahl={f.aktuelle_auswahl}
        onChange={onChange}
        renderSource={() => null}
      />,
    );
    expect(
      screen.getByRole("combobox", { name: "Sonderfertigkeit" }),
    ).toHaveValue("");
    expect(onChange).not.toHaveBeenCalled();
    fireEvent.change(
      screen.getByRole("combobox", { name: "Sonderfertigkeit" }),
      { target: { value: "benannt" } },
    );
    const a = onChange.mock.lastCall?.[0];
    expect(a.sonderfertigkeitsalternativen[slot]).toBe("benannt");
    expect(a.sonderfertigkeitswahlen).toEqual({
      [slot]: null,
      fremd: "bleibt",
    });
    expect(a.sonderfertigkeitsbelege).toEqual({ [slot]: null, fremd: beleg });
  });
  it("zeigt eine automatische Sonderfertigkeit als enthalten und erlaubt die Korrektur der Auswahl", () => {
    const f = fall();
    f.sonderfertigkeitsalternativen![0].vergabe = "automatisch";
    f.sonderfertigkeitsalternativen![0].aktuelle_wahl = "katalog";
    f.sonderfertigkeitsalternativen![0].erworben = true;
    const onChange = vi.fn();
    render(
      <PaketwahlForm
        formular={f}
        auswahl={f.aktuelle_auswahl}
        onChange={onChange}
        renderSource={() => null}
      />,
    );

    const gruppe = screen.getByRole("group", {
      name: "Automatische Sonderfertigkeit",
    });
    expect(within(gruppe).getByText("Im Paket enthalten.")).toBeVisible();
    const wahl = within(gruppe).getByRole("combobox");
    expect(wahl).toBeEnabled();
    fireEvent.change(wahl, { target: { value: "benannt" } });
    expect(
      onChange.mock.lastCall?.[0].sonderfertigkeitsalternativen[slot],
    ).toBe("benannt");
  });

  it("bindet Ortsbenennung und Reisebeleg getrennt und schützt bezahlte Entscheidungen", () => {
    const f = fall();
    f.sonderfertigkeitsalternativen![0].aktuelle_wahl = "benannt";
    f.sonderfertigkeitswahlen = [
      {
        instanz_id: slot,
        titel: "Benannte Kenntnis",
        bindung_fest: false,
        vergabe: "verbilligt",
        erworben: false,
        optionen: [],
        aktuelle_variante: null,
        aktueller_lernbeleg: beleg,
        aufenthalt_minimum_monate: 6,
        freie_auspraegung: "Örtlichkeit begrenzen",
        aktuelle_benennung: "Nordbezirk",
        reisebeleg_erlaubt: true,
      },
    ];
    const onChange = vi.fn();
    const view = render(
      <PaketwahlForm
        formular={f}
        auswahl={f.aktuelle_auswahl}
        onChange={onChange}
        renderSource={() => null}
      />,
    );
    fireEvent.change(
      screen.getByRole("textbox", { name: /Benannte Ausprägung/ }),
      { target: { value: "Südbezirk" } },
    );
    expect(onChange.mock.lastCall?.[0].sonderfertigkeitsbenennungen[slot]).toBe(
      "Südbezirk",
    );
    expect(
      onChange.mock.lastCall?.[0].sonderfertigkeitsbelege[slot],
    ).toBeNull();
    fireEvent.click(screen.getByRole("checkbox", { name: /häufigere Reisen/ }));
    expect(onChange.mock.lastCall?.[0].sonderfertigkeitsbelege[slot]).toEqual({
      monate: 0,
      laengere_unterbrechungen: false,
      anerkannt: false,
      begruendung: "",
      reisebeleg: true,
    });
    f.sonderfertigkeitsalternativen![0].erworben = true;
    f.sonderfertigkeitswahlen![0].erworben = true;
    view.rerender(
      <PaketwahlForm
        formular={f}
        auswahl={f.aktuelle_auswahl}
        onChange={onChange}
        renderSource={() => null}
      />,
    );
    expect(
      screen.getByRole("combobox", { name: "Sonderfertigkeit" }),
    ).toBeDisabled();
    expect(
      screen.getByRole("textbox", { name: /Benannte Ausprägung/ }),
    ).toBeDisabled();
  });

  it("verlangt für enthaltene Ortskenntnis nur die Benennung", () => {
    const f = fall();
    f.sonderfertigkeitsalternativen = [];
    f.sonderfertigkeitswahlen = [
      {
        instanz_id: slot,
        titel: "Benannte Kenntnis",
        bindung_fest: false,
        vergabe: "automatisch",
        erworben: true,
        optionen: [],
        aktuelle_variante: null,
        aktueller_lernbeleg: beleg,
        aufenthalt_minimum_monate: null,
        reisebeleg_erlaubt: false,
        freie_auspraegung: "Benenne ein passendes Revier.",
        aktuelle_benennung: "Nordbezirk",
      },
    ];
    const onChange = vi.fn();
    render(
      <PaketwahlForm
        formular={f}
        auswahl={f.aktuelle_auswahl}
        onChange={onChange}
        renderSource={() => null}
      />,
    );

    const name = screen.getByRole("textbox", { name: /Benannte Ausprägung/ });
    expect(name).toBeEnabled();
    expect(name).toHaveAccessibleDescription("Benenne ein passendes Revier.");
    expect(screen.queryByText(/häufigere Reisen/)).not.toBeInTheDocument();
    expect(screen.queryByText(/Aufenthaltsmonate/)).not.toBeInTheDocument();
    expect(screen.queryByText(/Unterbrechungen/)).not.toBeInTheDocument();
    expect(name).toHaveValue("Nordbezirk");
    fireEvent.change(name, { target: { value: "Südbezirk" } });
    expect(onChange.mock.lastCall?.[0].sonderfertigkeitsbenennungen[slot]).toBe(
      "Südbezirk",
    );
    expect(
      onChange.mock.lastCall?.[0].sonderfertigkeitsbelege[slot],
    ).toBeNull();
  });
});

it("bewahrt Bekenntnis und Verpflichtung gemeinsam im Entwurf", () => {
  const s = regulaereSchule();
  const lehre = s.regel.regulaere_lehre!;
  delete lehre.gegenueber;
  delete lehre.ritualunterricht;
  lehre.verpflichtungswahl = ["Schule und Gilde", "Schule und Hof"];
  lehre.aufnahme = { bekenntnis: "Beispielglauben", bedingte_zauber: [] };
  const { aendere, onChange } = zeigeSchule(s);
  aendere(/Bekennt sich/, "true");
  aendere(/Wem ist die Figur verpflichtet/, "Schule und Hof");
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: { aufnahme: { verpflichtung: "Schule und Hof", bekenntnis: true } },
  });
  aendere(/Bekennt sich/, "false");
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: { aufnahme: { verpflichtung: "Schule und Hof", bekenntnis: false } },
  });
});

it("hält die Verpflichtungswahl und die Aktivierung im selben Entwurf", () => {
  const s = regulaereSchule();
  const lehre = s.regel.regulaere_lehre!;
  delete lehre.gegenueber;
  delete lehre.ritualunterricht;
  lehre.verpflichtungswahl = ["Krone", "Gilde", "Orden"];
  const { aendere, onChange } = zeigeSchule(s);
  const feld = /Wem ist die Figur verpflichtet/;
  expect(screen.getByLabelText(feld)).toHaveValue("");
  aendere(feld, "Krone");
  aendere(/Zusatzzauber für Start-AP/, "mut");
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: { aufnahme: { verpflichtung: "Krone" }, zusatzzauber: ["mut"] },
  });
  aendere(feld, "Orden");
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: { aufnahme: { verpflichtung: "Orden" }, zusatzzauber: ["mut"] },
  });
  aendere(feld, "");
  expect(onChange.mock.lastCall![0]).not.toHaveProperty(
    "zeit.aufnahme.verpflichtung",
  );
});

it("trennt Gastunterricht und reguläre Formeln auch bei gleicher Repräsentation", () => {
  const s = regulaereSchule();
  const lehre = s.regel.regulaere_lehre!;
  delete lehre.ritualunterricht;
  lehre.erschwerte_zauber = lehre.bester_ruf;
  lehre.gastunterricht = {
    zauber: lehre.bester_ruf,
    bedingung: "Die Spielleitung bestätigt den Besuch.",
  };
  lehre.bester_ruf = [];
  const { aendere, onChange } = zeigeSchule(s);
  expect(screen.getByText(/bestätigt den Besuch/)).toBeInTheDocument();
  expect(screen.getByText(/eine Spalte mehr für Mutprobe/)).toBeInTheDocument();
  const gast = document.querySelectorAll('option[value="mut"]');
  expect(gast).toHaveLength(1);
  expect(gast[0].parentElement?.getAttribute("label")).toBe(
    "Gastunterricht mit Zustimmung der Spielleitung",
  );
  aendere(/Zusatzzauber für Start-AP/, "mut");
  expect(onChange.mock.lastCall![0]).toMatchObject({
    zeit: { zusatzzauber: ["mut"] },
  });
});

it("sperrt die andere Fremdsprache sofort und gibt sie nach einem Wechsel wieder frei", () => {
  const f = formular();
  const s = regulaereSchule();
  s.regel.regulaere_lehre!.fremdsprachenwahl = {
    gruppe: "Erste",
    zweite_fremdsprache: "Zweite",
    sprachbedingungen: {},
  };
  f.historische_ausbildung = s;
  const ursprung = f.optionen[0].schluessel;
  f.aktuelle_auswahl.eintrag = ursprung;
  f.wahlgruppen = ["Erste", "Zweite"].map((id) => ({
    ursprung,
    id,
    titel: id,
    minimum: 1,
    maximum: 1,
    verschieden: true,
    punktebudget: null,
    maximum_pro_option: null,
    optionen: ["Nord", "Sued"].map((n) => ({
      ...option(n),
      schluessel: { katalogart: "fertigkeit" as const, id: n },
    })),
    aktuelle_wahl: {
      ursprung,
      wahlgruppen_id: id,
      gewaehlt: [],
      punkteverteilung: null,
    },
  }));
  const onChange = vi.fn();
  const feld = (a: WizardPaketaenderungDto) => (
    <PaketwahlForm
      formular={f}
      auswahl={a}
      onChange={onChange}
      renderSource={() => null}
    />
  );
  const { rerender } = render(feld(f.aktuelle_auswahl));
  const sprache = (gruppe: string, name: string) =>
    within(screen.getByRole("group", { name: gruppe })).getByRole("checkbox", {
      name,
    });
  const waehle = (gruppe: string, name: string) => {
    fireEvent.click(sprache(gruppe, name));
    rerender(feld(onChange.mock.lastCall![0]));
  };
  waehle("Erste", "Nord");
  expect(sprache("Zweite", "Nord")).toBeDisabled();
  waehle("Erste", "Sued");
  expect(sprache("Zweite", "Nord")).toBeEnabled();
  waehle("Zweite", "Nord");
  expect(sprache("Erste", "Nord")).toBeDisabled();
  expect(sprache("Erste", "Sued")).toBeChecked();
});

it("filtert passende Schriften sofort und behält nur kompatible Wahlen", () => {
  const f = formular();
  const s = regulaereSchule();
  s.regel.regulaere_lehre!.fremdsprachenwahl = {
    gruppe: "sprache",
    sprachbedingungen: {},
    passende_schrift: {
      gruppe: "schrift",
      schriftbindungen: {
        Nord: { status: "belegt", schriften: ["Gemeinsam", "Runen"], quelle },
        Sued: { status: "belegt", schriften: ["Gemeinsam", "Glyphen"], quelle },
      },
    },
  };
  f.historische_ausbildung = s;
  const ursprung = f.optionen[0].schluessel;
  f.aktuelle_auswahl.eintrag = ursprung;
  f.wahlgruppen = ["sprache", "schrift"].map((id, i) => ({
    ursprung,
    id,
    titel: id,
    minimum: 1,
    maximum: 1,
    verschieden: true,
    punktebudget: null,
    maximum_pro_option: null,
    optionen: (i ? ["Gemeinsam", "Runen", "Glyphen"] : ["Nord", "Sued"]).map(
      (n) => ({
        ...option(n),
        schluessel: { katalogart: "fertigkeit" as const, id: n },
      }),
    ),
    aktuelle_wahl: {
      ursprung,
      wahlgruppen_id: id,
      gewaehlt: [],
      punkteverteilung: null,
    },
  }));
  const onChange = vi.fn();
  const feld = (a: WizardPaketaenderungDto) => (
    <PaketwahlForm
      formular={f}
      auswahl={a}
      onChange={onChange}
      renderSource={() => null}
    />
  );
  const { rerender } = render(feld(f.aktuelle_auswahl));
  const waehle = (name: string) => {
    fireEvent.click(screen.getByRole("checkbox", { name }));
    rerender(feld(onChange.mock.lastCall![0]));
  };
  expect(
    screen.getByText("Wähle zuerst die Fremdsprache."),
  ).toBeInTheDocument();
  waehle("Nord");
  expect(
    screen.queryByRole("checkbox", { name: "Glyphen" }),
  ).not.toBeInTheDocument();
  waehle("Runen");
  waehle("Sued");
  expect(onChange.mock.lastCall![0].paketwahlen).toHaveLength(1);
  expect(
    screen.queryByRole("checkbox", { name: "Runen" }),
  ).not.toBeInTheDocument();
  waehle("Gemeinsam");
  waehle("Nord");
  expect(screen.getByRole("checkbox", { name: "Gemeinsam" })).toBeChecked();
});
