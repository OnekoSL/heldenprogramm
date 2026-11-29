import { fireEvent, render, screen, within } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import type {
  WizardPaketformularDto,
  WizardPaketaenderungDto,
  WizardPaketoptionDto,
} from "@heldenprogramm/contracts";
import { PaketwahlForm } from "./PaketwahlForm";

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

describe("freie Paketauswahl", () => {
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
    const beleg = {
      monate: 18,
      laengere_unterbrechungen: false,
      anerkannt: false,
      begruendung: "Noch nicht übernommene Änderung.",
    };
    const auswahl = {
      ...f.aktuelle_auswahl,
      sonderfertigkeitswahlen: { [alt]: "eis", [neu]: "meer" },
      sonderfertigkeitsbelege: { [alt]: beleg, [neu]: { ...beleg, monate: 1 } },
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
    fireEvent.click(screen.getByRole("checkbox", { name: /^profil-a ·/ }));
    const a = onChange.mock.lastCall![0] as WizardPaketaenderungDto;
    expect(a.varianten).toEqual([]);
    expect(a.sonderfertigkeitswahlen).toEqual({ [alt]: "eis" });
    expect(a.sonderfertigkeitsbelege).toEqual({ [alt]: beleg });
    expect(auswahl.sonderfertigkeitsbelege[neu].monate).toBe(1);
  });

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

  it("lässt die Benennung einer enthaltenen Paketvergabe zu", () => {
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
        aufenthalt_minimum_monate: 6,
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
