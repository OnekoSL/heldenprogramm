import { useState, type ReactNode } from "react";
import type {
  Quellenreferenz,
  WizardFreigabeanlassDto,
  WizardFreigabewahlDto,
  WizardKatalogschluesselDto,
  WizardPaketaenderungDto,
  WizardPaketformularDto,
} from "@heldenprogramm/contracts";

const key = (s: WizardKatalogschluesselDto) => `${s.katalogart}:${s.id}`;
const normalisiere = (s: string) =>
  s
    .toLocaleLowerCase("de-DE")
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "")
    .replace(/ß/gu, "ss");
const STATUS = {
  passend: "Passend",
  offen: "Voraussetzungen offen",
  "freigabe-erforderlich": "Freigabe erforderlich",
  gesperrt: "Gesperrt",
};

export function Spielleiterfreigaben({
  anlaesse,
  freigaben,
  onChange,
}: {
  anlaesse: WizardFreigabeanlassDto[];
  freigaben: WizardFreigabewahlDto[];
  onChange: (freigaben: WizardFreigabewahlDto[]) => void;
}) {
  return anlaesse.map((anlass) => {
    const gleich = (w: WizardFreigabewahlDto) =>
      w.regel_id === anlass.regel_id &&
      JSON.stringify(w.kontext) === JSON.stringify(anlass.kontext);
    const wahl = freigaben.find(gleich) ??
      anlass.entscheidung ?? {
        regel_id: anlass.regel_id,
        kontext: anlass.kontext,
        akzeptiert: false,
        begruendung: "",
        entschieden_von: "",
        zeitpunkt: new Date().toISOString(),
      };
    const aktualisieren = (neu: WizardFreigabewahlDto) =>
      onChange([
        ...freigaben.filter((w) => !gleich(w)),
        { ...neu, zeitpunkt: new Date().toISOString() },
      ]);
    return (
      <fieldset
        key={`${anlass.regel_id}:${anlass.kontext.code}:${anlass.kontext.pfad}`}
      >
        <legend>Spielleiterfreigabe</legend>
        <p>{anlass.kontext.anlass}</p>
        <label>
          Freigebende Person
          <input
            value={wahl.entschieden_von}
            onChange={(e) =>
              aktualisieren({ ...wahl, entschieden_von: e.target.value })
            }
          />
        </label>
        <label>
          Begründung
          <textarea
            value={wahl.begruendung}
            onChange={(e) =>
              aktualisieren({ ...wahl, begruendung: e.target.value })
            }
          />
        </label>
        <label className="checkbox-label check-field">
          <input
            type="checkbox"
            checked={wahl.akzeptiert}
            onChange={(e) =>
              aktualisieren({ ...wahl, akzeptiert: e.target.checked })
            }
          />
          Freigabe für diese Auswahl bestätigen
        </label>
        {anlass.entscheidung && (
          <p>
            Bestätigt am{" "}
            {new Date(anlass.entscheidung.zeitpunkt).toLocaleString("de-DE")}
          </p>
        )}
      </fieldset>
    );
  });
}

