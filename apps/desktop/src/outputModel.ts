import type {
  AusgabeoptionenDto,
  AusgabefehlerDto,
  DruckprojektionsfehlerDto,
  PdfRenderfehlerDto,
} from "@heldenprogramm/contracts";
export const DEFAULT_OUTPUT_OPTIONS: AusgabeoptionenDto = {
  dokument: { hintergrund: false, ausgabedatum: null },
  pdf: { seitenprofil: "einseitig", quellenanhang: false },
  abschnitte: ["stammdaten", "talente", "kampf", "besitz"],
};
export function outputError(error: unknown): string {
  if (typeof error !== "object" || error === null || !("art" in error))
    return error instanceof Error ? error.message : String(error);
  const e = error as AusgabefehlerDto;
  switch (e.art) {
    case "sitzung-nicht-bereit":
      return "Für diesen Dokumenttyp ist die Druckausgabe noch nicht verfügbar.";
    case "veraltet":
      return "Der Held wurde geändert. Bitte die Vorschau aktualisieren.";
    case "auftrag-fehlt":
      return "Dieser Ausgabeauftrag ist nicht mehr verfügbar. Bitte die Vorschau aktualisieren.";
    case "abgebrochen":
      return "Die Ausgabe wurde abgebrochen.";
    case "zieldatei-geaendert":
      return "Die Zieldatei wurde zwischenzeitlich geändert. Bitte erneut auswählen und bestätigen.";
    case "datei":
    case "windows":
    case "optionen":
      return e.meldung;
    case "projektion":
      return projectionError(e.fehler);
    case "pdf":
      return pdfError(e.fehler);
    default: {
      const exhaustive: never = e;
      return String(exhaustive);
    }
  }
}

function projectionError(e: DruckprojektionsfehlerDto): string {
  switch (e.art) {
    case "altbestand-nicht-unterstuetzt":
      return "Importierte Altbestände können noch nicht als Heldendokument ausgegeben werden.";
    case "paketabweichung":
      return "Das geladene Regelpaket entspricht nicht der Paketbindung des Helden. Bitte das gebundene Paket verwenden.";
    case "auswertung-fehlgeschlagen":
      return `Die Druckdaten konnten nicht ausgewertet werden: ${e.detail}`;
    default: {
      const exhaustive: never = e;
      return String(exhaustive);
    }
  }
}
function pdfError(e: PdfRenderfehlerDto): string {
  switch (e.art) {
    case "vertragsabweichung":
      return "Die Druckdaten sind nicht mit dieser PDF-Ausgabe kompatibel.";
    case "ressource-fehlt":
    case "ressource-abweichend":
      return "Die mitgelieferten Druckressourcen fehlen oder wurden verändert. Bitte die Installation reparieren.";
    case "zeichen-nicht-darstellbar":
      return `Dieses Zeichen kann mit der Druckschrift nicht dargestellt werden: ${e.zeichen}`;
    case "start-fehlgeschlagen":
      return "Der lokale PDF-Dienst konnte nicht gestartet werden.";
    case "kompilierung-fehlgeschlagen":
      return `Das PDF konnte nicht erzeugt werden: ${e.detail}`;
    case "zeitlimit":
      return "Die PDF-Erzeugung hat das Zeitlimit überschritten. Bitte erneut versuchen.";
    case "abgebrochen":
      return "Die PDF-Erzeugung wurde abgebrochen.";
    case "dateifehler":
      return "Die temporären Druckdaten konnten nicht gelesen oder geschrieben werden.";
    default: {
      const exhaustive: never = e;
      return String(exhaustive);
    }
  }
}
