import type { Heldenentwurf } from "@heldenprogramm/contracts";
import { namensstile, type Namensstil } from "./namensstile";
import { sichereZufallszahl } from "./zufall";

const formen = ["weiblich", "maennlich"] as const;
export type Vornamen = (typeof formen)[number] | "alle";

export function passenderStil(
  auswahlen: Heldenentwurf["auswahlen"],
): Namensstil {
  for (const wahl of [auswahlen?.kultur, auswahlen?.rasse]) {
    if (wahl?.status !== "aufgeloest") continue;
    const stil = namensstile.find((s) => s.kennungen.includes(wahl.id));
    if (stil) return stil;
  }
  return namensstile.find((s) => s.titel === "Mittelreich")!;
}

function ziehe<T>(pool: T[]): T {
  return pool.splice(sichereZufallszahl(pool.length) - 1, 1)[0];
}

export function namensvorschlaege(
  stil: Namensstil,
  vornamen: Vornamen,
  bisher: string[],
): string[] {
  // Ohne Zurücklegen ziehen. Auch beim Neuwürfeln bleiben alle vier
  // Rufnamen neu, selbst wenn nur Vornamen angezeigt werden.
  const belegt = new Set(bisher.map((name) => name.trim().split(" ")[0]));
  const pool = formen
    .filter((form) => vornamen === "alle" || vornamen === form)
    .flatMap((form) => stil[form].split(" ").map((name) => ({ form, name })))
    .filter(({ name }) => !belegt.has(name));
  const benutzt = new Set<string>();
  return Array.from({ length: 4 }, () => {
    const { name, form } = ziehe(pool);
    const zusaetze =
      typeof stil.zusatz === "string" ? stil.zusatz : stil.zusatz[form];
    const zusatz = ziehe(
      zusaetze.split(" ").filter((teil) => !benutzt.has(teil)),
    );
    benutzt.add(zusatz);
    return stil.verbinde
      ? stil.verbinde(name, zusatz, form)
      : name + " " + zusatz;
  });
}
