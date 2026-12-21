import type { ReactNode } from "react";
import type {
  Merkmalsauspraegung,
  Quellenreferenz,
  WizardFreiesMerkmalDto,
  WizardMerkmalsangebotDto,
  WizardMerkmalswahlDto,
} from "@heldenprogramm/contracts";
import { Kaufangebote } from "./Kaufangebote";
import { Spielleiterfreigaben } from "./PaketwahlForm";

function startwert(feld: WizardFreiesMerkmalDto): Merkmalsauspraegung {
  if (feld.eingabe === "binaer") return { art: "boolean", wert: true };
  if (feld.eingabe === "stufen") return { art: "stufe", wert: 1 };
  if (feld.eingabe === "punkte") return { art: "integer", wert: 1 };
  return { art: "spezialisierung", wert: "" };
}

export function FreieMerkmale({
  angebot,
  entwurf,
  onChange,
  renderSource,
}: {
  angebot: WizardMerkmalsangebotDto;
  entwurf?: WizardMerkmalswahlDto;
  onChange: (wahl: WizardMerkmalswahlDto) => void;
  renderSource: (q: Quellenreferenz) => ReactNode;
}) {
  const wahlen = entwurf?.wahlen ?? {};
  const kenntnisse = angebot.merkmalskenntnisse ?? [];
  const weitere = angebot.magische_sonderfertigkeiten ?? [];
  const kaufdaten = { entwurf, onChange, renderSource };
  if (!angebot.frei?.length && !kenntnisse.length && !weitere.length)
    return null;
  return (
    <section
      className="wide-field freie-merkmale"
      aria-label="Weitere Vor- und Nachteile und Sonderfertigkeiten"
    >
      <Kaufangebote
        titel="Verbilligte Merkmalskenntnisse"
        angebote={kenntnisse}
        {...kaufdaten}
      />
      <Kaufangebote
        titel="Verbilligte Sonderfertigkeiten"
        angebote={weitere}
        {...kaufdaten}
      />
      {[false, true].map((nachteil) => {
        const liste =
          angebot.frei?.filter((f) => f.nachteil === nachteil) ?? [];
        if (!liste.length) return null;
        return (
          <details
            key={String(nachteil)}
            open={liste.some((f) => f.gewaehlt !== null)}
          >
            <summary>
              {nachteil ? "Weitere Nachteile" : "Weitere Vorteile"} (
              {liste.length})
            </summary>
            {liste.map((f) => {
              const { id, anzeig_name: name } = f.option;
              const wert = id in wahlen ? wahlen[id] : f.gewaehlt;
              const setzen = (neu: Merkmalsauspraegung | null) => {
                const geaendert = { ...wahlen, [id]: neu };
                if (
                  neu?.art === f.gewaehlt?.art &&
                  neu?.wert === f.gewaehlt?.wert
                )
                  delete geaendert[id];
                onChange({ ...entwurf, wahlen: geaendert, freigaben: [] });
              };
              const ausgewaehlt =
                wert?.art === "spezialisierung"
                  ? wert.wert.split("\n").filter(Boolean)
                  : [];
              const handwerk = id === "meisterhandwerk";
              const optionen = handwerk ? (f.talente ?? []) : f.zauber;
              const auswahl = optionen.map((z) => z.id);
              const ziele = [
                ...auswahl,
                ...ausgewaehlt.filter((z) => !auswahl.includes(z)),
              ];
              return (
                <div key={id} className="freie-wahl">
                  <label className="check-field">
                    <input
                      type="checkbox"
                      checked={!!wert}
                      onChange={(e) =>
                        setzen(e.target.checked ? startwert(f) : null)
                      }
                    />
                    {name}
                    {wert && !(id in wahlen) && f.gp != null && (
                      <span> ({f.gp} GP)</span>
                    )}
                  </label>
                  {wert && (
                    <>
                      <p className="form-help">{f.regel}</p>
                      {f.eingabehilfe && (
                        <p className="form-help">{f.eingabehilfe}</p>
                      )}
                      {(wert.art === "integer" || wert.art === "stufe") && (
                        <label>
                          {wert.art === "integer" ? "Punkte" : "Stufe"} für{" "}
                          {name}
                          <input
                            type="number"
                            step={1}
                            min={1}
                            value={wert.wert || ""}
                            onChange={(e) =>
                              setzen({
                                art: wert.art,
                                wert: Number(e.target.value),
                              })
                            }
                          />
                        </label>
                      )}
                      {wert.art === "spezialisierung" &&
                        (f.spezialisierungen?.length ? (
                          <label>
                            Auswahl für {name}
                            <select
                              value={wert.wert}
                              onChange={(e) =>
                                setzen({
                                  art: "spezialisierung",
                                  wert: e.currentTarget.value,
                                })
                              }
                            >
                              <option value="">Bitte wählen</option>
                              {f.spezialisierungen.map((s) => (
                                <option key={s} value={s}>
                                  {s}
                                </option>
                              ))}
                            </select>
                          </label>
                        ) : id === "thesisgebunden" || handwerk ? (
                          <fieldset>
                            <legend>
                              {handwerk
                                ? "Talente für Meisterhandwerk"
                                : "Startzauber"}
                            </legend>
                            {!ziele.length && (
                              <p className="form-help">
                                {handwerk
                                  ? "Bitte eine passende Ausbildung wählen."
                                  : "Zuerst eine Ausbildung mit Startzaubern wählen."}
                              </p>
                            )}
                            {ziele.map((z) => (
                              <label key={z} className="check-field">
                                <input
                                  type="checkbox"
                                  checked={ausgewaehlt.includes(z)}
                                  onChange={(e) =>
                                    setzen({
                                      art: "spezialisierung",
                                      wert: (e.target.checked
                                        ? [...ausgewaehlt, z]
                                        : ausgewaehlt.filter((a) => a !== z)
                                      ).join("\n"),
                                    })
                                  }
                                />
                                {optionen.find((o) => o.id === z)
                                  ?.anzeig_name ??
                                  z + " (nicht mehr verfügbar)"}
                              </label>
                            ))}
                          </fieldset>
                        ) : (
                          <label>
                            Angaben für {name}
                            <textarea
                              rows={2}
                              value={wert.wert}
                              onChange={(e) =>
                                setzen({
                                  art: "spezialisierung",
                                  wert: e.target.value,
                                })
                              }
                            />
                          </label>
                        ))}
                      {renderSource(f.option.quelle)}
                    </>
                  )}
                </div>
              );
            })}
          </details>
        );
      })}
      {Object.keys(wahlen).length ? (
        <p className="form-help">
          Änderungen übernehmen, um Kosten und erforderliche Freigaben zu
          prüfen.
        </p>
      ) : (
        <Spielleiterfreigaben
          anlaesse={angebot.freigaben}
          freigaben={entwurf?.freigaben ?? []}
          onChange={(freigaben) => onChange({ ...entwurf, wahlen, freigaben })}
        />
      )}
    </section>
  );
}
