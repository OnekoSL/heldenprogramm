import { useState } from "react";
import { fireEvent, render, screen, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import type {
  Heldenentwurf,
  WizardFormularDto,
  WizardKampfangebotDto,
  WizardPaketwahlgruppeDto,
} from "@heldenprogramm/contracts";
import { WizardStepForm } from "./WizardStepForm";
import { erstelleFormularentwurf } from "./wizardDraft";

function angebot(
  id: string,
  modus: "nahkampf" | "fernkampf",
  at: number | null,
  pa: number | null,
): WizardKampfangebotDto {
  const quelle = {
    quelle_id: "neutrale-quelle",
    buchseiten: [],
    pdf_seiten: [],
    hinweis: null,
  };
  return {
    talent: { id, anzeig_name: id, quelle },
    werte: {
      talent: {
        status: "aufgeloest",
        katalogart: "fertigkeit",
        id,
        anzeig_name: id,
        katalogversion: "1.0.0",
        quelle,
      },
      modus,
      talentwert: 3,
      at_anteil: at,
      pa_anteil: pa,
      attacke: modus === "nahkampf" ? 9 : null,
      parade: modus === "nahkampf" ? 8 : null,
      fernkampf: modus === "fernkampf" ? 11 : null,
    },
  };
}

const formular: WizardFormularDto = {
  typ: "kampfwerte",
  bestaetigt: false,
  angebote: [
    angebot("Dolche", "nahkampf", 2, 1),
    angebot("Armbrust", "fernkampf", null, null),
  ],
};

function Form({
  formular: aktuellesFormular = formular,
}: {
  formular?: WizardFormularDto;
}) {
  const [draft, setDraft] = useState(
    erstelleFormularentwurf(aktuellesFormular),
  );
  return (
    <WizardStepForm
      formular={aktuellesFormular}
      draft={draft}
      onChange={setDraft}
      entwurf={{} as Heldenentwurf}
      aussehen={null}
      renderSource={() => null}
    />
  );
}

describe("Kampfwertaufteilung", () => {
  it("zeigt gelieferte Stilboni getrennt von Talentwert und Anteilen, ohne Endwerte erneut zu erhöhen", () => {
    const stilangebot = angebot("Waffenlos", "nahkampf", 2, 1);
    stilangebot.stilbonus = { attacke: 1, parade: 1 };
    stilangebot.werte.attacke = 10;
    stilangebot.werte.parade = 9;
    render(
      <Form
        formular={{
          typ: "kampfwerte",
          bestaetigt: false,
          angebote: [stilangebot, angebot("Dolche", "nahkampf", 2, 1)],
        }}
      />,
    );
    expect(screen.getByLabelText("Stilbonus Waffenlos")).toHaveTextContent(
      "Stilbonus: AT +1 / PA +1",
    );
    expect(screen.queryByLabelText("Stilbonus Dolche")).not.toBeInTheDocument();
    expect(screen.getByLabelText("AT Waffenlos")).toHaveTextContent("10");
    expect(screen.getByLabelText("PA Waffenlos")).toHaveTextContent("9");
    expect(screen.getByLabelText("AT-Anteil Waffenlos")).toHaveValue(2);
    expect(screen.getByLabelText("PA-Anteil Waffenlos")).toHaveValue(1);
    const zeile = screen.getByLabelText("AT Waffenlos").closest("tr")!;
    expect(within(zeile).getByText("3")).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText("AT-Anteil Waffenlos"), {
      target: { value: "" },
    });
    expect(screen.getByLabelText("AT Waffenlos")).toHaveTextContent("–");
    expect(screen.getByLabelText("PA Waffenlos")).toHaveTextContent("–");
  });

  it("übernimmt vorhandene Anteile und trennt Nahkampf und Fernkampf", () => {
    render(<Form />);
    expect(screen.getByLabelText("AT-Anteil Dolche")).toHaveValue(2);
    expect(screen.getByLabelText("PA-Anteil Dolche")).toHaveValue(1);
    const tables = screen.getAllByRole("table");
    expect(tables).toHaveLength(2);
    expect(within(tables[0]).queryByText("FK")).not.toBeInTheDocument();
    expect(within(tables[1]).queryByText("AT-Anteil")).not.toBeInTheDocument();
    expect(within(tables[1]).getByText("11")).toBeInTheDocument();
  });

  it("zeigt nach einer Änderung keine veralteten berechneten Werte oder erfundene Null", () => {
    render(<Form />);
    expect(screen.getByLabelText("AT Dolche")).toHaveTextContent("9");
    fireEvent.change(screen.getByLabelText("AT-Anteil Dolche"), {
      target: { value: "" },
    });
    expect(screen.getByLabelText("AT-Anteil Dolche")).toHaveValue(null);
    expect(screen.getByLabelText("AT Dolche")).toHaveTextContent("–");
    expect(screen.getByLabelText("PA Dolche")).toHaveTextContent("–");
    expect(screen.getByLabelText("PA-Anteil Dolche")).toHaveValue(1);
  });

  it("legt für unbekannte Anteile keine Verteilung fest", () => {
    const draft = erstelleFormularentwurf({
      typ: "kampfwerte",
      bestaetigt: false,
      angebote: [angebot("Dolche", "nahkampf", null, null)],
    });
    expect(draft).toEqual({
      schritt: "kampfwertaufteilung",
      aufteilungen: [{ talent: "Dolche", at_anteil: null, pa_anteil: null }],
    });
  });
});

