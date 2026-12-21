import { fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { expect, it } from "vitest";
import type { Namenslehre, Namenswahl } from "@heldenprogramm/contracts";
import { NamenswahlFelder } from "./Namenswahl";

const quelle = {
  quelle_id: "neutral",
  buchseiten: [],
  pdf_seiten: [],
  hinweis: null,
};
const lehre: Namenslehre = {
  minor: "klein",
  maior: "gross",
  integra: "bonus",
  besitz: "buch",
  niedere: 1,
  gehoernte: 1,
  gesamtqualitaet: 3,
  namen: {
    A: { rang: "nieder", verbreitung: 4, maximum: 5 },
    B: { rang: "gehoernt", verbreitung: 3, maximum: 4 },
    C: { rang: "beide", verbreitung: 3, maximum: 2 },
  },
  konstruktion: ["formel"],
  vorlagen: [],
  quelle,
  thesenquelle: quelle,
};

function Formular() {
  const [wahl, setze] = useState<Namenswahl>({
    grundwissen: {},
    integra: null,
    niedere: {},
    gehoernte: {},
    thesen: [{ zauber: "formel", name: "Werk", verbreitung: 4, qualitaet: 1 }],
  });
  return (
    <NamenswahlFelder
      lehre={lehre}
      wahl={wahl}
      zauber={null}
      onChange={setze}
    />
  );
}

it("hält Grundwissen, Ritual, Besitz und Konstruktionsthesen getrennt bearbeitbar", () => {
  render(<Formular />);
  const auswahl = (label: string, value: string) =>
    fireEvent.change(screen.getByLabelText(label), { target: { value } });
  const grund = screen.getByLabelText("Grundwissen ergänzen");
  expect(grund.querySelectorAll("option")).toHaveLength(2);
  auswahl("Grundwissen ergänzen", "A");
  auswahl("Grundwissen · Qualität A", "3");
  auswahl("Invocatio Integra", "A");
  auswahl("Gehörnte Dämonen ergänzen", "B");
  auswahl("Niedere Dämonen ergänzen", "C");
  expect(screen.getByText("Grundwissen · 3 Qualitätspunkte")).toBeTruthy();
  auswahl("Gehörnte Dämonen · Qualität B", "0");
  expect(screen.queryByLabelText("Gehörnte Dämonen · Qualität B")).toBeNull();
  expect(screen.getByLabelText("Niedere Dämonen · Qualität C")).toBeTruthy();
  auswahl("Geschöpf", "Weitere Form");
  fireEvent.click(screen.getByText("These entfernen"));
  expect(screen.queryByLabelText("Geschöpf")).toBeNull();
  expect(
    (screen.getByLabelText("Invocatio Integra") as HTMLSelectElement).value,
  ).toBe("A");
});
