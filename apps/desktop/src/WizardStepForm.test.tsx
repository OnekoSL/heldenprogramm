import { useState } from "react";
import { fireEvent, render, screen, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import type {
  Heldenentwurf,
  WizardFormularDto,
  WizardKampfangebotDto,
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