const punkteformular: Extract<
  WizardFormularDto,
  { typ: "vor-nachteile-und-sonderfertigkeiten" }
> = {
  typ: "vor-nachteile-und-sonderfertigkeiten",
  veteran: false,
  gebildet: null,
  veteran_option: angebot("Veteran", "nahkampf", 0, 0).talent,
  gebildet_option: angebot("Gebildet", "nahkampf", 0, 0).talent,
  punktnachteile: [
    {
      option: angebot("Punktnachteil", "nahkampf", 0, 0).talent,
      automatisch: 4,
      eigene_punkte: 3,
      gesamt: 7,
      minimum: 4,
      maximum: 11,
      eigene_punkte_maximum: 7,
    },
  ],
};
function Punkteform({
  formular = punkteformular,
}: {
  formular?: WizardFormularDto;
}) {
  const [draft, setDraft] = useState(erstelleFormularentwurf(formular));
  return (
    <>
      <WizardStepForm
        formular={formular}
        entwurf={{} as Heldenentwurf}
        aussehen={null}
        draft={draft}
        onChange={setDraft}
        renderSource={() => null}
      />
      <output data-testid="draft">{JSON.stringify(draft)}</output>
    </>
  );
}
it("zeigt Paketanteil und Gesamtwert und übermittelt ausschließlich zusätzliche Punkte", () => {
  render(<Punkteform />);
  expect(
    screen.queryByRole("combobox", { name: "Ersatzfertigkeit" }),
  ).not.toBeInTheDocument();
  const input = screen.getByRole("spinbutton", {
    name: /Punktnachteil: zusätzliche Punkte/,
  });
  expect(input).toHaveValue(3);
  expect(input).toHaveAttribute("max", "7");
  expect(
    screen.getByText(/Automatisch: 4; zuletzt berechneter Gesamtwert: 7/),
  ).toBeInTheDocument();
  fireEvent.change(input, { target: { value: "2" } });
  expect(
    JSON.parse(screen.getByTestId("draft").textContent!).punkte_nachteile,
  ).toEqual({ Punktnachteil: 2 });
  expect(
    screen.getByText(/zuletzt berechneter Gesamtwert: 7/),
  ).toBeInTheDocument();
});

function ersatzgruppe(): WizardPaketwahlgruppeDto {
  const ursprung = { katalogart: "kultur", id: "neutrale-kultur" } as const;
  const ziel = {
    katalogart: "sonderfertigkeit",
    id: "ersatzfertigkeit",
  } as const;
  return {
    ursprung,
    id: "sf-ersatzverbilligung-ausgangsfertigkeit",
    titel: "Ersatzverbilligung: Ausgangsfertigkeit",
    minimum: 1,
    maximum: 1,
    verschieden: true,
    punktebudget: null,
    maximum_pro_option: null,
    optionen: [
      {
        schluessel: ziel,
        anzeig_name: "Geeignete Ersatzfertigkeit",
        kategorie: "Katalog",
        suchbegriffe: [],
        basis_id: null,
        kosten_gp: null,
        status: "passend",
        gruende: [],
        quelle: punkteformular.veteran_option.quelle,
      },
    ],
    aktuelle_wahl: {
      ursprung,
      wahlgruppen_id: "sf-ersatzverbilligung-ausgangsfertigkeit",
      gewaehlt: [],
      punkteverteilung: null,
    },
  };
}

