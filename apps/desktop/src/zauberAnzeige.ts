import type {
  RegeldatenKatalogreferenz,
  Steigerungsspalte,
  WizardAusbildungszeitDto,
  WizardLehrzauberDto,
} from "@heldenprogramm/contracts";

export function schulbezeichnung(ausbildung: WizardAusbildungszeitDto) {
  return (r: RegeldatenKatalogreferenz) =>
    r.status === "aufgeloest"
      ? (ausbildung.bezeichnungen?.[r.id] ?? r.id)
      : r.anzeig_name;
}

export function spaltenname(spalte: Steigerungsspalte) {
  return spalte === "a-plus" ? "A+" : spalte.toUpperCase();
}

export function lehrdetails(z: WizardLehrzauberDto) {
  return `${z.ap} AP · ${z.repraesentation} · Spalte ${spaltenname(z.spalte)}${z.selbststudium ? " · Selbststudium (+1 Spalte)" : ""}${z.abgeraten ? " · Vom Konzil abgeraten" : ""}${z.freigabe ? " · Freigabe erforderlich" : ""}`;
}
