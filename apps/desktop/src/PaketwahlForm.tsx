import { useState, type ReactNode } from "react";
import { Startzauber, Zauberdetails } from "./Startzauber";
import { festePunkteJeOption, mitFestenPunkten } from "./wizardDraft";
import type {
  Heldenentwurf,
  Quellenreferenz,
  WizardFreigabeanlassDto,
  WizardFreigabewahlDto,
  WizardKatalogschluesselDto,
  WizardPaketaenderungDto,
  WizardPaketentscheidungDto,
  WizardPaketformularDto,
  WizardPaketoptionDto,
  WizardPaketwahlgruppeDto,
} from "@heldenprogramm/contracts";

function wahlhinweis(gruppe: WizardPaketwahlgruppeDto, fest: number | null) {
  const { minimum, maximum, punktebudget } = gruppe;
  const anzahl =
    maximum === 1
      ? minimum === 0
        ? "Höchstens eine Option"
        : "Eine Option"
      : minimum === maximum
        ? `${minimum} Optionen`
        : `${minimum} bis ${maximum} Optionen`;
  if (punktebudget === null) return `${anzahl} wählen`;
  const punkte = fest ?? punktebudget;
  const wert = `${punkte} ${punkte === 1 ? "Punkt" : "Punkte"}`;
  if (fest === null) return `${anzahl} wählen und ${wert} verteilen`;
  return `${anzahl} wählen · ${maximum > 1 ? "je " : ""}${wert} automatisch`;
}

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

