import type {
  Ausbildungszeit,
  Konzilslehre,
  WizardAusbildungszeitDto,
  Zaubermerkmalart,
} from "@heldenprogramm/contracts";
import { schulbezeichnung } from "./zauberAnzeige";

function merkmale(arten: Zaubermerkmalart[]) {
  return arten
    .map((art) => {
      const text = art.replace("ae", "ä").replace("oe", "ö");
      return text.charAt(0).toUpperCase() + text.slice(1);
    })
    .join(", ");
}

export function KonzilslehreFelder({
  konzil,
  ausbildung,
  daten,
  onChange,
}: {
  konzil: Konzilslehre;
  ausbildung: WizardAusbildungszeitDto;
  daten: Ausbildungszeit;
  onChange: (neu: Ausbildungszeit | null) => void;
}) {
  const jahre = daten.zusaetzliche_lehrjahre;
  function aktualisieren(neu: Ausbildungszeit) {
    onChange(
      neu.zusaetzliche_lehrjahre == null &&
        !neu.hexalogien_anwenden &&
        !neu.zusatzzauber.length
        ? null
        : neu,
    );
  }
  function setzeJahre(wert: string) {
    const n = wert === "" ? undefined : Number(wert);
    if (n != null && (!Number.isInteger(n) || n < 0 || n > 65535)) return;
    aktualisieren({ ...daten, zusaetzliche_lehrjahre: n });
  }
  return (
    <>
      <p>{ausbildung.regel.hinweis}</p>
      <p>
        <strong>Prinzipientreue</strong> · {konzil.prinzipien}
      </p>
      <label>
        Zusätzliche Lehrjahre am Konzil
        <input
          type="number"
          min={konzil.mindestjahre}
          max={65535}
          placeholder={String(konzil.uebliche_jahre)}
          value={jahre ?? ""}
          onChange={(e) => setzeJahre(e.target.value)}
        />
      </label>
      <p>
        Ohne Angabe gelten die üblichen {konzil.uebliche_jahre} Jahre.
        Mindestens {konzil.mindestjahre} Jahre kommen zur regulären Ausbildung
        hinzu.
      </p>
      {jahre != null && (
        <button type="button" onClick={() => setzeJahre("")}>
          Übliche Lehrzeit verwenden
        </button>
      )}
      {!!konzil.hexalogien?.length && (
        <>
          <label className="checkbox-label">
            <input
              type="checkbox"
              checked={daten.hexalogien_anwenden ?? false}
              onChange={(e) =>
                aktualisieren({
                  ...daten,
                  hexalogien_anwenden: e.target.checked || undefined,
                })
              }
            />
            Expertenregel für Hexalogien
          </label>
          <p>
            Bis zum höchsten Zauberwert der Gruppe lernen Sie eine Spalte
            günstiger. Das Gegenelement zählt dabei nicht mit.
          </p>
        </>
      )}
      <details>
        <summary>Vorgaben für die Zauberwahl</summary>
        {!!konzil.verbotene_merkmale.length && (
          <p>Verbotene Merkmale · {merkmale(konzil.verbotene_merkmale)}</p>
        )}
        {!!konzil.abgeratene_merkmale.length && (
          <p>
            Das Konzil rät von diesen Merkmalen ab ·{" "}
            {merkmale(konzil.abgeratene_merkmale)}
          </p>
        )}
        {!!konzil.ausgeschlossen.length && (
          <p>
            Ausgeschlossene Formeln ·{" "}
            {konzil.ausgeschlossen.map(schulbezeichnung(ausbildung)).join(", ")}
          </p>
        )}
        {!!konzil.druidische_zauber.length && (
          <p>
            Druidische Formeln ·{" "}
            {konzil.druidische_zauber
              .map(schulbezeichnung(ausbildung))
              .join(", ")}
          </p>
        )}
      </details>
      <p>
        Im Schritt „Start-AP, Fertigkeiten, Zauber &amp; Alter“ können Sie die
        Formeln bis zum jeweils angezeigten Höchstwert steigern.
      </p>
    </>
  );
}
