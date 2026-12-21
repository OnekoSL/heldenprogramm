import type { ReactNode } from "react";
import type {
  Quellenreferenz,
  WizardMagischeSonderfertigkeitDto,
  Sonderfertigkeitslernbeleg,
  WizardMerkmalskenntnisDto,
  WizardMerkmalswahlDto,
} from "@heldenprogramm/contracts";

function Lernbeleg({
  name,
  monate,
  beleg,
  onChange,
}: {
  name: string;
  monate: number;
  beleg?: Sonderfertigkeitslernbeleg | null;
  onChange: (neu: Sonderfertigkeitslernbeleg) => void;
}) {
  const aktuell = beleg ?? {
    monate: 0,
    anerkannt: false,
    laengere_unterbrechungen: false,
    begruendung: "",
  };
  return (
    <fieldset>
      <legend>Lernbeleg für {name}</legend>
      {monate > 0 && (
        <>
          <p className="form-help">
            Mindestens {monate} Monate ohne längere Unterbrechungen. Eine Reise
            zählt nicht als Lernbeleg.
          </p>
          <label>
            Lernzeit in Monaten
            <input
              type="number"
              step={1}
              min={monate}
              value={aktuell.monate || ""}
              onChange={(e) =>
                onChange({ ...aktuell, monate: Number(e.target.value) })
              }
            />
          </label>
        </>
      )}
      <label>
        Begründung und Nachweis der Lernbedingungen
        <textarea
          value={aktuell.begruendung}
          rows={2}
          onChange={(e) =>
            onChange({ ...aktuell, begruendung: e.target.value })
          }
        />
      </label>
      <label className="check-field">
        <input
          type="checkbox"
          checked={
            aktuell.anerkannt &&
            !aktuell.reisebeleg &&
            !aktuell.laengere_unterbrechungen
          }
          onChange={(e) =>
            onChange({
              ...aktuell,
              monate: monate > 0 ? aktuell.monate : 0,
              anerkannt: e.target.checked,
              reisebeleg: false,
              laengere_unterbrechungen: false,
            })
          }
        />
        {monate > 0
          ? "Die Spielleitung hat die genannten Lernbedingungen und die Lernzeit ohne längere Unterbrechungen anerkannt."
          : "Die Spielleitung hat die genannten Lernbedingungen anerkannt."}
      </label>
    </fieldset>
  );
}

export function Kaufangebote({
  titel,
  angebote,
  entwurf,
  onChange,
  renderSource,
}: {
  titel: string;
  angebote: (WizardMerkmalskenntnisDto | WizardMagischeSonderfertigkeitDto)[];
  entwurf?: WizardMerkmalswahlDto;
  onChange: (neu: WizardMerkmalswahlDto) => void;
  renderSource: (q: Quellenreferenz) => ReactNode;
}) {
  if (!angebote.length) return null;
  const daten: WizardMerkmalswahlDto = entwurf ?? { wahlen: {}, freigaben: [] };
  const kaeufe = daten.merkmalskenntnisse ?? {};
  return (
    <fieldset className="sf-angebote">
      <legend>
        {titel} ({angebote.length})
      </legend>
      <p className="form-help">
        Die Ausbildung gewährt einen Rabatt. Der Kauf mit GP oder Start-AP ist
        freiwillig.
      </p>
      {angebote.map((eintrag) => {
        const { option, gp, ap, gewaehlt } = eintrag;
        const { id } = option;
        const magie = "hinweis" in eintrag ? eintrag : null;
        const gesperrt = !!magie?.sperrgrund || gp === null || ap === null;
        const aktuell = id in kaeufe ? kaeufe[id] : gewaehlt;
        return (
          <div className="freie-wahl" key={id} data-gewaehlt={!!aktuell}>
            <label className="sf-kauf">
              <span>
                {option.anzeig_name}
                {gp !== null && ap !== null && (
                  <small>
                    {gp} GP oder {ap} Start-AP
                  </small>
                )}
              </span>
              <select
                aria-label={option.anzeig_name}
                disabled={gesperrt && !gewaehlt}
                value={aktuell ?? ""}
                onChange={(e) => {
                  const { value } = e.target;
                  const auswahl =
                    value === "gp" || value === "ap" ? value : null;
                  const neu = { ...kaeufe };
                  if (auswahl === gewaehlt) delete neu[id];
                  else neu[id] = auswahl;
                  const lernbelege = { ...daten.lernbelege };
                  if (!auswahl) delete lernbelege[id];
                  onChange({ ...daten, merkmalskenntnisse: neu, lernbelege });
                }}
              >
                <option value="">Nicht kaufen</option>
                {!gesperrt && (
                  <>
                    <option value="gp">Für {gp} GP kaufen</option>
                    <option value="ap">Für {ap} Start-AP kaufen</option>
                  </>
                )}
                {gesperrt && gewaehlt && (
                  <option value={gewaehlt}>
                    Kauf mit {gewaehlt === "gp" ? "GP" : "Start-AP"} derzeit
                    unwirksam
                  </option>
                )}
              </select>
            </label>
            {gesperrt && (
              <p className="form-help">
                {magie?.sperrgrund || "Voraussetzungen fehlen."}
                {gewaehlt && " Kauf abwählen oder Voraussetzungen korrigieren."}
              </p>
            )}
            {magie &&
              !magie.voraussetzungen_erfuellt &&
              !gesperrt &&
              !magie.lernmonate && (
                <p className="form-help">
                  Die Sonderfertigkeit kann gekauft werden. Sie kostet Punkte
                  und ruht, bis alle Voraussetzungen erfüllt sind.
                </p>
              )}
            <details open={!!aktuell && magie?.lernmonate != null}>
              <summary aria-label={`Hinweise zu ${option.anzeig_name}`}>
                {magie ? "Voraussetzungen und Quelle" : "Quelle"}
              </summary>
              {magie && <p className="form-help">{magie.hinweis}</p>}
              {renderSource(option.quelle)}
            </details>
            {!!aktuell && magie?.lernmonate != null && !gesperrt && (
              <Lernbeleg
                name={option.anzeig_name}
                monate={magie.lernmonate}
                beleg={daten.lernbelege?.[id] ?? magie.lernbeleg}
                onChange={(beleg) =>
                  onChange({
                    ...daten,
                    lernbelege: { ...daten.lernbelege, [id]: beleg },
                  })
                }
              />
            )}
          </div>
        );
      })}
    </fieldset>
  );
}