export function PaketwahlForm({
  formular,
  auswahl,
  onChange,
  renderSource,
  vorherigeSfInstanzen = [],
}: {
  formular: WizardPaketformularDto;
  auswahl: WizardPaketaenderungDto;
  onChange: (auswahl: WizardPaketaenderungDto) => void;
  renderSource: (quelle: Quellenreferenz) => ReactNode;
  vorherigeSfInstanzen?: readonly string[];
}) {
  const [suche, setSuche] = useState("");
  const [alle, setAlle] = useState(false);
  const aktuell = auswahl.eintrag ? key(auswahl.eintrag) : "";
  const gewaehlt = formular.optionen.find((o) => key(o.schluessel) === aktuell);
  const treffer = formular.optionen.filter(
    (o) =>
      key(o.schluessel) === aktuell ||
      ((alle || o.status !== "gesperrt") &&
        normalisiere([o.anzeig_name, ...o.suchbegriffe].join(" ")).includes(
          normalisiere(suche),
        )),
  );
  const kategorien = [...new Set(treffer.map((o) => o.kategorie))];
  return (
    <div className="paketauswahl">
      <section className="paket-liste" aria-label="Katalogauswahl">
        {formular.kataloghinweis && (
          <p role="note">{formular.kataloghinweis}</p>
        )}
        <label>
          Suche
          <input
            type="search"
            value={suche}
            onChange={(e) => setSuche(e.target.value)}
            placeholder="Name oder Schreibvariante"
          />
        </label>
        <label className="checkbox-label">
          <input
            type="checkbox"
            checked={alle}
            onChange={(e) => setAlle(e.target.checked)}
          />
          Alle anzeigen
        </label>
        <p>{treffer.length} Einträge</p>
        <div className="paket-optionen">
          {kategorien.map((kategorie) => (
            <fieldset key={kategorie}>
              <legend>{kategorie}</legend>
              {treffer
                .filter((o) => o.kategorie === kategorie)
                .map((o) => (
                  <label
                    key={key(o.schluessel)}
                    className={`paket-option ${o.status}`}
                  >
                    <input
                      type="radio"
                      name="paket-auswahl"
                      checked={key(o.schluessel) === aktuell}
                      onChange={() =>
                        onChange({
                          ...auswahl,
                          eintrag: o.schluessel,
                          sonderfertigkeitsalternativen: Object.fromEntries(
                            Object.entries(
                              auswahl.sonderfertigkeitsalternativen ?? {},
                            ).filter(([id]) =>
                              vorherigeSfInstanzen.includes(id),
                            ),
                          ),
                          sonderfertigkeitsbenennungen: Object.fromEntries(
                            Object.entries(
                              auswahl.sonderfertigkeitsbenennungen ?? {},
                            ).filter(([id]) =>
                              vorherigeSfInstanzen.includes(id),
                            ),
                          ),
                          sonderfertigkeitswahlen: Object.fromEntries(
                            Object.entries(
                              auswahl.sonderfertigkeitswahlen ?? {},
                            ).filter(([id]) =>
                              vorherigeSfInstanzen.includes(id),
                            ),
                          ),
                          sonderfertigkeitsbelege: Object.fromEntries(
                            Object.entries(
                              auswahl.sonderfertigkeitsbelege ?? {},
                            ).filter(([id]) =>
                              vorherigeSfInstanzen.includes(id),
                            ),
                          ),
                          freigaben: [],
                        })
                      }
                    />
                    <span>
                      <strong>{o.anzeig_name}</strong>
                      <small>
                        {o.kosten_gp === null
                          ? "Kosten nach Profil"
                          : `${o.kosten_gp} GP`}{" "}
                        · {STATUS[o.status]}
                      </small>
                    </span>
                  </label>
                ))}
            </fieldset>
          ))}
          {treffer.length === 0 && (
            <p>
              Keine passenden Einträge. Suche ändern oder „Alle anzeigen“
              aktivieren.
            </p>
          )}
        </div>
      </section>
      <section
        className="paket-details"
        aria-label="Auswahldetails"
        aria-live="polite"
      >
        {!gewaehlt ? (
          <p>
            Wähle einen Eintrag, um Kosten, Voraussetzungen und
            Paketentscheidungen anzusehen.
          </p>
        ) : (
          <>
            <h3>{gewaehlt.anzeig_name}</h3>
            <p>
              {gewaehlt.kosten_gp === null
                ? "Die Kosten ergeben sich aus dem Pflichtprofil."
                : `Grundkosten: ${gewaehlt.kosten_gp} GP`}
            </p>
            {gewaehlt.gruende.length > 0 && (
              <ul>
                {gewaehlt.gruende.map((g) => (
                  <li key={g}>{g}</li>
                ))}
              </ul>
            )}
            {renderSource(gewaehlt.quelle)}
            {formular.varianten.length > 0 && (
              <fieldset>
                <legend>Profile und Varianten</legend>
                {formular.varianten.map((v) => (
                  <label className="checkbox-label" key={key(v.schluessel)}>
                    <input
                      type="checkbox"
                      disabled={
                        formular.gebundene_varianten.some(
                          (s) => key(s) === key(v.schluessel),
                        ) ||
                        (v.status === "gesperrt" &&
                          !auswahl.varianten.some(
                            (s) => key(s) === key(v.schluessel),
                          ))
                      }
                      checked={
                        formular.gebundene_varianten.some(
                          (s) => key(s) === key(v.schluessel),
                        ) ||
                        auswahl.varianten.some(
                          (s) => key(s) === key(v.schluessel),
                        )
                      }
                      onChange={(e) =>
                        onChange({
                          ...auswahl,
                          varianten: e.target.checked
                            ? [...auswahl.varianten, v.schluessel]
                            : auswahl.varianten.filter(
                                (s) => key(s) !== key(v.schluessel),
                              ),
                          sonderfertigkeitswahlen: e.target.checked
                            ? auswahl.sonderfertigkeitswahlen
                            : Object.fromEntries(
                                Object.entries(
                                  auswahl.sonderfertigkeitswahlen ?? {},
                                ).filter(
                                  ([id]) =>
                                    vorherigeSfInstanzen.includes(id) ||
                                    !id.startsWith(
                                      `paket-sf:${v.schluessel.katalogart}:${v.schluessel.id}:`,
                                    ),
                                ),
                              ),
                          sonderfertigkeitsalternativen: e.target.checked
                            ? auswahl.sonderfertigkeitsalternativen
                            : Object.fromEntries(
                                Object.entries(
                                  auswahl.sonderfertigkeitsalternativen ?? {},
                                ).filter(
                                  ([id]) =>
                                    vorherigeSfInstanzen.includes(id) ||
                                    !id.startsWith(
                                      `paket-sf:${v.schluessel.katalogart}:${v.schluessel.id}:`,
                                    ),
                                ),
                              ),
                          sonderfertigkeitsbenennungen: e.target.checked
                            ? auswahl.sonderfertigkeitsbenennungen
                            : Object.fromEntries(
                                Object.entries(
                                  auswahl.sonderfertigkeitsbenennungen ?? {},
                                ).filter(
                                  ([id]) =>
                                    vorherigeSfInstanzen.includes(id) ||
                                    !id.startsWith(
                                      `paket-sf:${v.schluessel.katalogart}:${v.schluessel.id}:`,
                                    ),
                                ),
                              ),
                          sonderfertigkeitsbelege: e.target.checked
                            ? auswahl.sonderfertigkeitsbelege
                            : Object.fromEntries(
                                Object.entries(
                                  auswahl.sonderfertigkeitsbelege ?? {},
                                ).filter(
                                  ([id]) =>
                                    vorherigeSfInstanzen.includes(id) ||
                                    !id.startsWith(
                                      `paket-sf:${v.schluessel.katalogart}:${v.schluessel.id}:`,
                                    ),
                                ),
                              ),
                          freigaben: [],
                        })
                      }
                    />
                    {v.anzeig_name} · {v.kosten_gp ?? "profilabhängig"} GP ·{" "}
                    {v.kategorie} · {STATUS[v.status]}
                    {v.gruende.length > 0 && <span>{v.gruende.join(" ")}</span>}
                  </label>
                ))}
              </fieldset>
            )}
            {formular.sonderfertigkeitsalternativen?.map((wahl) => {
              const automatisch = wahl.vergabe === "automatisch";
              const gesperrt = wahl.erworben && !automatisch;
              const aktuell =
                auswahl.sonderfertigkeitsalternativen &&
                wahl.instanz_id in auswahl.sonderfertigkeitsalternativen
                  ? auswahl.sonderfertigkeitsalternativen[wahl.instanz_id]
                  : wahl.aktuelle_wahl;
              return (
                <fieldset
                  className="paket-sf-alternative"
                  data-instanz={wahl.instanz_id}
                  key={wahl.instanz_id}
                >
                  <legend>
                    {automatisch
                      ? "Automatische Sonderfertigkeit"
                      : "Sonderfertigkeitsalternative"}
                  </legend>
                  <p>{wahl.beschreibung}</p>
                  <label>
                    Sonderfertigkeit
                    <select
                      value={aktuell ?? ""}
                      disabled={gesperrt}
                      onChange={(event) =>
                        onChange({
                          ...auswahl,
                          sonderfertigkeitsalternativen: {
                            ...auswahl.sonderfertigkeitsalternativen,
                            [wahl.instanz_id]: event.target.value || null,
                          },
                          sonderfertigkeitswahlen: {
                            ...auswahl.sonderfertigkeitswahlen,
                            [wahl.instanz_id]: null,
                          },
                          sonderfertigkeitsbenennungen: {
                            ...auswahl.sonderfertigkeitsbenennungen,
                            [wahl.instanz_id]: null,
                          },
                          sonderfertigkeitsbelege: {
                            ...auswahl.sonderfertigkeitsbelege,
                            [wahl.instanz_id]: null,
                          },
                        })
                      }
                    >
                      <option value="">Bitte wählen</option>
                      {wahl.optionen.map((o) => (
                        <option key={o.id} value={o.id}>
                          {o.anzeig_name}
                        </option>
                      ))}
                    </select>
                  </label>
                  {gesperrt && <p>Die erworbene Auswahl bleibt gebunden.</p>}
                  {automatisch && aktuell && wahl.erworben && (
                    <p>Im Paket enthalten.</p>
                  )}
                  {renderSource(wahl.quelle)}
                </fieldset>
              );
            })}
            {formular.sonderfertigkeitswahlen?.map((wahl) => {
              const variante =
                auswahl.sonderfertigkeitswahlen &&
                wahl.instanz_id in auswahl.sonderfertigkeitswahlen
                  ? auswahl.sonderfertigkeitswahlen[wahl.instanz_id]
                  : wahl.aktuelle_variante;
              const beleg =
                auswahl.sonderfertigkeitsbelege &&
                wahl.instanz_id in auswahl.sonderfertigkeitsbelege
                  ? auswahl.sonderfertigkeitsbelege[wahl.instanz_id]
                  : wahl.aktueller_lernbeleg;
              const setBeleg = (neu: typeof beleg) =>
                onChange({
                  ...auswahl,
                  sonderfertigkeitsbelege: {
                    ...auswahl.sonderfertigkeitsbelege,
                    [wahl.instanz_id]: neu ?? null,
                  },
                });
              const festeOption = wahl.bindung_fest ? wahl.optionen[0] : null;
              const bindungWiderspruechlich = Boolean(
                wahl.bindung_fest && variante !== festeOption?.id,
              );
              const kontextoption = wahl.kontext?.optionen.find(
                (option) => option.id === variante,
              );
              const auswahlVeraltet = Boolean(
                !wahl.bindung_fest &&
                variante &&
                !wahl.optionen.some((option) => option.id === variante),
              );
              return (
                <fieldset
                  key={wahl.instanz_id}
                  className="paket-sf-vergabe"
                  data-instanz={wahl.instanz_id}
                >
                  <legend>{wahl.titel}</legend>
                  <p>
                    {wahl.vergabe === "automatisch"
                      ? "Automatische Paketvergabe."
                      : wahl.erworben
                        ? "Über das verbilligte Paketangebot erworben."
                        : "Verbilligtes Paketangebot; noch nicht erworben."}
                  </p>
                  {wahl.kontext && <p>{wahl.kontext.beschreibung}</p>}
                  {wahl.kontext && wahl.optionen.length === 0 && (
                    <p role="alert">
                      Für die aktuelle Paketauswahl ist noch kein belegter
                      Kontext verfügbar.
                    </p>
                  )}
                  {auswahlVeraltet && (
                    <p role="alert">
                      Die gespeicherte Auswahl passt nicht mehr zum aktuellen
                      Angebot. Auswahl und Lernbeleg bleiben bis zur Korrektur
                      erhalten.
                    </p>
                  )}
                  {wahl.freie_auspraegung ? (
                    <label>
                      Benannte Ausprägung
                      <input
                        type="text"
                        maxLength={200}
                        disabled={
                          wahl.erworben && wahl.vergabe !== "automatisch"
                        }
                        value={
                          auswahl.sonderfertigkeitsbenennungen &&
                          wahl.instanz_id in
                            auswahl.sonderfertigkeitsbenennungen
                            ? (auswahl.sonderfertigkeitsbenennungen[
                                wahl.instanz_id
                              ] ?? "")
                            : (wahl.aktuelle_benennung ?? "")
                        }
                        onChange={(event) =>
                          onChange({
                            ...auswahl,
                            sonderfertigkeitsbenennungen: {
                              ...auswahl.sonderfertigkeitsbenennungen,
                              [wahl.instanz_id]: event.target.value || null,
                            },
                            sonderfertigkeitsbelege: {
                              ...auswahl.sonderfertigkeitsbelege,
                              [wahl.instanz_id]: null,
                            },
                          })
                        }
                      />
                      <span>{wahl.freie_auspraegung}</span>
                    </label>
                  ) : wahl.bindung_fest ? (
                    <div>
                      <p>
                        Fest vorgegeben:{" "}
                        <strong>
                          {festeOption?.anzeig_name ?? "Ungeklärte Ausprägung"}
                        </strong>
                      </p>
                      {festeOption && renderSource(festeOption.quelle)}
                      {bindungWiderspruechlich && (
                        <>
                          <p role="alert">
                            Die gespeicherte Ausprägung weicht von der
                            Paketvorgabe ab. Der bisherige Lernbeleg gehört zu
                            dieser abweichenden Ausprägung.
                          </p>
                          <button
                            type="button"
                            onClick={() =>
                              onChange({
                                ...auswahl,
                                sonderfertigkeitswahlen: {
                                  ...auswahl.sonderfertigkeitswahlen,
                                  [wahl.instanz_id]: festeOption?.id ?? null,
                                },
                                sonderfertigkeitsbelege: {
                                  ...auswahl.sonderfertigkeitsbelege,
                                  [wahl.instanz_id]: null,
                                },
                              })
                            }
                          >
                            Paketvorgabe übernehmen
                          </button>
                        </>
                      )}
                    </div>
                  ) : (
                    <label>
                      {wahl.kontext ? "Kontext" : "Ausprägung"}
                      <select
                        value={variante ?? ""}
                        disabled={
                          wahl.erworben &&
                          formular.sonderfertigkeitsalternativen?.some(
                            (a) => a.instanz_id === wahl.instanz_id,
                          )
                        }
                        onChange={(event) =>
                          onChange({
                            ...auswahl,
                            sonderfertigkeitswahlen: {
                              ...auswahl.sonderfertigkeitswahlen,
                              [wahl.instanz_id]: event.target.value || null,
                            },
                            sonderfertigkeitsbelege:
                              (event.target.value || null) ===
                              (variante ?? null)
                                ? auswahl.sonderfertigkeitsbelege
                                : {
                                    ...auswahl.sonderfertigkeitsbelege,
                                    [wahl.instanz_id]: null,
                                  },
                          })
                        }
                      >
                        <option value="">Bitte wählen</option>
                        {auswahlVeraltet && (
                          <option value={variante ?? ""}>
                            Bisherige Auswahl: {variante}
                          </option>
                        )}
                        {wahl.optionen.map((option) => (
                          <option key={option.id} value={option.id}>
                            {
                              wahl.kontext?.optionen.find(
                                (o) => o.id === option.id,
                              )?.anzeig_name
                            }
                            {wahl.kontext ? " – " : ""}
                            {option.anzeig_name}
                          </option>
                        ))}
                      </select>
                    </label>
                  )}
                  {kontextoption && renderSource(kontextoption.quelle)}
                  {wahl.aufenthalt_minimum_monate !== null && (
                    <>
                      {wahl.reisebeleg_erlaubt && (
                        <label className="checkbox-label">
                          <input
                            type="checkbox"
                            checked={beleg?.reisebeleg ?? false}
                            onChange={(event) =>
                              setBeleg({
                                monate: 0,
                                laengere_unterbrechungen: false,
                                anerkannt: false,
                                begruendung: "",
                                reisebeleg: event.target.checked,
                              })
                            }
                          />
                          Beleg durch häufigere Reisen (Spielleiterentscheid)
                        </label>
                      )}
                      <label>
                        Aufenthaltsmonate (mindestens{" "}
                        {wahl.aufenthalt_minimum_monate})
                        <input
                          type="number"
                          disabled={
                            bindungWiderspruechlich || beleg?.reisebeleg
                          }
                          min={0}
                          max={65535}
                          step={1}
                          value={beleg?.monate ?? ""}
                          onChange={(event) =>
                            setBeleg(
                              event.target.value === ""
                                ? null
                                : {
                                    laengere_unterbrechungen: false,
                                    anerkannt: false,
                                    begruendung: "",
                                    ...beleg,
                                    monate: Number(event.target.value),
                                  },
                            )
                          }
                        />
                      </label>
                      {beleg && (
                        <>
                          {!beleg.reisebeleg && (
                            <label className="checkbox-label">
                              <input
                                type="checkbox"
                                disabled={bindungWiderspruechlich}
                                checked={beleg.laengere_unterbrechungen}
                                onChange={(event) =>
                                  setBeleg({
                                    ...beleg,
                                    laengere_unterbrechungen:
                                      event.target.checked,
                                  })
                                }
                              />
                              Längere Unterbrechungen
                            </label>
                          )}
                          {(beleg.laengere_unterbrechungen ||
                            beleg.reisebeleg) && (
                            <>
                              <label className="checkbox-label">
                                <input
                                  type="checkbox"
                                  disabled={bindungWiderspruechlich}
                                  checked={beleg.anerkannt}
                                  onChange={(event) =>
                                    setBeleg({
                                      ...beleg,
                                      anerkannt: event.target.checked,
                                    })
                                  }
                                />
                                {beleg.reisebeleg
                                  ? "Reisebeleg durch Spielleitung anerkannt"
                                  : "Aufenthalt trotz Unterbrechungen anerkannt"}
                              </label>
                              <label>
                                Begründung
                                <textarea
                                  disabled={bindungWiderspruechlich}
                                  value={beleg.begruendung}
                                  onChange={(event) =>
                                    setBeleg({
                                      ...beleg,
                                      begruendung: event.target.value,
                                    })
                                  }
                                />
                              </label>
                            </>
                          )}
                        </>
                      )}
                    </>
                  )}
                </fieldset>
              );
            })}
            {formular.wahlgruppen.map((gruppe) => {
              const aktuell =
                auswahl.paketwahlen.find(
                  (w) =>
                    key(w.ursprung) === key(gruppe.ursprung) &&
                    w.wahlgruppen_id === gruppe.id,
                ) ?? gruppe.aktuelle_wahl;
              const aktualisieren = (wahl: typeof aktuell) =>
                onChange({
                  ...auswahl,
                  paketwahlen: [
                    ...auswahl.paketwahlen.filter(
                      (w) =>
                        !(
                          key(w.ursprung) === key(gruppe.ursprung) &&
                          w.wahlgruppen_id === gruppe.id
                        ),
                    ),
                    wahl,
                  ],
                });
              return (
                <fieldset
                  key={`${key(gruppe.ursprung)}:${gruppe.id}`}
                  data-wahlgruppe={gruppe.id}
                >
                  <legend>{gruppe.titel}</legend>
                  <p>
                    {gruppe.minimum} bis {gruppe.maximum} Optionen
                    {gruppe.punktebudget !== null
                      ? ` · ${gruppe.punktebudget} Punkte zu verteilen`
                      : ""}
                  </p>
                  {gruppe.optionen.map((o) => (
                    <div className="paket-wahloption" key={key(o.schluessel)}>
                      <label className="checkbox-label">
                        <input
                          type="checkbox"
                          checked={aktuell.gewaehlt.some(
                            (g) => key(g) === key(o.schluessel),
                          )}
                          disabled={
                            o.status === "gesperrt" &&
                            !aktuell.gewaehlt.some(
                              (g) => key(g) === key(o.schluessel),
                            )
                          }
                          aria-describedby={
                            o.gruende.length > 0
                              ? `wahl-${key(gruppe.ursprung)}-${gruppe.id}-${key(o.schluessel)}`
                              : undefined
                          }
                          onChange={(e) => {
                            const gewaehlt = e.target.checked
                              ? gruppe.maximum === 1
                                ? [o.schluessel]
                                : [...aktuell.gewaehlt, o.schluessel]
                              : aktuell.gewaehlt.filter(
                                  (g) => key(g) !== key(o.schluessel),
                                );
                            const punkteverteilung =
                              aktuell.punkteverteilung === null
                                ? null
                                : Object.fromEntries(
                                    Object.entries(
                                      aktuell.punkteverteilung,
                                    ).filter(([id]) =>
                                      gewaehlt.some((g) => g.id === id),
                                    ),
                                  );
                            aktualisieren({
                              ...aktuell,
                              gewaehlt,
                              punkteverteilung,
                            });
                          }}
                        />
                        {o.anzeig_name}
                      </label>
                      {o.gruende.length > 0 && (
                        <span
                          id={`wahl-${key(gruppe.ursprung)}-${gruppe.id}-${key(o.schluessel)}`}
                        >
                          {o.gruende.join(" ")}
                        </span>
                      )}
                      {gruppe.punktebudget !== null &&
                        aktuell.gewaehlt.some(
                          (g) => key(g) === key(o.schluessel),
                        ) && (
                          <label>
                            Punkte für {o.anzeig_name}
                            <input
                              type="number"
                              min={0}
                              max={
                                gruppe.maximum_pro_option ?? gruppe.punktebudget
                              }
                              step={1}
                              value={
                                aktuell.punkteverteilung?.[o.schluessel.id] ?? 0
                              }
                              onChange={(e) =>
                                aktualisieren({
                                  ...aktuell,
                                  punkteverteilung: {
                                    ...aktuell.punkteverteilung,
                                    [o.schluessel.id]: Number(e.target.value),
                                  },
                                })
                              }
                            />
                          </label>
                        )}
                    </div>
                  ))}
                </fieldset>
              );
            })}
            <Spielleiterfreigaben
              anlaesse={formular.freigaben}
              freigaben={auswahl.freigaben}
              onChange={(freigaben) => onChange({ ...auswahl, freigaben })}
            />
            {formular.voraussetzungen.length > 0 && (
              <div>
                <h4>Voraussetzungen</h4>
                <ul>
                  {formular.voraussetzungen.map((v, i) => (
                    <li key={i}>
                      {v.meldung} · {v.status}
                    </li>
                  ))}
                </ul>
              </div>
            )}
            {formular.wirkungen.length > 0 && (
              <div>
                <h4>Paketwirkungen</h4>
                <ul>
                  {formular.wirkungen.map((w) => (
                    <li key={w}>{w}</li>
                  ))}
                </ul>
              </div>
            )}
          </>
        )}
      </section>
    </div>
  );
}
