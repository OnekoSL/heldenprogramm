import type {
  WizardAenderungDto,
  WizardLehrsteigerungDto,
} from "@heldenprogramm/contracts";
import { spaltenname } from "./zauberAnzeige";

export function LehrzauberSteigerung({
  angebote,
  draft,
  onChange,
}: {
  angebote: WizardLehrsteigerungDto[];
  draft: Extract<WizardAenderungDto, { alterswahl: unknown }>;
  onChange: (neu: WizardAenderungDto) => void;
}) {
  const gewaehlt = draft.schritt === "lehrzauber-steigern" ? draft.ziele : {};
  const gesperrt =
    draft.schritt !== "start-ap-fertigkeiten-zauber-und-alter" &&
    draft.schritt !== "lehrzauber-steigern";
  function setzen(form: WizardLehrsteigerungDto, ziel: number) {
    const ziele = { ...gewaehlt };
    const erwartet = ziele[form.zauber]?.erwartet ?? form.wert;
    if (ziel === erwartet) delete ziele[form.zauber];
    else ziele[form.zauber] = { erwartet, ziel };
    const alterswahl = draft.alterswahl;
    onChange(
      Object.keys(ziele).length
        ? { schritt: "lehrzauber-steigern", alterswahl, ziele }
        : { schritt: "start-ap-fertigkeiten-zauber-und-alter", alterswahl },
    );
  }
  function zeile(z: WizardLehrsteigerungDto) {
    const ziel = gewaehlt[z.zauber]?.ziel ?? z.wert;
    const max = Math.max(z.start, z.maximum ?? z.start);
    return (
      <li key={z.zauber} className="lehrzauber">
        <label>
          ZfW für {z.name}
          <select
            disabled={!!z.sperrgrund}
            value={ziel}
            onChange={(e) => setzen(z, Number(e.target.value))}
          >
            {(ziel > max || ziel < z.start) && (
              <option value={ziel} disabled>
                {ziel}
              </option>
            )}
            {Array.from({ length: max - z.start + 1 }, (_, i) => (
              <option key={i} value={z.start + i}>
                {z.start + i}
                {i === 0 ? " (Start)" : ""}
              </option>
            ))}
          </select>
        </label>
        <span>
          {z.hauszauber && "Hauszauber · "}
          {z.repraesentation} ·{" "}
          {!z.eigene_repraesentation && "Fremdrepräsentation · "}
          {z.selbststudium && "Selbststudium (+1 Spalte) · "}Spalte{" "}
          {spaltenname(z.spalte)}
          {z.maximum != null && ` · Höchstens ZfW ${z.maximum}`}
          {z.start === 0 && ` · Aktivierung ${z.aktivierung_ap} AP`}
          {ziel === z.wert
            ? ` · Steigerung ${z.steigerung_ap} AP`
            : " · Kosten werden berechnet …"}
          {z.sperrgrund && <small className="form-help">{z.sperrgrund}</small>}
        </span>
      </li>
    );
  }
  const zusatz = angebote.filter((z) => z.start === 0);
  const selbst = angebote.filter((z) => z.start > 0 && z.selbststudium);
  const fremd = angebote.filter(
    (z) => z.start > 0 && !z.selbststudium && !z.eigene_repraesentation,
  );
  const weitere = angebote.filter(
    (z) => z.start > 0 && !z.selbststudium && z.eigene_repraesentation,
  );
  return (
    <fieldset className="wide-field" disabled={gesperrt}>
      <legend>Lehrzauber mit Start-AP steigern</legend>
      <p>
        {gesperrt
          ? "Bitte zuerst die andere Änderung übernehmen oder zurücksetzen."
          : "Die Wahl des Startwerts nimmt die Steigerung zurück. Zusatzzauber bleiben auf ZfW 0 aktiviert, bis Sie sie im Schritt Profession abwählen."}
      </p>
      {!!zusatz.length && (
        <>
          <h4>Zusatzzauber</h4>
          <ul className="startzauber">{zusatz.map(zeile)}</ul>
        </>
      )}
      {!!selbst.length && (
        <>
          <h4>Startzauber im Selbststudium</h4>
          <ul className="startzauber">{selbst.map(zeile)}</ul>
        </>
      )}
      {!!fremd.length && (
        <>
          <h4>Startzauber in Fremdrepräsentation</h4>
          <ul className="startzauber">{fremd.map(zeile)}</ul>
        </>
      )}
      {!!weitere.length && (
        <details>
          <summary>Weitere Startzauber ({weitere.length})</summary>
          <ul className="startzauber">{weitere.map(zeile)}</ul>
        </details>
      )}
    </fieldset>
  );
}