function filtereSonderfertigkeiten(
  auswahl: WizardPaketaenderungDto,
  behalten: (id: string) => boolean,
) {
  function filtere<T>(werte: Record<string, T> = {}) {
    return Object.fromEntries(
      Object.entries(werte).filter(([id]) => behalten(id)),
    );
  }
  return {
    sonderfertigkeitsalternativen: filtere(
      auswahl.sonderfertigkeitsalternativen,
    ),
    sonderfertigkeitsbenennungen: filtere(auswahl.sonderfertigkeitsbenennungen),
    sonderfertigkeitswahlen: filtere(auswahl.sonderfertigkeitswahlen),
    sonderfertigkeitsbelege: filtere(auswahl.sonderfertigkeitsbelege),
  };
}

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
  zauber = null,
  children,
  onChange,
  renderSource,
  vorherigeSfInstanzen = [],
  vorherigePaketwahlen = [],
}: {
  formular: WizardPaketformularDto;
  auswahl: WizardPaketaenderungDto;
  zauber?: Heldenentwurf["zauber"];
  children?: ReactNode;
  onChange: (auswahl: WizardPaketaenderungDto) => void;
  renderSource: (quelle: Quellenreferenz) => ReactNode;
  vorherigeSfInstanzen?: readonly string[];
  vorherigePaketwahlen?: readonly WizardPaketentscheidungDto[];
}) {
  const [suche, setSuche] = useState("");
  const [alle, setAlle] = useState(false);
  const aktuell = auswahl.eintrag ? key(auswahl.eintrag) : "";
  const gewaehlt = formular.optionen.find((o) => key(o.schluessel) === aktuell);
  const passtZumPfad = (
    o: WizardPaketoptionDto,
    wahl: WizardPaketaenderungDto,
  ) =>
    wahl.eintrag &&
    o.profilpfad?.length === 1 + wahl.varianten.length &&
    key(o.profilpfad[0]) === key(wahl.eintrag) &&
    o.profilpfad
      .slice(1)
      .every((v) => wahl.varianten.some((a) => key(a) === key(v)));
  const profil = formular.profilsuche?.find((o) => passtZumPfad(o, auswahl));

  const suchtext = normalisiere(suche.trim());
  const gefunden = (o: WizardPaketoptionDto) =>
    normalisiere([o.anzeig_name, ...o.suchbegriffe].join(" ")).includes(
      suchtext,
    );
  const profile = suchtext ? (formular.profilsuche ?? []).filter(gefunden) : [];
  const treffer = formular.optionen.filter(
    (o) =>
      key(o.schluessel) === aktuell ||
      ((alle || o.status !== "gesperrt") && gefunden(o)),
  );
  const anzahlTreffer = treffer.length + profile.length;
  // Eingaben eines verlassenen Profils entfallen. Bereits gespeicherte
  // Entscheidungen erhält Rust unverändert zum Abgleich und zur Bestätigung.
  const hatProfilwahlen =
    auswahl.bereich === "profession" || auswahl.bereich === "kultur";
  const beiProfilwechsel = (
    bleibt: (s: WizardKatalogschluesselDto) => boolean,
  ) => [
    ...auswahl.paketwahlen.filter((w) => bleibt(w.ursprung)),
    ...vorherigePaketwahlen.filter((w) => !bleibt(w.ursprung)),
  ];
  const waehleEintrag = (o: WizardPaketoptionDto) => {
    const [eintrag, ...varianten] = o.profilpfad ?? [];
    const pfad = o.profilpfad ?? [o.schluessel];
    onChange({
      ...auswahl,
      eintrag: eintrag ?? o.schluessel,
      ...(hatProfilwahlen && {
        varianten,
        paketwahlen: beiProfilwechsel((s) =>
          pfad.some((v) => key(v) === key(s)),
        ),
      }),
      ...filtereSonderfertigkeiten(auswahl, (id) =>
        vorherigeSfInstanzen.includes(id),
      ),
      freigaben: [],
    });
  };
  const freigaben = (
    <Spielleiterfreigaben
      anlaesse={formular.freigaben}
      freigaben={auswahl.freigaben}
      onChange={(freigaben) => onChange({ ...auswahl, freigaben })}
    />
  );

  // Die Reihenfolge aus Rust bleibt beim Gruppieren erhalten, auch wenn
  // sich dieselbe Kategorie später mit offenen oder gesperrten Einträgen wiederholt.
  const gruppen = new Map<string, typeof treffer>();
  for (const o of treffer) {
    const titel =
      o.status === "gesperrt" || o.status === "offen"
        ? `${o.kategorie} · ${STATUS[o.status]}`
        : o.kategorie;
    const gruppe = gruppen.get(titel);
    if (gruppe) gruppe.push(o);
    else gruppen.set(titel, [o]);
  }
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
        <p>{anzahlTreffer === 1 ? "1 Eintrag" : `${anzahlTreffer} Einträge`}</p>
        <div className="paket-optionen">
          {profile.length > 0 && (
            <fieldset>
              <legend>Ausbildungsprofile</legend>
              {profile.map((o) => (
                <button
                  type="button"
                  key={key(o.schluessel)}
                  className={`paket-option profiltreffer ${o.status}`}
                  disabled={o.status === "gesperrt"}
                  aria-pressed={o.profilpfad?.every(
                    (v) =>
                      key(v) === aktuell ||
                      auswahl.varianten.some((a) => key(a) === key(v)),
                  )}
                  onClick={() => waehleEintrag(o)}
                >
                  <strong>{o.anzeig_name}</strong>
                  <small>
                    {o.kosten_gp == null
                      ? "Kosten nach Profil"
                      : `${o.kosten_gp} GP`}{" "}
                    · {STATUS[o.status]}
                  </small>
                  {o.gruende.length > 0 && (
                    <small>{o.gruende.join(" · ")}</small>
                  )}
                </button>
              ))}
            </fieldset>
          )}
          {[...gruppen].map(([kategorie, optionen]) => (
            <fieldset key={kategorie}>
              <legend>{kategorie}</legend>
              {optionen.map((o) => (
                <label
                  key={key(o.schluessel)}
                  className={`paket-option ${o.status}`}
                >
                  <input
                    type="radio"
                    name="paket-auswahl"
                    checked={key(o.schluessel) === aktuell}
                    onChange={() => waehleEintrag(o)}
                  />
                  <span>
                    <strong>{o.anzeig_name}</strong>
                    <small>
                      {o.kosten_gp === null
                        ? "Kosten nach Profil"
                        : `${o.kosten_gp} GP`}{" "}
                      · {STATUS[o.status]}
                    </small>
                    {o.status === "gesperrt" &&
                      key(o.schluessel) !== aktuell &&
                      o.gruende.length > 0 && (
                        <small>{o.gruende.join(" ")}</small>
                      )}
                  </span>
                </label>
              ))}
            </fieldset>
          ))}
          {treffer.length === 0 && profile.length === 0 && (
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
            {profil?.kosten_gp != null ? (
              <p>
                Profilpreis <strong>{profil.kosten_gp} GP</strong>
                {passtZumPfad(profil, formular.aktuelle_auswahl) &&
                  formular.gp_kosten != null &&
                  formular.gp_kosten !== profil.kosten_gp &&
                  ` · bisher gebucht ${formular.gp_kosten} GP`}
              </p>
            ) : (
              <p>
                {gewaehlt.kosten_gp === null
                  ? "Die Kosten ergeben sich aus dem Pflichtprofil."
                  : `Kosten: ${gewaehlt.kosten_gp} GP`}
              </p>
            )}
            {gewaehlt.gruende.length > 0 && (
              <ul>
                {gewaehlt.gruende.map((g) => (
                  <li key={g}>{g}</li>
                ))}
              </ul>
            )}
            {renderSource(gewaehlt.quelle)}
            {children}
            {formular.historische_ausbildung && freigaben}
            {formular.varianten.length > 0 && (
              <fieldset>
                <legend>Profile und Varianten</legend>
                {formular.varianten.map((v) => {
                  const gebunden = formular.gebundene_varianten.some(
                    (s) => key(s) === key(v.schluessel),
                  );
                  const ausgewaehlt = auswahl.varianten.some(
                    (s) => key(s) === key(v.schluessel),
                  );
                  return (
                    <label className="checkbox-label" key={key(v.schluessel)}>
                      <input
                        type="checkbox"
                        disabled={
                          gebunden || (v.status === "gesperrt" && !ausgewaehlt)
                        }
                        checked={gebunden || ausgewaehlt}
                        onChange={(e) =>
                          onChange({
                            ...auswahl,
                            varianten: e.target.checked
                              ? [...auswahl.varianten, v.schluessel]
                              : auswahl.varianten.filter(
                                  (s) => key(s) !== key(v.schluessel),
                                ),
                            ...(!e.target.checked &&
                              hatProfilwahlen && {
                                paketwahlen: beiProfilwechsel(
                                  (s) => key(s) !== key(v.schluessel),
                                ),
                              }),
                            ...(!e.target.checked &&
                              filtereSonderfertigkeiten(
                                auswahl,
                                (id) =>
                                  vorherigeSfInstanzen.includes(id) ||
                                  !id.startsWith(
                                    `paket-sf:${v.schluessel.katalogart}:${v.schluessel.id}:`,
                                  ),
                              )),
                            freigaben: [],
                          })
                        }
                      />
                      {v.anzeig_name} ·{" "}
                      {v.kosten_gp === null
                        ? "Kosten nach Profil"
                        : `${v.kosten_gp} GP`}
                      {v.gruende.length > 0 && (
                        <span> · {v.gruende.join(" · ")}</span>
                      )}{" "}
                      · {v.kategorie} · {STATUS[v.status]}
                    </label>
                  );
                })}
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
                    <label className="paket-benennung">
                      Benannte Ausprägung
                      <input
                        type="text"
                        aria-describedby={`benennung-${wahl.instanz_id}`}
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
                      <span id={`benennung-${wahl.instanz_id}`}>
                        {wahl.freie_auspraegung}
                      </span>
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
              const sprachwahl =
                formular.historische_ausbildung?.regel.regulaere_lehre
                  ?.fremdsprachenwahl;
              const schrift = sprachwahl?.passende_schrift;
              const wahlZu = (id: string) =>
                auswahl.paketwahlen.find(
                  (w) =>
                    key(w.ursprung) === key(gruppe.ursprung) &&
                    w.wahlgruppen_id === id,
                );
              const aktuell = wahlZu(gruppe.id) ?? gruppe.aktuelle_wahl;
              const festePunkte = festePunkteJeOption(gruppe);
              const andereGruppe =
                sprachwahl?.gruppe === gruppe.id
                  ? sprachwahl.zweite_fremdsprache
                  : sprachwahl?.zweite_fremdsprache === gruppe.id
                    ? sprachwahl.gruppe
                    : undefined;
              const andereSprache = andereGruppe
                ? wahlZu(andereGruppe)?.gewaehlt[0]?.id
                : undefined;
              const schriften = (id?: string) =>
                (id && schrift?.schriftbindungen[id]?.schriften) || [];
              const passende =
                schrift?.gruppe === gruppe.id && sprachwahl
                  ? schriften(wahlZu(sprachwahl.gruppe)?.gewaehlt[0]?.id)
                  : undefined;
              const aktualisieren = (wahl: typeof aktuell) => {
                const behalten = (w: typeof aktuell) => {
                  if (key(w.ursprung) !== key(gruppe.ursprung)) return true;
                  if (w.wahlgruppen_id === gruppe.id) return false;
                  if (
                    sprachwahl?.gruppe === gruppe.id &&
                    schrift?.gruppe === w.wahlgruppen_id
                  )
                    return w.gewaehlt.every((g) =>
                      schriften(wahl.gewaehlt[0]?.id).includes(g.id),
                    );
                  return true;
                };
                onChange({
                  ...auswahl,
                  paketwahlen: [...auswahl.paketwahlen.filter(behalten), wahl],
                });
              };
              return (
                <fieldset
                  key={`${key(gruppe.ursprung)}:${gruppe.id}`}
                  data-wahlgruppe={gruppe.id}
                >
                  <legend>{gruppe.titel}</legend>
                  <p>{wahlhinweis(gruppe, festePunkte)}</p>
                  {passende?.length === 0 && (
                    <p>Wähle zuerst die Fremdsprache.</p>
                  )}
                  {gruppe.optionen
                    .filter(
                      (o) => !passende || passende.includes(o.schluessel.id),
                    )
                    .map((o) => (
                      <div className="paket-wahloption" key={key(o.schluessel)}>
                        <label className="checkbox-label">
                          <input
                            type="checkbox"
                            checked={aktuell.gewaehlt.some(
                              (g) => key(g) === key(o.schluessel),
                            )}
                            disabled={
                              (o.status === "gesperrt" ||
                                andereSprache === o.schluessel.id) &&
                              !aktuell.gewaehlt.some(
                                (g) => key(g) === key(o.schluessel),
                              )
                            }
                            aria-describedby={
                              o.gruende.length > 0 || o.startzauber_vorschau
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
                              if (festePunkte !== null) {
                                aktualisieren(
                                  mitFestenPunkten(
                                    { ...aktuell, gewaehlt },
                                    festePunkte,
                                  ),
                                );
                                return;
                              }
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
                        {(o.gruende.length > 0 || o.startzauber_vorschau) && (
                          <div
                            id={`wahl-${key(gruppe.ursprung)}-${gruppe.id}-${key(o.schluessel)}`}
                          >
                            {o.startzauber_vorschau && (
                              <Zauberdetails zauber={o.startzauber_vorschau} />
                            )}
                            {o.gruende.join(" ")}
                          </div>
                        )}
                        {gruppe.punktebudget !== null &&
                          festePunkte === null &&
                          aktuell.gewaehlt.some(
                            (g) => key(g) === key(o.schluessel),
                          ) && (
                            <label>
                              Punkte für {o.anzeig_name}
                              <input
                                type="number"
                                min={0}
                                max={
                                  gruppe.maximum_pro_option ??
                                  gruppe.punktebudget
                                }
                                step={1}
                                value={
                                  aktuell.punkteverteilung?.[o.schluessel.id] ??
                                  0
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
            {formular.bereich === "profession" && (
              <Startzauber
                zauber={zauber}
                ausbildung={formular.historische_ausbildung}
              />
            )}
            {!formular.historische_ausbildung && freigaben}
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