it("übermittelt die Ersatzverbilligung erst nach ausdrücklicher Wahl und kann sie wieder leeren", () => {
  const gruppe = ersatzgruppe();
  const ziel = gruppe.optionen[0].schluessel;
  render(
    <Punkteform
      formular={{ ...punkteformular, ersatzverbilligungen: [gruppe] }}
    />,
  );

  const eingabe = screen.getByRole("combobox", { name: "Ersatzfertigkeit" });
  expect(eingabe).toHaveValue("");
  const draft = () => JSON.parse(screen.getByTestId("draft").textContent!);
  expect(draft().ersatzverbilligungen).toEqual([gruppe.aktuelle_wahl]);
  fireEvent.change(eingabe, { target: { value: ziel.id } });
  expect(draft().ersatzverbilligungen).toEqual([
    {
      ...gruppe.aktuelle_wahl,
      gewaehlt: [ziel],
      sonderfertigkeitsvariante: null,
    },
  ]);
  fireEvent.change(eingabe, { target: { value: "" } });
  expect(draft().ersatzverbilligungen).toEqual([
    { ...gruppe.aktuelle_wahl, sonderfertigkeitsvariante: null },
  ]);
});

function ersatzgruppeMitVarianten(): WizardPaketwahlgruppeDto {
  const gruppe = ersatzgruppe();
  gruppe.optionen.push({
    ...gruppe.optionen[0],
    schluessel: { katalogart: "sonderfertigkeit", id: "stilfertigkeit" },
    anzeig_name: "Stilfertigkeit",
    sonderfertigkeitsvarianten: [
      { id: "talent-a", anzeig_name: "Talent A" },
      { id: "talent-b", anzeig_name: "Talent B" },
    ],
  });
  return gruppe;
}

it("verlangt eine ausdrückliche Ausprägung und verwirft sie beim Wechsel der Ersatzfertigkeit", () => {
  const gruppe = ersatzgruppeMitVarianten();
  render(
    <Punkteform
      formular={{ ...punkteformular, ersatzverbilligungen: [gruppe] }}
    />,
  );
  const ziel = screen.getByRole("combobox", { name: "Ersatzfertigkeit" });
  const auspraegung = () =>
    screen.queryByRole("combobox", { name: "Ausprägung der Ersatzfertigkeit" });
  const wahl = () =>
    JSON.parse(screen.getByTestId("draft").textContent!)
      .ersatzverbilligungen[0];
  expect(ziel).toHaveValue("");
  expect(auspraegung()).not.toBeInTheDocument();

  fireEvent.change(ziel, { target: { value: "stilfertigkeit" } });
  expect(auspraegung()).toHaveValue("");
  expect(wahl().sonderfertigkeitsvariante).toBeNull();
  for (const variante of ["talent-a", "talent-b"]) {
    fireEvent.change(auspraegung()!, { target: { value: variante } });
    expect(wahl()).toEqual({
      ...gruppe.aktuelle_wahl,
      gewaehlt: [gruppe.optionen[1].schluessel],
      sonderfertigkeitsvariante: variante,
    });
  }
  fireEvent.change(auspraegung()!, { target: { value: "" } });
  expect(wahl().sonderfertigkeitsvariante).toBeNull();
  fireEvent.change(auspraegung()!, { target: { value: "talent-a" } });
  fireEvent.change(ziel, { target: { value: "ersatzfertigkeit" } });
  expect(auspraegung()).not.toBeInTheDocument();
  expect(wahl().sonderfertigkeitsvariante).toBeNull();
  fireEvent.change(ziel, { target: { value: "stilfertigkeit" } });
  expect(auspraegung()).toHaveValue("");
  expect(wahl().sonderfertigkeitsvariante).toBeNull();
  fireEvent.change(auspraegung()!, { target: { value: "talent-b" } });
  fireEvent.change(ziel, { target: { value: "" } });
  expect(wahl().gewaehlt).toEqual([]);
  expect(wahl().sonderfertigkeitsvariante).toBeNull();
});

it("stellt die gespeicherte Ausprägung ohne neue Vorauswahl wieder her", () => {
  const gruppe = ersatzgruppeMitVarianten();
  gruppe.aktuelle_wahl.gewaehlt = [gruppe.optionen[1].schluessel];
  gruppe.aktuelle_wahl.sonderfertigkeitsvariante = "talent-b";
  render(
    <Punkteform
      formular={{ ...punkteformular, ersatzverbilligungen: [gruppe] }}
    />,
  );
  expect(
    screen.getByRole("combobox", { name: "Ausprägung der Ersatzfertigkeit" }),
  ).toHaveValue("talent-b");
  expect(
    JSON.parse(screen.getByTestId("draft").textContent!).ersatzverbilligungen,
  ).toEqual([gruppe.aktuelle_wahl]);
});

