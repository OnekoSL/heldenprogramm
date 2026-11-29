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

function Form() {
  const [draft, setDraft] = useState(erstelleFormularentwurf(formular));
  return (
    <WizardStepForm
      formular={formular}
      draft={draft}
      onChange={setDraft}
      entwurf={{} as Heldenentwurf}
      aussehen={null}
      renderSource={() => null}
    />
  );
}

describe("Kampfwertaufteilung", () => {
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

const punkteformular: WizardFormularDto = {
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

it("übermittelt die Ersatzverbilligung erst nach ausdrücklicher Wahl und kann sie wieder leeren", () => {
  const ursprung = { katalogart: "kultur", id: "neutrale-kultur" } as const;
  const ziel = {
    katalogart: "sonderfertigkeit",
    id: "ersatzfertigkeit",
  } as const;
  const gruppe: WizardPaketwahlgruppeDto = {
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
    { ...gruppe.aktuelle_wahl, gewaehlt: [ziel] },
  ]);
  fireEvent.change(eingabe, { target: { value: "" } });
  expect(draft().ersatzverbilligungen).toEqual([gruppe.aktuelle_wahl]);
});
