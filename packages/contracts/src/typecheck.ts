import type {
  ApAusgabenkategorie,
  ApZweckbindung,
  Bedingung,
  Entwurfsabgleich,
  Folgeentscheidungsart,
  GeladeneHeldendatei,
  HeldendateiaktionDto,
  Heldendatei,
  Heldenentwurf,
  Katalogreferenz,
  Paketoperation,
  Rassendokument,
  RegeldatenKatalogreferenz,
  Regelpaket,
  Wertausdruck,
  Verwerfungsgrund,
} from "./generated";

export function dateinameNachAktion(
  aktion: HeldendateiaktionDto,
): string | null {
  if (aktion.status === "bereit" || aktion.status === "altbestand-bereit")
    return aktion.datei.dateiname;
  if (aktion.status === "wiederherstellung-verfuegbar") {
    return aktion.sicherungsname;
  }
  return null;
}

export function istZweckgebunden(
  bindung: ApZweckbindung,
  kategorie: ApAusgabenkategorie,
): boolean {
  return (
    bindung.erlaubte_kategorien.length === 0 ||
    bindung.erlaubte_kategorien.includes(kategorie)
  );
}

export function referenzBezeichnung(referenz: Katalogreferenz): string {
  if (referenz.status === "aufgeloest") {
    return `${referenz.anzeig_name}@${referenz.katalogversion}`;
  }

  return referenz.erwartete_id === null
    ? referenz.anzeig_name
    : `${referenz.anzeig_name} (${referenz.erwartete_id})`;
}

export function istEntwurf(held: Heldenentwurf): boolean {
  return held.status === "entwurf";
}

export function regeldatenReferenzId(
  referenz: RegeldatenKatalogreferenz,
): string | null {
  return referenz.status === "aufgeloest" ? referenz.id : referenz.erwartete_id;
}

export function beschreibeBedingung(bedingung: Bedingung): string {
  if (bedingung.typ === "vergleich") {
    return bedingung.operator;
  }
  return bedingung.typ;
}

export function istKonstante(ausdruck: Wertausdruck): boolean {
  return ausdruck.typ === "ganzzahl" || ausdruck.typ === "dezimalzahl";
}

export function katalogart(dokument: Rassendokument): string {
  return dokument.katalogart;
}

export function operationsart(operation: Paketoperation): string {
  return operation.operation;
}

export function paketversion(paket: Regelpaket): string {
  return paket.manifest.paket_version;
}

export function heldendateiPaketversion(datei: Heldendatei): string {
  return datei.inhalt.art === "heldenentwurf"
    ? datei.inhalt.regelpaket.paket_version
    : "hld-altbestand";
}

export function importberichtAnzahl(datei: Heldendatei): number {
  return datei.inhalt.art === "hld-altbestand"
    ? datei.inhalt.altbestand.importbericht.length
    : 0;
}

export function wurdeMigriert(geladen: GeladeneHeldendatei): boolean {
  return geladen.migrationen.length > 0;
}

export function ersterVerwerfungsgrund(
  abgleich: Entwurfsabgleich,
): Verwerfungsgrund | null {
  return abgleich.verworfene_folgeentscheidungen[0]?.grund ?? null;
}

export function enthaeltVerworfenePaketwahl(
  abgleich: Entwurfsabgleich,
): boolean {
  const arten: Folgeentscheidungsart[] = ["paketwahl", "paketwahloption"];
  return abgleich.verworfene_folgeentscheidungen.some((wert) =>
    arten.includes(wert.art),
  );
}
