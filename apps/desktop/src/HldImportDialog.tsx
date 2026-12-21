import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type {
  HeldendateiaktionDto,
  HldArchivanalyse,
  HldArchivanalyseAntwortDto,
  HldEintragsauswahl,
} from "@heldenprogramm/contracts";
import { fehlermeldung, open } from "./nativeDialogs";

interface HldImportDialogProps {
  onClose: () => void;
  onImported: (antwort: HeldendateiaktionDto) => void;
}

export function HldImportDialog({ onClose, onImported }: HldImportDialogProps) {
  const [pfad, setPfad] = useState<string | null>(null);
  const [analyse, setAnalyse] = useState<HldArchivanalyse | null>(null);
  const [suche, setSuche] = useState("");
  const [fehler, setFehler] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const waehleArchiv = async () => {
    const gewaehlt = await open({
      title: "HLD-Archiv auswählen",
      multiple: false,
      directory: false,
      filters: [{ name: "Helden-Software-Archiv", extensions: ["hld"] }],
    });
    if (typeof gewaehlt !== "string") return;
    setBusy(true);
    setFehler(null);
    setAnalyse(null);
    setPfad(null);
    try {
      const antwort = await invoke<HldArchivanalyseAntwortDto>(
        "analysiere_hld_archiv",
        { pfad: gewaehlt },
      );
      if (antwort.status === "fehler") {
        setFehler(antwort.fehler.meldung);
      } else {
        setPfad(gewaehlt);
        setAnalyse(antwort.analyse);
      }
    } catch (error) {
      setFehler(fehlermeldung(error));
    } finally {
      setBusy(false);
    }
  };

  const importiere = async (eintragsname: string) => {
    if (!pfad || !analyse) return;
    const eintrag = analyse.eintraege.find(
      (wert) => wert.eintragsname === eintragsname,
    );
    if (!eintrag) return;
    const auswahl: HldEintragsauswahl = {
      archivdateiname: pfad.split(/[\\/]/).pop() ?? "helden.zip.hld",
      archiv_pruefsumme: analyse.archiv_pruefsumme,
      eintragsname,
      eintrag_pruefsumme: eintrag.eintrag_pruefsumme,
    };
    setBusy(true);
    try {
      const antwort = await invoke<HeldendateiaktionDto>(
        "importiere_hld_eintrag",
        { pfad, auswahl },
      );
      if (antwort.status === "fehler") setFehler(antwort.fehler.meldung);
      else onImported(antwort);
    } catch (error) {
      setFehler(fehlermeldung(error));
    } finally {
      setBusy(false);
    }
  };

  const eintraege =
    analyse?.eintraege.filter((eintrag) =>
      `${eintrag.anzeigename ?? ""} ${eintrag.eintragsname} ${eintrag.regelsysteme.join(" ")}`
        .toLocaleLowerCase("de-DE")
        .includes(suche.toLocaleLowerCase("de-DE")),
    ) ?? [];

  return (
    <div className="modal-backdrop" role="presentation">
      <section
        className="hld-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="hld-import-title"
      >
        <div className="step-header">
          <div>
            <p className="eyebrow">Nur lesender Quellzugriff</p>
            <h2 id="hld-import-title">HLD-Altbestand importieren</h2>
          </div>
          <button type="button" onClick={onClose} disabled={busy}>
            Schließen
          </button>
        </div>
        <p>
          Das Archiv wird ausschließlich im Speicher analysiert und niemals
          verändert.
        </p>
        <button
          type="button"
          onClick={() => void waehleArchiv()}
          disabled={busy}
        >
          HLD-Archiv auswählen
        </button>
        {analyse && (
          <>
            <label className="hld-search">
              Held suchen
              <input
                value={suche}
                onChange={(event) => setSuche(event.target.value)}
              />
            </label>
            <div className="hld-entry-list">
              {eintraege.map((eintrag) => (
                <article key={eintrag.eintragsname} className="hld-entry">
                  <div>
                    <strong>
                      {eintrag.anzeigename ?? eintrag.eintragsname}
                    </strong>
                    <small>
                      {eintrag.regelsysteme.join(", ") ||
                        "Regelsystem unbekannt"}{" "}
                      · XML {eintrag.xml_version ?? "unbekannt"}
                    </small>
                    {eintrag.meldung && <p>{eintrag.meldung}</p>}
                  </div>
                  <button
                    type="button"
                    disabled={!eintrag.importierbar || busy}
                    onClick={() => void importiere(eintrag.eintragsname)}
                  >
                    Importieren
                  </button>
                </article>
              ))}
            </div>
          </>
        )}
        {fehler && (
          <p className="form-error" role="alert">
            {fehler}
          </p>
        )}
      </section>
    </div>
  );
}
