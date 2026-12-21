import { useId } from "react";
import type {
  Besatzungshaltung,
  Heldenentwurf,
  Wandelschule,
  Wandelschulwahl,
  WizardAusbildungszeitDto,
} from "@heldenprogramm/contracts";
import { schulbezeichnung, spaltenname } from "./zauberAnzeige";
import { Schulfrage } from "./Schulfragen";

const offen: Wandelschulwahl = {
  besatzung: null,
  rastullahglaeubig: null,
  rur_und_gror_feindlich: null,
  nachteil: null,
  tierarten: ["", "", ""],
  unterricht_beim_leiter: false,
};

const glaubensfragen = [
  ["rastullahglaeubig", "Glaubt die Figur an Rastullah?"],
  [
    "rur_und_gror_feindlich",
    "Ist sie dem Rur-und-Gror-Glauben feindlich gesinnt?",
  ],
] as const;

export function WandelschuleFelder({
  ausbildung,
  schule,
  wahl = offen,
  zauber,
  onChange,
}: {
  ausbildung: WizardAusbildungszeitDto;
  schule: Wandelschule;
  wahl?: Wandelschulwahl;
  zauber: Heldenentwurf["zauber"];
  onChange: (neu: Wandelschulwahl) => void;
}) {
  const liste = useId();
  const bezeichnung = schulbezeichnung(ausbildung);
  const setzen = (teil: Partial<Wandelschulwahl>) =>
    onChange({ ...wahl, ...teil });
  const aendereTierart = (i: number, name: string) => {
    const tierarten: Wandelschulwahl["tierarten"] = [...wahl.tierarten];
    tierarten[i] = name;
    setzen({ tierarten });
  };
  return (
    <>
      <fieldset className="wandelschule">
        <legend>Haltung und Glaube</legend>
        <label>
          Haltung zur mittelreichischen Besatzung
          <select
            value={wahl.besatzung ?? ""}
            onChange={(e) =>
              setzen({
                besatzung: (e.target.value || null) as Besatzungshaltung | null,
              })
            }
          >
            <option value="">Noch offen</option>
            <option value="neutral">Neutral</option>
            <option value="abgelehnt">Ablehnung der Besatzung</option>
            <option value="reichsfeindlich">
              Feindselig gegenüber dem Mittelreich
            </option>
          </select>
        </label>
        {glaubensfragen.map(([feld, frage]) => (
          <Schulfrage
            key={feld}
            frage={frage}
            wert={wahl[feld]}
            onChange={(antwort) => setzen({ [feld]: antwort })}
          />
        ))}
      </fieldset>
      <fieldset>
        <legend>Enthaltener Nachteil</legend>
        {schule.nachteile.map(
          ({ merkmal, wert, bezug }) =>
            merkmal.status === "aufgeloest" && (
              <label key={merkmal.id} className="checkbox-label">
                <input
                  type="radio"
                  name={liste + "-nachteil"}
                  checked={wahl.nachteil === merkmal.id}
                  onChange={() => setzen({ nachteil: merkmal.id })}
                />
                {bezeichnung(merkmal)} {wert} · {bezug}
              </label>
            ),
        )}
      </fieldset>
      <fieldset>
        <legend>
          Drei Tiergestalten für {bezeichnung(schule.grundzauber)}
        </legend>
        <p>
          Wähle drei verschiedene Arten aus oder trage sie ein. Bei anderen
          Arten prüft die Spielleitung die Größe von Ratte bis Pferd und gibt
          die Wahl frei.
        </p>
        {schule.ordnung && (
          <p>
            Verbotene Tiergestalten an dieser Schule sind{" "}
            {schule.ordnung.verbotene_tierarten.join(", ")}.
          </p>
        )}
        <datalist id={liste}>
          {schule.tierarten.map((art) => (
            <option key={art} value={art} />
          ))}
        </datalist>
        <div className="tiergestalten">
          {schule.formen.map((form, i) => {
            if (form.status !== "aufgeloest") return null;
            const z = zauber?.[form.id];
            const gebunden = ausbildung.gebundene_tierformen?.includes(form.id);
            return (
              <div key={form.id}>
                <label>
                  Tiergestalt {i + 1}
                  <input
                    type="text"
                    list={liste}
                    autoComplete="off"
                    value={wahl.tierarten[i]}
                    disabled={gebunden}
                    onChange={(e) => aendereTierart(i, e.target.value)}
                  />
                </label>
                {z && (
                  <small>
                    {z.hauszauber && "Hauszauber · "}ZfW{" "}
                    {z.startwert_aus_paketen} · Spalte{" "}
                    {spaltenname(z.effektive_steigerungsspalte)}
                  </small>
                )}
              </div>
            );
          })}
        </div>
        {!!ausbildung.gebundene_tierformen?.length && (
          <p>
            Tiergestalten mit eigenen Steigerungen oder Begabungen sind an die
            gewählte Art und Schule gebunden.
          </p>
        )}
      </fieldset>
      {schule.besondere_lehre.length > 0 && (
        <p>
          Für {schule.besondere_lehre.map(bezeichnung).join(" und ")} braucht
          die Figur MU {schule.mu_minimum}, IN {schule.in_minimum} und eine
          feindselige Haltung gegenüber dem Mittelreich.
        </p>
      )}
      {schule.ordnung && <p>{schule.ordnung.unterricht_hinweis}</p>}
      {schule.leiterzauber.length > 0 && (
        <label className="checkbox-label">
          <input
            type="checkbox"
            checked={wahl.unterricht_beim_leiter}
            onChange={(e) =>
              setzen({ unterricht_beim_leiter: e.target.checked })
            }
          />
          Der Unterricht beim früheren Schulleiter ist nachgewiesen. Das
          ermöglicht {schule.leiterzauber.map(bezeichnung).join(" und ")} in der
          Repräsentation {bezeichnung(schule.leiterrepraesentation)}.
        </label>
      )}
    </>
  );
}
