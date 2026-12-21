import type {
  WizardAenderungDto,
  WizardTiergestaltDto,
} from "@heldenprogramm/contracts";

export function TiergestaltenSteigerung({
  formen,
  draft,
  onChange,
}: {
  formen: WizardTiergestaltDto[];
  draft: Extract<
    WizardAenderungDto,
    {
      schritt:
        "start-ap-fertigkeiten-zauber-und-alter" | "tiergestalten-steigern";
    }
  >;
  onChange: (neu: WizardAenderungDto) => void;
}) {
  const gewaehlt =
    draft.schritt === "tiergestalten-steigern" ? draft.ziele : {};
  function setzen(form: WizardTiergestaltDto, ziel: number) {
    const ziele = { ...gewaehlt };
    // Auch nach einer erfolgreichen Vorschau bleibt der gespeicherte ZfW
    // der Vergleichswert für die Übernahme.
    const erwartet = ziele[form.zauber]?.erwartet ?? form.wert;
    if (ziel === erwartet) delete ziele[form.zauber];
    else ziele[form.zauber] = { tierart: form.tierart, erwartet, ziel };
    const alterswahl = draft.alterswahl;
    onChange(
      Object.keys(ziele).length
        ? { schritt: "tiergestalten-steigern", alterswahl, ziele }
        : { schritt: "start-ap-fertigkeiten-zauber-und-alter", alterswahl },
    );
  }

  return (
    <fieldset className="wide-field">
      <legend>Tiergestalten mit Start-AP steigern</legend>
      <p>
        Der Startwert nimmt die Steigerung zurück. Zum Ändern der Tierart zuerst
        die Rücknahme übernehmen.
      </p>
      <div className="tiergestalten">
        {formen.map((form, i) => {
          const aktuell = gewaehlt[form.zauber]?.ziel ?? form.wert;
          const maximum = Math.max(form.start, form.maximum ?? form.start);
          return (
            <div key={form.zauber}>
              <label>
                ZfW für {form.tierart || `Tiergestalt ${i + 1}`}
                <select
                  disabled={!!form.sperrgrund}
                  value={aktuell}
                  onChange={(e) => setzen(form, Number(e.target.value))}
                >
                  {(aktuell > maximum || aktuell < form.start) && (
                    <option value={aktuell} disabled>
                      {aktuell}
                    </option>
                  )}
                  {Array.from({ length: maximum - form.start + 1 }, (_, n) => (
                    <option key={n} value={form.start + n}>
                      {form.start + n}
                      {n === 0 ? " (Start)" : ""}
                    </option>
                  ))}
                </select>
              </label>
              <small>
                {form.sperrgrund ??
                  (aktuell === form.wert
                    ? `${form.ap} AP`
                    : "Kosten werden berechnet …")}
              </small>
            </div>
          );
        })}
      </div>
    </fieldset>
  );
}
