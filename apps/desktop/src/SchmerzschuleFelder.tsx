import type {
  Schmerzschule,
  Schmerzschulwahl,
  WizardAusbildungszeitDto,
} from "@heldenprogramm/contracts";
import { Schulfrage, Schulstichtag } from "./Schulfragen";
import { schulbezeichnung } from "./zauberAnzeige";

const offen: Schmerzschulwahl = {
  weg: null,
  nach_eroeffnung: null,
  lehrmeister: null,
  kult_aufgeschlossen: null,
  skrupellos: null,
  gruppe_geeignet: null,
};

const fragen = [
  [
    "kult_aufgeschlossen",
    "War die Figur während der Ausbildung dem Belkelel-Kult gegenüber zumindest aufgeschlossen?",
  ],
  ["skrupellos", "War die Figur während der Ausbildung äußerst skrupellos?"],
  ["gruppe_geeignet", "Ist die Figur für die vorgesehene Gruppe geeignet?"],
] as const;

export function SchmerzschuleFelder({
  ausbildung,
  schule,
  abschluss,
  wahl = offen,
  onChange,
}: {
  ausbildung: WizardAusbildungszeitDto;
  schule: Schmerzschule;
  abschluss: number | null;
  wahl?: Schmerzschulwahl;
  onChange: (neu: Schmerzschulwahl) => void;
}) {
  const { ab_bf, schliessung_bf } = ausbildung.regel;
  const bezeichnung = schulbezeichnung(ausbildung);
  const setzen = (teil: Partial<Schmerzschulwahl>) =>
    onChange({ ...wahl, ...teil });
  return (
    <>
      {ab_bf != null && abschluss === ab_bf && (
        <Schulstichtag
          jahr={ab_bf}
          ereignis="Eröffnung"
          wert={wahl.nach_eroeffnung}
          onChange={(nach_eroeffnung) => setzen({ nach_eroeffnung })}
        />
      )}
      <fieldset>
        <legend>Abschlussweg</legend>
        <label>
          Wie hat die Figur ihre Ausbildung abgeschlossen?
          <select
            value={wahl.weg ?? ""}
            onChange={(e) => {
              const weg = (e.target.value || null) as Schmerzschulwahl["weg"];
              setzen({
                weg,
                lehrmeister: weg === "nach-flucht" ? wahl.lehrmeister : null,
              });
            }}
          >
            <option value="">Noch offen</option>
            <option value="private-vorbildung">
              Private Vorbildung vor der Aufnahme
            </option>
            <option value="nach-flucht">
              Bei der Flucht fast fertig, Abschluss beim eigenen Lehrmeister
            </option>
          </select>
        </label>
        <p>
          Vor der Schließung {schliessung_bf} BF war private Vorbildung nötig.
          Für einen späteren Abschluss gib den Lehrmeister an, der die Figur
          nach der Flucht zu Ende ausgebildet hat.
        </p>
        {wahl.weg === "nach-flucht" && (
          <>
            {schule.ordnung && <p>{schule.ordnung.fluchthinweis}</p>}
            <label>
              Ausbildender Lehrmeister nach der Flucht
              <input
                type="text"
                value={wahl.lehrmeister ?? ""}
                onChange={(e) =>
                  setzen({ lehrmeister: e.target.value || null })
                }
              />
            </label>
          </>
        )}
      </fieldset>
      <fieldset>
        <legend>Haltung und Gruppeneignung</legend>
        <p>
          Die Ausbildung führt nicht automatisch zu einem Pakt. Die Gruppe und
          das Abenteuer müssen für eine Figur außerhalb des Einflussbereichs der
          zwölfgöttlichen Kirchen geeignet sein.
        </p>
        <p>
          {bezeichnung(schule.gesuchter_nachteil)} · {schule.gebiet}
        </p>
        {fragen.map(([feld, frage]) => (
          <Schulfrage
            key={feld}
            frage={frage}
            wert={wahl[feld]}
            onChange={(antwort) => setzen({ [feld]: antwort })}
          />
        ))}
      </fieldset>
    </>
  );
}
