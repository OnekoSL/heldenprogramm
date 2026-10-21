import type {
  DruckwertDto,
  PdfRenderfehlerDto,
  PdfoptionenDto,
  DruckprojektionsfehlerDto,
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

export function druckwert<T>(feld: DruckwertDto<T>): T | string {
  switch (feld.status) {
    case "bekannt":
      return feld.wert;
    case "vorlaeufig":
      return feld.hinweise.join("; ");
    case "unbekannt":
      return feld.grund;
    case "nicht-anwendbar":
      return feld.grund;
    default: {
      const unerreichbar: never = feld;
      return unerreichbar;
    }
  }
}

export function druckfehler(fehler: DruckprojektionsfehlerDto): string {
  switch (fehler.art) {
    case "altbestand-nicht-unterstuetzt":
      return "DOC-007";
    case "paketabweichung":
      return fehler.felder.join(", ");
    case "auswertung-fehlgeschlagen":
      return fehler.detail;
    default: {
      const unerreichbar: never = fehler;
      return unerreichbar;
    }
  }
}

export function dateinameNachAktion(
  aktion: HeldendateiaktionDto,
): string | null {
  if (aktion.status === "bereit") return aktion.datei.dateiname;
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

export function pdfOptionen(options: PdfoptionenDto): string {
  switch (options.seitenprofil) {
    case "einseitig":
      return "Einseitig";
    case "duplex":
      return "Duplex";
    default: {
      const rest: never = options.seitenprofil;
      return rest;
    }
  }
}
export function pdfFehler(error: PdfRenderfehlerDto): string {
  switch (error.art) {
    case "vertragsabweichung":
    case "kompilierung-fehlgeschlagen":
      return error.detail;
    case "ressource-fehlt":
    case "ressource-abweichend":
      return error.datei;
    case "zeichen-nicht-darstellbar":
      return error.zeichen;
    case "start-fehlgeschlagen":
    case "zeitlimit":
    case "abgebrochen":
    case "dateifehler":
      return error.art;
    default: {
      const rest: never = error;
      return rest;
    }
  }
}
