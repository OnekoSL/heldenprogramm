import type {
  Heldenentwurf,
  WizardAusbildungszeitDto,
  Zauberzustand,
} from "@heldenprogramm/contracts";

import { spaltenname } from "./zauberAnzeige";

export function Zauberdetails({ zauber }: { zauber: Zauberzustand }) {
  const spalte = zauber.effektive_steigerungsspalte;
  return (
    <span className="zauberdetails">
      {zauber.hauszauber && "Hauszauber · "}
      Start-ZfW {zauber.startwert_aus_paketen} ·{" "}
      {zauber.eigene_repraesentation
        ? "Eigene Repräsentation"
        : "Fremdrepräsentation"}{" "}
      ({zauber.repraesentation.anzeig_name}) · Komplexität{" "}
      {zauber.komplexitaet.toUpperCase()} · Lernspalte {spaltenname(spalte)}
    </span>
  );
}

export function Startzauber({
  zauber,
  ausbildung,
}: {
  zauber: Heldenentwurf["zauber"];
  ausbildung?: WizardAusbildungszeitDto;
}) {
  const tierarten = new Map<string, string>();
  ausbildung?.regel.wandelschule?.formen.forEach((f, i) => {
    const art = ausbildung.zeit?.wandelschule?.tierarten[i].trim();
    if (f.status === "aufgeloest" && art) tierarten.set(f.id, art);
  });
  const eintraege = Object.entries(zauber ?? {})
    .filter(([, z]) => (z.startwert_aus_paketen ?? 0) > 0)
    .sort(
      ([, a], [, b]) =>
        Number(a.eigene_repraesentation) - Number(b.eigene_repraesentation) ||
        a.katalog.anzeig_name.localeCompare(b.katalog.anzeig_name, "de"),
    );
  if (!eintraege.length) return null;
  return (
    <section className="wide-field" aria-label="Übernommene Startzauber">
      <h4>Übernommene Startzauber ({eintraege.length})</h4>
      <ul className="startzauber">
        {eintraege.map(([id, z]) => (
          <li key={id}>
            <strong>
              {z.katalog.anzeig_name}
              {tierarten.has(id) && ` · ${tierarten.get(id)}`}
            </strong>
            <Zauberdetails zauber={z} />
          </li>
        ))}
      </ul>
    </section>
  );
}
