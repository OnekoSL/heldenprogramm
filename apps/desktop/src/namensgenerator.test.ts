import { describe, expect, it } from "vitest";
import { namensstile } from "./namensstile";
import { namensvorschlaege, passenderStil } from "./namensgenerator";

describe("Namensgenerator", () => {
  it("bietet auch ohne gewählte Herkunft Namen an und ordnet jede Kennung eindeutig zu", () => {
    expect(passenderStil(null).titel).toBe("Mittelreich");
    const kennungen = namensstile.flatMap((s) => s.kennungen);
    expect(new Set(kennungen).size).toBe(kennungen.length);
  });

  it.each(namensstile)(
    "liefert für $titel vier neue Namen ohne Wiederholung",
    (stil) => {
      const namen = [...stil.maennlich.split(" "), ...stil.weiblich.split(" ")];
      expect(new Set(namen).size).toBe(namen.length);
      for (const form of ["weiblich", "maennlich", "alle"] as const) {
        const erlaubt = form === "alle" ? namen : stil[form].split(" ");
        const belegt = erlaubt.slice(0, 5);
        const vorschlaege = namensvorschlaege(stil, form, belegt);
        expect(vorschlaege).toHaveLength(4);
        const vornamen = vorschlaege.map((text) => text.split(" ")[0]);
        expect(new Set(vornamen).size).toBe(4);
        for (const name of vornamen) {
          expect(erlaubt).toContain(name);
          expect(belegt).not.toContain(name);
        }
        for (const text of vorschlaege) {
          expect(text).toMatch(/^\S+( \S+)+$/);
          expect(text).not.toContain("undefined");
        }
      }
    },
  );
});