it("zeigt berechnete Ersatzgründe nur für die unveränderte vollständige Auswahl", () => {
  const gruppe = ersatzgruppeMitVarianten();
  const grund = "Mit Ersatzverbilligung: 2 GP / 75 AP";
  const weitererGrund = "Berechneter Hinweis zur Auswahl";
  gruppe.optionen[1].gruende = [grund, weitererGrund];
  gruppe.aktuelle_wahl.gewaehlt = [gruppe.optionen[1].schluessel];
  gruppe.aktuelle_wahl.sonderfertigkeitsvariante = "talent-b";
  render(
    <Punkteform
      formular={{ ...punkteformular, ersatzverbilligungen: [gruppe] }}
    />,
  );
  const auspraegung = () =>
    screen.getByRole("combobox", { name: "Ausprägung der Ersatzfertigkeit" });
  const pruefeAnzeige = (aktuell: boolean) => {
    for (const text of [grund, weitererGrund]) {
      if (aktuell) expect(screen.getByText(text)).toBeInTheDocument();
      else expect(screen.queryByText(text)).not.toBeInTheDocument();
    }
    const hinweis = screen.queryByText(
      "Die Kosten werden nach Übernahme der vollständigen Auswahl berechnet.",
    );
    if (aktuell) expect(hinweis).not.toBeInTheDocument();
    else expect(hinweis).toBeInTheDocument();
  };
  pruefeAnzeige(true);
  fireEvent.change(auspraegung(), { target: { value: "" } });
  pruefeAnzeige(false);
  fireEvent.change(auspraegung(), { target: { value: "talent-a" } });
  pruefeAnzeige(false);
  fireEvent.change(auspraegung(), { target: { value: "talent-b" } });
  pruefeAnzeige(true);
  const ziel = screen.getByRole("combobox", { name: "Ersatzfertigkeit" });
  fireEvent.change(ziel, { target: { value: "ersatzfertigkeit" } });
  pruefeAnzeige(false);
  fireEvent.change(ziel, { target: { value: "stilfertigkeit" } });
  pruefeAnzeige(false);
  fireEvent.change(auspraegung(), { target: { value: "talent-b" } });
  pruefeAnzeige(true);
});

it("bewahrt berechnete Gründe einer historischen Ersatzwahl ohne Variantenfeld", () => {
  const gruppe = ersatzgruppe();
  const grund = "Berechnete variantefreie Ersatzverbilligung";
  gruppe.optionen[0].gruende = [grund];
  gruppe.aktuelle_wahl.gewaehlt = [gruppe.optionen[0].schluessel];
  render(
    <Punkteform
      formular={{ ...punkteformular, ersatzverbilligungen: [gruppe] }}
    />,
  );
  expect(screen.getByText(grund)).toBeInTheDocument();
  const ziel = screen.getByRole("combobox", { name: "Ersatzfertigkeit" });
  fireEvent.change(ziel, { target: { value: "" } });
  expect(screen.queryByText(grund)).not.toBeInTheDocument();
  fireEvent.change(ziel, { target: { value: "ersatzfertigkeit" } });
  expect(screen.getByText(grund)).toBeInTheDocument();
});

it("zeigt eine unpassende gespeicherte Ausprägung zur ausdrücklichen Korrektur", () => {
  const gruppe = ersatzgruppeMitVarianten();
  gruppe.aktuelle_wahl.gewaehlt = [gruppe.optionen[1].schluessel];
  gruppe.aktuelle_wahl.sonderfertigkeitsvariante = "veraltetes-talent";
  render(
    <Punkteform
      formular={{ ...punkteformular, ersatzverbilligungen: [gruppe] }}
    />,
  );
  const auspraegung = screen.getByRole("combobox", {
    name: "Ausprägung der Ersatzfertigkeit",
  });
  expect(auspraegung).toHaveValue("veraltetes-talent");
  expect(screen.getByRole("alert")).toHaveTextContent(
    "Die gespeicherte Ausprägung passt nicht zur Ersatzfertigkeit",
  );
  fireEvent.change(auspraegung, { target: { value: "talent-a" } });
  expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  expect(
    JSON.parse(screen.getByTestId("draft").textContent!).ersatzverbilligungen[0]
      .sonderfertigkeitsvariante,
  ).toBe("talent-a");
});
