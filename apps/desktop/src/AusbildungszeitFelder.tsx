import type {
  Ausbildungszeit,
  Heldenentwurf,
  WizardAusbildungszeitDto,
  WizardLehrzauberDto,
} from "@heldenprogramm/contracts";
import { NamenswahlFelder } from "./Namenswahl";
import { WandelschuleFelder } from "./WandelschuleFelder";
import { SchmerzschuleFelder } from "./SchmerzschuleFelder";
import { KonzilslehreFelder } from "./KonzilslehreFelder";
import { Schulstichtag } from "./Schulfragen";
import { lehrdetails, schulbezeichnung } from "./zauberAnzeige";

function lehrgruppen(
  zauber: WizardLehrzauberDto[],
  ausbildung: WizardAusbildungszeitDto,
  einzelwahl: ReadonlySet<string>,
) {
  const { regel } = ausbildung;
  const besonders = new Set(
    (
      regel.regulaere_lehre ??
      regel.gemeinsame_lehre ??
      regel.elementarschule ??
      regel.konzil
    )?.weitere_zauber.flatMap((r) => (r.status === "aufgeloest" ? [r.id] : [])),
  );
  for (const z of regel.regulaere_lehre?.lehrplanerweiterung?.zauber ?? []) {
    if (z.status === "aufgeloest") besonders.add(z.id);
  }
  const bord = new Set(
    regel.regulaere_lehre?.bordunterricht?.bordzauber.flatMap((r) =>
      r.status === "aufgeloest" ? [r.id] : [],
    ),
  );
  const druidisch = new Set(
    regel.konzil?.druidische_zauber.flatMap((r) =>
      r.status === "aufgeloest" ? [r.id] : [],
    ),
  );
  const selten = new Set(
    regel.regulaere_lehre?.lehrfreigabe?.seltene_zauber.flatMap((r) =>
      r.status === "aufgeloest" ? [r.id] : [],
    ),
  );
  const gaeste = new Set(
    regel.regulaere_lehre?.gastunterricht?.zauber.flatMap((r) =>
      r.status === "aufgeloest" ? [r.id] : [],
    ),
  );
  const bedingt = new Set(
    regel.regulaere_lehre?.aufnahme?.bedingte_zauber.flatMap((r) =>
      r.status === "aufgeloest" ? [r.id] : [],
    ),
  );
  const fremd = new Set(
    regel.regulaere_lehre?.fremdunterricht?.flatMap((g) =>
      g.zauber.flatMap((r) => (r.status === "aufgeloest" ? [r.id] : [])),
    ),
  );
  const alt = regel.regulaere_lehre?.frueherer_unterricht;
  if (alt) {
    const name = schulbezeichnung(ausbildung)(alt.repraesentation);
    for (const z of zauber) {
      if (z.repraesentation === name) fremd.add(z.id);
    }
  }
  const selbst = (z: WizardLehrzauberDto) =>
    regel.regulaere_lehre?.selbststudium && z.selbststudium;
  const weitere = zauber.filter(
    (z) =>
      !z.freigabe &&
      !druidisch.has(z.id) &&
      !bord.has(z.id) &&
      !fremd.has(z.id) &&
      !selbst(z),
  );
  const gruppen: [string, WizardLehrzauberDto[]][] = [
    [
      "Zusätzliche Formeln des Schulschiffs",
      zauber.filter((z) => !z.freigabe && bord.has(z.id)),
    ],
    [
      "Unterricht in fremder Repräsentation",
      zauber.filter(
        (z) => !z.freigabe && fremd.has(z.id) && !einzelwahl.has(z.id),
      ),
    ],
    [
      "Fremdunterricht · höchstens eine Formel",
      zauber.filter((z) => !z.freigabe && einzelwahl.has(z.id)),
    ],
    ["Nur im Selbststudium", zauber.filter((z) => !z.freigabe && selbst(z))],
    [
      "Unterricht in fremder Repräsentation mit Zustimmung",
      zauber.filter((z) => z.freigabe && fremd.has(z.id)),
    ],
    [
      "Druidische Formeln des Konzils",
      zauber.filter((z) => !z.freigabe && druidisch.has(z.id)),
    ],
    [
      regel.konzil
        ? "Weitere Formeln des Konzils"
        : regel.elementarschule
          ? "Besonderes Lehrangebot nach dem Umsturz"
          : regel.regulaere_lehre
            ? "Erweiterter Lehrplan der Akademie"
            : "Gemeinsame Lehre beider Zweige",
      weitere.filter((z) => besonders.has(z.id)),
    ],
    ["Frei zugängliche Formeln", weitere.filter((z) => !besonders.has(z.id))],
    [
      "Besondere Unterrichtsbedingungen",
      zauber.filter((z) => z.freigabe && bedingt.has(z.id)),
    ],
    [
      "Seltene Formeln mit Zustimmung der Spielleitung",
      zauber.filter((z) => z.freigabe && selten.has(z.id)),
    ],
    [
      "Gastunterricht mit Zustimmung der Spielleitung",
      zauber.filter((z) => z.freigabe && gaeste.has(z.id)),
    ],
    [
      "Mit Zustimmung der Spielleitung",
      zauber.filter(
        (z) =>
          z.freigabe &&
          !bedingt.has(z.id) &&
          !gaeste.has(z.id) &&
          !selten.has(z.id) &&
          !fremd.has(z.id),
      ),
    ],
  ];
  return gruppen.map(
    ([label, angebote]) =>
      angebote.length > 0 && (
        <optgroup key={label} label={label}>
          {angebote.map((z) => (
            <option value={z.id} key={z.id}>
              {z.anzeig_name} · {lehrdetails(z)}
            </option>
          ))}
        </optgroup>
      ),
  );
}

export function AusbildungszeitFelder({
  tierformGewaehlt,
  ausbildung,
  vorschauAktuell,
  zeit,
  zauber,
  onChange,
}: {
  ausbildung: WizardAusbildungszeitDto;
  tierformGewaehlt: boolean;
  vorschauAktuell: boolean;
  zeit: Ausbildungszeit | null;
  zauber: Heldenentwurf["zauber"];
  onChange: (neu: Ausbildungszeit | null) => void;
}) {
  const { regel, profil } = ausbildung;
  const schliessungsjahr =
    regel.schliessung_bf == null ? null : `${regel.schliessung_bf} BF`;
  const bord = regel.regulaere_lehre?.bordunterricht;
  const frueher = regel.regulaere_lehre?.frueherer_unterricht;
  const daten: Ausbildungszeit = zeit ?? {
    profil,
    abschluss_bf: null,
    spielbeginn_bf: null,
    vor_schliessung: null,
    zusatzzauber: [],
  };
  const { zusatzzauber } = daten;
  const ordnung = regel.regulaere_lehre?.aufnahme;
  const wechsel = regel.regulaere_lehre?.gildenwechsel;
  const aufnahme = daten.aufnahme ?? { bekenntnis: null, zusatzbindung: false };
  const stichtag =
    wechsel &&
    (daten.abschluss_bf === wechsel.austritt_bf
      ? wechsel.austritt
      : daten.abschluss_bf === wechsel.beitritt_bf
        ? wechsel.beitritt
        : undefined);
  const zusatzform = regel.regulaere_lehre?.lehrfreigabe?.tiergestalt;
  const formId =
    zusatzform?.zauber.status === "aufgeloest"
      ? zusatzform.zauber.id
      : undefined;
  const form =
    (tierformGewaehlt ? regel.regulaere_lehre?.tiergestalt : undefined) ??
    ordnung?.tiergestalt ??
    (formId && zusatzzauber.includes(formId) ? zusatzform : undefined);
  const gebunden =
    form?.zauber.status === "aufgeloest" &&
    ausbildung.gebundene_tierformen?.includes(form.zauber.id);
  const einzelwahl = new Set(
    regel.regulaere_lehre?.fremdzauber_einzelwahl?.flatMap((r) =>
      r.status === "aufgeloest" ? [r.id] : [],
    ),
  );
  const belegt = zusatzzauber.some((id) => einzelwahl.has(id));
  const offene = ausbildung.lehrzauber.filter(
    (z) => !zusatzzauber.includes(z.id) && !(belegt && einzelwahl.has(z.id)),
  );
  const beimLeiter = (z: WizardLehrzauberDto) =>
    regel.wandelschule?.leiterzauber.some(
      (r) => r.status === "aufgeloest" && z.id === r.id,
    );
  const regulaer = offene.filter((z) => !beimLeiter(z));
  const aktivieren = (id: string) => {
    if (id) onChange({ ...daten, zusatzzauber: [...zusatzzauber, id] });
  };
  function jahr(feld: "abschluss_bf" | "spielbeginn_bf", wert: string) {
    const n = wert === "" ? null : Number(wert);
    if (n !== null && (!Number.isInteger(n) || n < 0 || n > 65535)) return;
    const neu = { ...daten, [feld]: n };
    if (neu.aufnahme && neu.abschluss_bf !== daten.abschluss_bf) {
      neu.aufnahme = { ...neu.aufnahme };
      delete neu.aufnahme.ab_stichtag;
    }
    if (neu.abschluss_bf !== regel.schliessung_bf) neu.vor_schliessung = null;
    if (
      neu.schmerzschule &&
      (neu.abschluss_bf == null || neu.abschluss_bf !== regel.ab_bf)
    ) {
      neu.schmerzschule = { ...neu.schmerzschule, nach_eroeffnung: null };
    }
    onChange(
      neu.abschluss_bf === null &&
        neu.spielbeginn_bf === null &&
        !zusatzzauber.length &&
        !neu.aufnahme &&
        !neu.wandelschule &&
        !neu.schmerzschule
        ? null
        : neu,
    );
  }
  const abschlussfeld = (
    <label>
      Ausbildungsabschluss (BF)
      <input
        type="number"
        min={regel.ab_bf ?? 1}
        max={65535}
        value={daten.abschluss_bf ?? ""}
        onChange={(e) => jahr("abschluss_bf", e.target.value)}
      />
    </label>
  );
  const spielfeld = (
    <>
      <label>
        Abenteuerbeginn (BF)
        <input
          type="number"
          min={1}
          max={65535}
          value={daten.spielbeginn_bf ?? ""}
          onChange={(e) => jahr("spielbeginn_bf", e.target.value)}
        />
      </label>
      <p>
        Das Abenteuer kann später beginnen. Die Jahre seit dem Abschluss zählen
        zum Startalter.
      </p>
    </>
  );
  return (
    <fieldset className="ausbildungszeit">
      <legend>
        {bord
          ? "Ausbildung an Bord"
          : regel.regulaere_lehre
            ? "Lehrangebot der Akademie"
            : regel.konzil
              ? "Ausbildung am Konzil"
              : "Historische Ausbildung"}
      </legend>
      {regel.regulaere_lehre && !bord ? (
        <>
          <p>{regel.hinweis}</p>
          {regel.ab_bf != null && (
            <>
              <p>Der belegte Ausbildungszeitraum beginnt {regel.ab_bf} BF.</p>
              {abschlussfeld}
              {spielfeld}
            </>
          )}
          {regel.regulaere_lehre.namenslehre && (
            <NamenswahlFelder
              lehre={regel.regulaere_lehre.namenslehre}
              wahl={aufnahme.namenswahl}
              zauber={zauber}
              onChange={(namenswahl) =>
                onChange({ ...daten, aufnahme: { ...aufnahme, namenswahl } })
              }
            />
          )}
          {regel.regulaere_lehre.ausnahmepruefung && (
            <p>{regel.regulaere_lehre.ausnahmepruefung}</p>
          )}
          {(regel.regulaere_lehre.lehrplanerweiterung ||
            frueher ||
            wechsel) && (
            <>
              <label>
                Abschlussjahr in BF (optional)
                <input
                  type="number"
                  min={frueher?.ab_bf ?? 1}
                  max={65535}
                  value={daten.abschluss_bf ?? ""}
                  onChange={(e) => jahr("abschluss_bf", e.currentTarget.value)}
                />
              </label>
              {wechsel && (
                <p>
                  Bis zum Austritt ({wechsel.austritt}, {wechsel.austritt_bf}{" "}
                  BF) gehört die Schule zur Gilde „{wechsel.bisher}“. Danach ist
                  sie bis zur Aufnahme ({wechsel.beitritt},{" "}
                  {wechsel.beitritt_bf} BF) gildenlos. Ohne Jahr gilt „
                  {wechsel.danach}“. Ab dem Austritt gilt das neue Gelöbnis.{" "}
                  {wechsel.neues_geloebnis}
                </p>
              )}
              {stichtag && (
                <label>
                  Zeitpunkt des Abschlusses ({stichtag})
                  <select
                    value={
                      aufnahme.ab_stichtag == null
                        ? ""
                        : String(aufnahme.ab_stichtag)
                    }
                    onChange={(e) => {
                      const neu = { ...aufnahme };
                      if (!e.currentTarget.value) delete neu.ab_stichtag;
                      else neu.ab_stichtag = e.currentTarget.value === "true";
                      onChange({ ...daten, aufnahme: neu });
                    }}
                  >
                    <option value="">Bitte wählen</option>
                    <option value="false">Vor dem Stichtag</option>
                    <option value="true">Ab dem Stichtag</option>
                  </select>
                </label>
              )}
              {frueher && (
                <p>
                  Bei einem Abschluss von {frueher.ab_bf} bis einschließlich{" "}
                  {frueher.bis_bf} BF lernen Sie{" "}
                  {frueher.zauber.map(schulbezeichnung(ausbildung)).join(", ")}{" "}
                  in der früheren Repräsentation (
                  {schulbezeichnung(ausbildung)(frueher.repraesentation)}). Ohne
                  Jahr gilt der heutige Lehrplan. Wählen Sie vor dem Wechsel
                  betroffene Zusatzzauber und Steigerungen ab.
                </p>
              )}
              {regel.regulaere_lehre.lehrplanerweiterung && (
                <p>
                  Ab dem Abschlussjahr{" "}
                  {regel.regulaere_lehre.lehrplanerweiterung.ab_bf} BF erweitert
                  sich das Angebot um{" "}
                  {regel.regulaere_lehre.lehrplanerweiterung.zauber
                    .map(schulbezeichnung(ausbildung))
                    .join(", ")}
                  . Übernehmen Sie das Jahr, um das Angebot zu aktualisieren.
                  Ohne Jahr gilt der ursprüngliche Lehrplan.
                </p>
              )}
            </>
          )}
          {regel.regulaere_lehre.verpflichtungswahl && (
            <label>
              Wem ist die Figur verpflichtet?
              <select
                value={aufnahme.verpflichtung ?? ""}
                onChange={(e) => {
                  const neu = { ...aufnahme };
                  if (e.currentTarget.value)
                    neu.verpflichtung = e.currentTarget.value;
                  else delete neu.verpflichtung;
                  onChange({ ...daten, aufnahme: neu });
                }}
              >
                <option value="">Bitte wählen</option>
                {regel.regulaere_lehre.verpflichtungswahl.map((name) => (
                  <option key={name} value={name}>
                    {name}
                  </option>
                ))}
              </select>
            </label>
          )}
          {regel.regulaere_lehre.gegenueber && (
            <p>Verpflichtungen gegenüber {regel.regulaere_lehre.gegenueber}</p>
          )}
          {regel.regulaere_lehre.gastunterricht && (
            <p>{regel.regulaere_lehre.gastunterricht.bedingung}</p>
          )}
          {regel.regulaere_lehre.lehrfreigabe && (
            <p>{regel.regulaere_lehre.lehrfreigabe.bedingung}</p>
          )}
          {regel.regulaere_lehre.kodex && (
            <p>
              <strong>Grundsätze der Schule</strong>{" "}
              {regel.regulaere_lehre.kodex.prinzipien}
            </p>
          )}
          {regel.regulaere_lehre.erschwerte_zauber && (
            <p>
              Aktivieren und Steigern kosten bei der Erschaffung eine Spalte
              mehr für{" "}
              {regel.regulaere_lehre.erschwerte_zauber
                .map(schulbezeichnung(ausbildung))
                .join(", ")}
              . Die angezeigten AP enthalten den Zuschlag.
            </p>
          )}
          {regel.regulaere_lehre.lernerschwernis && (
            <p>
              Für die betroffenen Formeln gilt bei der Erschaffung eine Spalte
              mehr. Der Zuschlag zählt pro Formel nur einmal und ist in den
              angezeigten Lernspalten und AP-Kosten bereits enthalten.
            </p>
          )}
          {ordnung && (
            <fieldset>
              <legend>
                {ordnung.zusatzbindung
                  ? "Aufnahme und Verpflichtungen"
                  : "Aufnahme"}
              </legend>
              <label>
                {ordnung.aufnahmefrage ??
                  `Bekennt sich die Figur zum ${ordnung.bekenntnis}?`}
                <select
                  value={
                    aufnahme.bekenntnis == null
                      ? ""
                      : String(aufnahme.bekenntnis)
                  }
                  onChange={(e) => {
                    const wert = e.currentTarget.value;
                    onChange({
                      ...daten,
                      aufnahme: {
                        ...aufnahme,
                        bekenntnis: wert === "" ? null : wert === "true",
                      },
                    });
                  }}
                >
                  <option value="">Bitte wählen</option>
                  <option value="true">Ja</option>
                  <option value="false">Nein</option>
                </select>
              </label>
              {ordnung.zusatzbindung && (
                <label>
                  <input
                    type="checkbox"
                    checked={aufnahme.zusatzbindung}
                    onChange={(e) =>
                      onChange({
                        ...daten,
                        aufnahme: {
                          ...aufnahme,
                          zusatzbindung: e.currentTarget.checked,
                        },
                      })
                    }
                  />
                  Zusätzliche Verpflichtung gegenüber {ordnung.zusatzbindung}
                </label>
              )}
            </fieldset>
          )}
          {form && (
            <>
              <label>
                Tierart für {schulbezeichnung(ausbildung)(form.zauber)}
                <input
                  type="text"
                  list="tierarten-aufnahme"
                  maxLength={48}
                  value={aufnahme.tierart ?? ""}
                  disabled={gebunden}
                  onChange={(e) =>
                    onChange({
                      ...daten,
                      aufnahme: {
                        ...aufnahme,
                        tierart: e.currentTarget.value,
                      },
                    })
                  }
                />
              </label>
              <datalist id="tierarten-aufnahme">
                {form.tierarten.map((art) => (
                  <option key={art} value={art} />
                ))}
              </datalist>
              <p>
                {gebunden
                  ? "Die Tierart ist durch eine Steigerung oder Begabung gebunden."
                  : "Wähle eine Tierart von Ratten- bis Pferdegröße. Für andere als die vorgeschlagenen Arten ist eine Bestätigung der Spielleitung nötig."}
              </p>
            </>
          )}
        </>
      ) : regel.konzil ? (
        <KonzilslehreFelder
          konzil={regel.konzil}
          ausbildung={ausbildung}
          daten={daten}
          onChange={onChange}
        />
      ) : (
        <>
          {regel.schmerzschule && (
            <p>
              <strong>Eröffnung {regel.schmerzschule.eroeffnung}</strong>
            </p>
          )}
          <strong>
            {regel.ereignis}
            {schliessungsjahr &&
              !regel.ereignis.includes(schliessungsjahr) &&
              ` (${schliessungsjahr})`}
          </strong>
          {regel.ab_bf !== null &&
            !regel.schmerzschule &&
            !regel.elementarschule && (
              <p>Der belegte Ausbildungszeitraum beginnt {regel.ab_bf} BF.</p>
            )}
          <p>{regel.hinweis}</p>
          {bord && (
            <p>Verpflichtungen gegenüber {regel.regulaere_lehre?.gegenueber}</p>
          )}
          {abschlussfeld}
          {regel.schliessung_bf != null &&
            daten.abschluss_bf === regel.schliessung_bf && (
              <Schulstichtag
                jahr={regel.schliessung_bf}
                ereignis={
                  regel.elementarschule || regel.gemeinsame_lehre
                    ? "Umsturz"
                    : "Schließung"
                }
                wert={daten.vor_schliessung}
                onChange={(vor_schliessung) =>
                  onChange({ ...daten, vor_schliessung })
                }
              />
            )}
          {regel.schmerzschule && (
            <SchmerzschuleFelder
              ausbildung={ausbildung}
              schule={regel.schmerzschule}
              abschluss={daten.abschluss_bf}
              wahl={daten.schmerzschule}
              onChange={(schmerzschule) =>
                onChange({ ...daten, schmerzschule })
              }
            />
          )}
          {spielfeld}
          {regel.wandelschule && (
            <WandelschuleFelder
              ausbildung={ausbildung}
              schule={regel.wandelschule}
              wahl={daten.wandelschule}
              zauber={zauber}
              onChange={(wandelschule) => onChange({ ...daten, wandelschule })}
            />
          )}
        </>
      )}
      {regel.lehrangebot && (
        <>
          <h4>Lehrangebot der Schule</h4>
          <p>{regel.lehrangebot.hinweis}</p>
          {ordnung?.lehrbedingung && (
            <p>
              <strong>Besondere Unterrichtsbedingungen</strong>{" "}
              {ordnung.lehrbedingung}
            </p>
          )}
          {regel.elementarschule && (
            <p>
              Die angezeigten Lernspalten und AP enthalten den Zuschlag für
              Selbststudium bereits. Im Schritt „Start-AP, Fertigkeiten, Zauber
              &amp; Alter“ können Sie die Formeln steigern.
            </p>
          )}
          {!!regel.schmerzschule?.weitere_zauber.length && (
            <details>
              <summary>Namentlich aufgeführte Zusatzzauber</summary>
              <p>
                {regel.schmerzschule.weitere_zauber
                  .map(schulbezeichnung(ausbildung))
                  .join(", ")}
              </p>
            </details>
          )}
          {regel.lehrangebot.gilde_ab_bf != null && (
            <p>
              Gildenabhängige Formeln sind ab einem Abschluss im Jahr{" "}
              <strong>{regel.lehrangebot.gilde_ab_bf} BF</strong> verfügbar.
            </p>
          )}
          {offene.filter(beimLeiter).map((z) => (
            <div className="lehrzauber" key={z.id}>
              <span>
                {z.anzeig_name} · {lehrdetails(z)}
              </span>
              <button
                type="button"
                aria-label={`${z.anzeig_name} auf ZfW 0 aktivieren`}
                onClick={() => aktivieren(z.id)}
              >
                Aktivieren
              </button>
            </div>
          ))}
          {belegt && (
            <p>
              Die Einzelwahl im Fremdunterricht ist belegt. Für einen Wechsel
              zuerst die bisherige Formel abwählen.
            </p>
          )}
          {regulaer.length > 0 && (
            <label>
              Zusatzzauber für Start-AP aktivieren (ZfW 0)
              <select value="" onChange={(e) => aktivieren(e.target.value)}>
                <option value="">Optionalen Zusatzzauber wählen</option>
                {lehrgruppen(regulaer, ausbildung, einzelwahl)}
              </select>
            </label>
          )}
          {zusatzzauber.map((id) => {
            const angebot = ausbildung.lehrzauber.find((z) => z.id === id);
            const bedingung = regel.regulaere_lehre?.fremdunterricht?.find(
              (g) =>
                g.zauber.some((r) => r.status === "aufgeloest" && r.id === id),
            )?.bedingung;
            const eingetragen = zauber?.[id];
            // Nur die bestätigte Vorschau darf den Zusatz ausblenden. Der
            // Entwurf bleibt für den Rückwechsel zum alten Element erhalten.
            if (
              vorschauAktuell &&
              regel.konzil &&
              (eingetragen?.startwert_aus_paketen ?? 0) > 0 &&
              !ausbildung.zeit?.zusatzzauber.includes(id)
            )
              return null;
            const stufe = ausbildung.lehrsteigerungen?.find(
              (s) => s.zauber === id,
            );
            const name =
              angebot?.anzeig_name ?? eingetragen?.katalog.anzeig_name ?? id;
            const behalten =
              eingetragen &&
              ((eingetragen.steigerungen.length > 1 &&
                (!stufe || stufe.sperrgrund)) ||
                eingetragen.begabung_zauber);
            return (
              <div key={id} className="lehrzauber">
                <span>
                  {name}
                  {angebot
                    ? ` · ${lehrdetails(angebot)}`
                    : " · Lehrangebot prüfen"}
                  {bedingung && <strong> · {bedingung}</strong>}
                  {behalten &&
                    " · Eigene Steigerungen und Begabungen bleiben mit dem Zauber erhalten."}
                  {stufe &&
                    !behalten &&
                    stufe.wert > 0 &&
                    ` · ZfW ${stufe.wert} · ${stufe.steigerung_ap} AP für Steigerungen. Abwahl gibt auch diese AP frei.`}
                </span>
                <button
                  type="button"
                  aria-label={`${name} als Zusatzzauber abwählen`}
                  onClick={() => {
                    const neu = {
                      ...daten,
                      zusatzzauber: zusatzzauber.filter((z) => z !== id),
                    };
                    if (id === formId) delete neu.aufnahme;
                    onChange(neu);
                  }}
                >
                  Abwählen
                </button>
              </div>
            );
          })}
        </>
      )}
    </fieldset>
  );
}
