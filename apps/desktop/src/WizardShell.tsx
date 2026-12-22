import {
  useEffect,
  useImperativeHandle,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import type {
  Erstellungsschritt,
  HeldendateisitzungDto,
  Pruefergebnis,
  Quellenreferenz,
  WizardAenderungDto,
  WizardAenderungsantwortDto,
  WizardSnapshotDto,
  WizardVorschauAntwortDto,
} from "@heldenprogramm/contracts";
import { Dokumentkopf, type EditorProps } from "./Dokumentkopf";
import { fehlermeldung, message } from "./nativeDialogs";
import sourceCatalog from "./sourceCatalog.json";
import { WizardStepForm } from "./WizardStepForm";
import { erstelleFormularentwurf, istPaketauswahl } from "./wizardDraft";
import { DEFAULT_OUTPUT_OPTIONS } from "./outputModel";
import { DocumentPreview } from "./DocumentPreview";
import { Regelpaketwechsel } from "./Regelpaketwechsel";
import { KiSteuerung } from "./KiSteuerung";
import { istAktuellerWizardstand } from "./wizardRevision";

const STATUS_LABEL: Record<string, string> = {
  entwurf: "Entwurf",
  pruefbar: "Prüfbar",
  regelkonform: "Regelkonform",
  freigegeben: "Freigegeben",
};

interface WizardShellProps extends EditorProps {
  snapshot: WizardSnapshotDto;
  onNew: () => Promise<void>;
  onWizardUpdate: (
    snapshot: WizardSnapshotDto,
    datei: HeldendateisitzungDto,
  ) => void;
}

export function WizardShell({
  snapshot,
  kopf,
  hinweise,
  formularSchutz,
  onNew,
  onWizardUpdate,
}: WizardShellProps) {
  const { busy, appInfo, onSave, onSaveAs } = kopf;
  const aktuellerSnapshot = useRef(snapshot);
  useLayoutEffect(() => {
    aktuellerSnapshot.current = snapshot;
  });
  const initial = Math.max(
    0,
    snapshot.schritte.findIndex((step) => step.status === "aktuell"),
  );
  const [preview, setPreview] = useState(false);
  const [regelpaketwechsel, setRegelpaketwechsel] = useState(false);
  const [paketwechselBusy, setPaketwechselBusy] = useState(false);
  const [outputOptions, setOutputOptions] = useState(DEFAULT_OUTPUT_OPTIONS);
  const [activeIndex, setActiveIndex] = useState(initial);
  const activeStep = snapshot.schritte[activeIndex];
  const [formularentwurf, setFormularentwurf] =
    useState<WizardAenderungDto | null>(() =>
      erstelleFormularentwurf(activeStep.formular),
    );
  const [formularGeaendert, setFormularGeaendert] = useState(false);
  const [formularBasisrevision, setFormularBasisrevision] = useState(
    snapshot.sitzungsrevision,
  );
  const [geseheneRevision, setGeseheneRevision] = useState(
    snapshot.sitzungsrevision,
  );
  if (geseheneRevision !== snapshot.sitzungsrevision) {
    setGeseheneRevision(snapshot.sitzungsrevision);
    if (!formularGeaendert) {
      setFormularentwurf(erstelleFormularentwurf(activeStep.formular));
      setFormularBasisrevision(snapshot.sitzungsrevision);
    }
  }
  const formularVeraltet =
    formularGeaendert && formularBasisrevision !== snapshot.sitzungsrevision;
  const [wizardBusy, setWizardBusy] = useState(false);
  const [wizardFehler, setWizardFehler] = useState<string | null>(null);
  const [paketvorschau, setPaketvorschau] = useState<{
    entwurf: string;
    formularstruktur: string;
    basisrevision: string;
    snapshot: WizardSnapshotDto;
  } | null>(null);
  const [vorschauFehler, setVorschauFehler] = useState<string | null>(null);
  const wertevorschau =
    formularentwurf?.schritt === "kampfwertaufteilung" ||
    formularentwurf?.schritt === "tiergestalten-steigern" ||
    formularentwurf?.schritt === "talentwerte-steigern" ||
    formularentwurf?.schritt === "lehrzauber-steigern" ||
    formularentwurf?.schritt === "ritualkenntnis-steigern" ||
    formularentwurf?.schritt === "spezialisierung-steigern";
  const formularstruktur = istPaketauswahl(formularentwurf)
    ? JSON.stringify({
        bereich: formularentwurf.auswahl.bereich,
        eintrag: formularentwurf.auswahl.eintrag,
        varianten: formularentwurf.auswahl.varianten,
      })
    : "";
  useEffect(() => {
    if (
      !(
        wertevorschau ||
        (istPaketauswahl(formularentwurf) && formularentwurf.auswahl.eintrag)
      ) ||
      !formularBasisrevision
    )
      return;
    let aktuell = true;
    const entwurf = JSON.stringify(formularentwurf);
    void invoke<WizardVorschauAntwortDto>("vorschau_wizard", {
      aenderung: formularentwurf,
      basisrevision: formularBasisrevision,
    })
      .then((antwort) => {
        if (!aktuell) return;
        if (antwort.status === "bereit") {
          setPaketvorschau({
            entwurf,
            formularstruktur,
            basisrevision: antwort.basisrevision,
            snapshot: antwort.snapshot,
          });
          setVorschauFehler(null);
        } else {
          // Bei vorübergehend ungültigen Jahresangaben müssen die Felder
          // der Schule und die Abwahl eines Zusatzzaubers erreichbar bleiben.
          if (formularentwurf.schritt !== "professionszeit")
            setPaketvorschau(null);
          setVorschauFehler(antwort.fehler.meldung);
        }
      })
      .catch((fehler: unknown) => {
        if (aktuell) setVorschauFehler(fehlermeldung(fehler));
      });
    return () => {
      aktuell = false;
    };
  }, [formularentwurf, formularstruktur, formularBasisrevision, wertevorschau]);
  const passendeVorschau =
    paketvorschau?.entwurf === JSON.stringify(formularentwurf) &&
    paketvorschau?.basisrevision === snapshot.sitzungsrevision
      ? paketvorschau.snapshot
      : null;
  const formularstand =
    paketvorschau &&
    (wertevorschau
      ? passendeVorschau !== null
      : istPaketauswahl(formularentwurf) &&
        paketvorschau.formularstruktur === formularstruktur) &&
    paketvorschau?.basisrevision === snapshot.sitzungsrevision
      ? paketvorschau.snapshot
      : snapshot;
  const angezeigtesFormular = formularstand.schritte[activeIndex].formular;
  const profession = formularstand.schritte.find(
    (s) => s.schritt === "profession",
  )?.formular;
  const stepResults = snapshot.pruefergebnisse.filter(
    (entry) => entry.schritt === activeStep.schritt,
  );

  const aktualisiereEntwurf = (neu: WizardAenderungDto) => {
    setFormularentwurf(neu);
    setVorschauFehler(null);
    setFormularGeaendert(true);
    setWizardFehler(null);
  };

  const uebernehmeFormular = async (
    nurGeaenderte = false,
  ): Promise<boolean> => {
    if (formularVeraltet) {
      setWizardFehler(
        "Der Held wurde inzwischen geändert. Bitte das Formular auf den aktuellen Stand setzen.",
      );
      return false;
    }
    if (
      !formularentwurf ||
      (nurGeaenderte && !formularGeaendert) ||
      (!formularGeaendert && activeStep.status === "abgeschlossen")
    )
      return true;
    setWizardBusy(true);
    try {
      if (istPaketauswahl(formularentwurf)) {
        let geprueft = passendeVorschau;
        if (!geprueft) {
          const vorschau = await invoke<WizardVorschauAntwortDto>(
            "vorschau_wizard",
            {
              aenderung: formularentwurf,
              basisrevision: formularBasisrevision,
            },
          );
          if (vorschau.status === "fehler") {
            setWizardFehler(vorschau.fehler.meldung);
            return false;
          }
          geprueft = vorschau.snapshot;
        }
        const formular = geprueft.schritte[activeIndex].formular;
        if (formular.typ === "paketauswahl") {
          const gewaehlteOption = formular.formular.optionen.find(
            (o) =>
              o.schluessel.id === formularentwurf.auswahl.eintrag?.id &&
              o.schluessel.katalogart ===
                formularentwurf.auswahl.eintrag?.katalogart,
          );
          if (gewaehlteOption?.status === "gesperrt") {
            setWizardFehler(gewaehlteOption.gruende.join(" "));
            return false;
          }
        }
        const verluste = geprueft.verworfene_folgeentscheidungen;
        if (verluste.length > 0) {
          const antwort = await message(
            verluste.map((v) => v.meldung).join("\n"),
            {
              title: "Folgeentscheidungen ändern",
              kind: "warning",
              buttons: { ok: "Änderung übernehmen", cancel: "Abbrechen" },
            },
          );
          if (antwort !== "Ok") return false;
        }
      }
      const antwort = await invoke<WizardAenderungsantwortDto>(
        "aktualisiere_wizard",
        {
          aenderung: formularentwurf,
          basisrevision: formularBasisrevision ?? null,
        },
      );
      if (antwort.status === "fehler") {
        setWizardFehler(antwort.fehler.meldung);
        return false;
      }
      if (
        !istAktuellerWizardstand(antwort.snapshot, aktuellerSnapshot.current)
      ) {
        setWizardFehler(
          "Der Held wurde inzwischen erneut geändert. Deine offenen Eingaben bleiben erhalten.",
        );
        return false;
      }
      onWizardUpdate(antwort.snapshot, antwort.datei);
      setFormularentwurf(
        erstelleFormularentwurf(
          antwort.snapshot.schritte[activeIndex].formular,
        ),
      );
      setFormularGeaendert(false);
      setFormularBasisrevision(antwort.snapshot.sitzungsrevision);
      return true;
    } catch (error) {
      setWizardFehler(
        `Änderung konnte nicht übernommen werden: ${fehlermeldung(error)}`,
      );
      return false;
    } finally {
      setWizardBusy(false);
    }
  };

  const darfFormularVerlassen = async (): Promise<boolean> => {
    if (!formularGeaendert) return true;
    const antwort = await message(
      "Die Eingaben dieses Schritts wurden noch nicht übernommen.",
      {
        title: "Offener Formularentwurf",
        kind: "warning",
        buttons: {
          yes: "Übernehmen",
          no: "Verwerfen",
          cancel: "Im Schritt bleiben",
        },
      },
    );
    if (antwort === "Yes") return uebernehmeFormular();
    if (antwort === "No") {
      setFormularentwurf(erstelleFormularentwurf(activeStep.formular));
      setFormularGeaendert(false);
      setFormularBasisrevision(snapshot.sitzungsrevision);
      return true;
    }
    return false;
  };

  useImperativeHandle(formularSchutz, () =>
    wizardBusy || paketwechselBusy ? async () => false : darfFormularVerlassen,
  );

  const wechsleZu = async (
    index: number,
    formularBereitsUebernommen = false,
  ) => {
    if (
      index === activeIndex ||
      (!formularBereitsUebernommen && !(await darfFormularVerlassen()))
    )
      return;
    setFormularentwurf(
      erstelleFormularentwurf(snapshot.schritte[index].formular),
    );
    setFormularGeaendert(false);
    setFormularBasisrevision(snapshot.sitzungsrevision);
    setWizardFehler(null);
    setActiveIndex(index);
  };

  const openPreview = async () => {
    if (busy || wizardBusy) return;
    if (await darfFormularVerlassen()) setPreview(true);
  };
  useEffect(() => {
    if (preview || regelpaketwechsel) return;
    const handler = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "p") {
        event.preventDefault();
        void openPreview();
      }
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  });

  const openResult = (schritt: Erstellungsschritt) => {
    const index = snapshot.schritte.findIndex(
      (step) => step.schritt === schritt,
    );
    if (index >= 0) void wechsleZu(index);
  };

  if (preview)
    return (
      <DocumentPreview
        options={outputOptions}
        onOptions={setOutputOptions}
        onBack={() => setPreview(false)}
        heroRevision={JSON.stringify(snapshot.heldenentwurf)}
      />
    );

  if (regelpaketwechsel)
    return (
      <Regelpaketwechsel
        snapshot={snapshot}
        onBusyChange={setPaketwechselBusy}
        onBack={() => setRegelpaketwechsel(false)}
        onUpdate={(neu, datei) => {
          onWizardUpdate(neu, datei);
          setFormularentwurf(
            erstelleFormularentwurf(neu.schritte[activeIndex].formular),
          );
          setFormularGeaendert(false);
        }}
      />
    );

  return (
    <main className="wizard-app">
      <Dokumentkopf
        {...kopf}
        titel="Heldenerstellung"
        platzhalter="Neuer Heldenentwurf"
        busy={busy || wizardBusy}
        onSave={async () => (await uebernehmeFormular(true)) && onSave()}
        onSaveAs={async () => (await uebernehmeFormular(true)) && onSaveAs()}
        metadaten={
          <>
            <div>
              <dt>Status</dt>
              <dd>{STATUS_LABEL[snapshot.heldenentwurf.status]}</dd>
            </div>
            <div>
              <dt>Regelpaket</dt>
              <dd>
                {snapshot.regelversion} · {snapshot.paket_version}
              </dd>
            </div>
          </>
        }
      >
        <button
          type="button"
          disabled={busy || wizardBusy}
          onClick={() => void openPreview()}
        >
          Druckvorschau
        </button>
        <button
          type="button"
          disabled={busy || wizardBusy}
          onClick={() =>
            void uebernehmeFormular(true).then((ok) => {
              if (ok) setRegelpaketwechsel(true);
            })
          }
        >
          Regelpaket wechseln
        </button>
        <button
          type="button"
          onClick={() => void onNew()}
          disabled={busy || wizardBusy}
        >
          Neu
        </button>
      </Dokumentkopf>
      {hinweise}
      <KiSteuerung />
      {formularVeraltet && (
        <section className="file-alert" role="status">
          <div>
            <strong>Der Held wurde inzwischen geändert</strong>
            <p>
              Deine offenen Eingaben bleiben erhalten. Sie können erst nach
              einem Abgleich mit dem aktuellen Stand übernommen werden.
            </p>
          </div>
          <button
            type="button"
            onClick={() => {
              setFormularentwurf(erstelleFormularentwurf(activeStep.formular));
              setFormularBasisrevision(snapshot.sitzungsrevision);
              setFormularGeaendert(false);
              setWizardFehler(null);
            }}
          >
            Formular auf aktuellen Stand setzen
          </button>
        </section>
      )}
      {snapshot.verworfene_folgeentscheidungen.length > 0 && (
        <section className="discard-alert" role="status">
          <div>
            <strong>Folgeentscheidungen wurden angepasst</strong>
            <p>
              {snapshot.verworfene_folgeentscheidungen.length} nicht mehr
              gültige Eingabe(n) wurden nach der Änderung entfernt.
            </p>
          </div>
          <div className="discard-links">
            {snapshot.verworfene_folgeentscheidungen.map((eintrag, index) => (
              <button
                key={`${eintrag.urspruenglicher_pfad}-${index}`}
                type="button"
                onClick={() => openResult(eintrag.schritt)}
              >
                {eintrag.anzeig_name}: {eintrag.meldung}
              </button>
            ))}
          </div>
        </section>
      )}

      <div className="wizard-grid">
        <nav className="step-nav" aria-label="Erstellungsschritte">
          <p className="nav-heading">12 Schritte</p>
          <ol>
            {snapshot.schritte.map((step, index) => (
              <li key={step.schritt}>
                <button
                  type="button"
                  className="step-button"
                  data-active={index === activeIndex}
                  data-status={step.status}
                  aria-current={index === activeIndex ? "step" : undefined}
                  onClick={() => void wechsleZu(index)}
                >
                  <span className="step-number">{step.nummer}</span>
                  <span className="step-copy">
                    <strong>{step.titel}</strong>
                    <small>
                      {statusText(step.status, step.blockierende_anzahl)}
                    </small>
                  </span>
                  {step.blockierende_anzahl > 0 && (
                    <span
                      className="step-count"
                      aria-label={`${step.blockierende_anzahl} blockierende Ergebnisse`}
                    >
                      {step.blockierende_anzahl}
                    </span>
                  )}
                </button>
              </li>
            ))}
          </ol>
        </nav>

        <section className="step-workspace" aria-labelledby="step-title">
          <div className="step-header">
            <div>
              <p className="eyebrow">Schritt {activeStep.nummer} von 12</p>
              <h2 id="step-title">{activeStep.titel}</h2>
            </div>
            <span className={`status-pill status-${activeStep.status}`}>
              {statusText(activeStep.status, activeStep.blockierende_anzahl)}
            </span>
          </div>
          <fieldset className="step-form-fields" disabled={wizardBusy || busy}>
            <WizardStepForm
              formular={angezeigtesFormular}
              entwurf={formularstand.heldenentwurf}
              vorschauAktuell={passendeVorschau !== null}
              historischeAusbildung={
                profession?.typ === "paketauswahl"
                  ? profession.formular.historische_ausbildung
                  : undefined
              }
              aussehen={
                (passendeVorschau ?? (!formularGeaendert ? snapshot : null))
                  ?.heldenentwurf.aussehen ?? null
              }
              draft={formularentwurf}
              onChange={aktualisiereEntwurf}
              renderSource={(source) => <SourceReference source={source} />}
              vorherigePaketwahlen={
                activeStep.formular.typ === "paketauswahl"
                  ? activeStep.formular.formular.aktuelle_auswahl.paketwahlen
                  : []
              }
              vorherigeSfInstanzen={
                activeStep.formular.typ === "paketauswahl"
                  ? [
                      ...(activeStep.formular.formular
                        .sonderfertigkeitswahlen ?? []),
                      ...(activeStep.formular.formular
                        .sonderfertigkeitsalternativen ?? []),
                    ].map((w) => w.instanz_id)
                  : []
              }
            />
          </fieldset>
          {(wertevorschau ||
            (istPaketauswahl(formularentwurf) &&
              formularentwurf.auswahl.eintrag)) &&
            snapshot.sitzungsrevision &&
            !passendeVorschau &&
            !vorschauFehler && <p role="status">Vorschau wird berechnet …</p>}
          {istPaketauswahl(formularentwurf) && passendeVorschau && (
            <section className="paket-vorschau" aria-label="Auswahlvorschau">
              <h3>Vorschau</h3>
              <p>
                GP-Saldo nach Übernahme:{" "}
                {passendeVorschau.heldenentwurf.gp_konto.saldo}
              </p>
              {formularentwurf.schritt === "professionszeit" &&
                passendeVorschau.heldenentwurf.ap_konto && (
                  <p>
                    Start-AP nach Übernahme:{" "}
                    <strong>
                      {passendeVorschau.heldenentwurf.ap_konto.saldo}
                    </strong>
                  </p>
                )}
              {formularentwurf.schritt === "professionszeit" &&
                passendeVorschau.heldenentwurf.alter && (
                  <p>
                    Alter bei Abenteuerbeginn nach Übernahme{" "}
                    <strong>
                      {passendeVorschau.heldenentwurf.alter.endalter} Jahre
                    </strong>
                  </p>
                )}
              {passendeVorschau.verworfene_folgeentscheidungen.map((v, i) => (
                <p key={i}>{v.meldung}</p>
              ))}
              {passendeVorschau.pruefergebnisse
                .filter(
                  (p) =>
                    p.schritt === activeStep.schritt ||
                    (formularentwurf.schritt === "professionszeit" &&
                      (p.ergebnis.pfad.startsWith("/zauber") ||
                        p.ergebnis.pfad.startsWith("/ap_konto"))),
                )
                .map(({ ergebnis }, i) => (
                  <ResultCard key={i} result={ergebnis} compact />
                ))}
            </section>
          )}
          {wertevorschau && passendeVorschau && (
            <section
              className="paket-vorschau"
              aria-label={
                formularentwurf.schritt === "kampfwertaufteilung"
                  ? "Prüfung der Kampfwertaufteilung"
                  : formularentwurf.schritt === "talentwerte-steigern"
                    ? "Prüfung der Talentwerte"
                    : formularentwurf.schritt === "ritualkenntnis-steigern"
                      ? "Prüfung der Ritualkenntnis"
                      : formularentwurf.schritt === "spezialisierung-steigern"
                        ? "Prüfung der Talentspezialisierung"
                        : formularentwurf.schritt === "lehrzauber-steigern"
                          ? "Prüfung der Lehrzauber"
                          : "Prüfung der Tiergestalten"
              }
            >
              {formularentwurf.schritt !== "kampfwertaufteilung" && (
                <p>
                  Verbleibende Start-AP nach Übernahme:{" "}
                  <strong>
                    {passendeVorschau.heldenentwurf.ap_konto?.saldo}
                  </strong>
                </p>
              )}
              {passendeVorschau.pruefergebnisse
                .filter((p) => p.schritt === activeStep.schritt)
                .map(({ ergebnis }, i) => (
                  <ResultCard key={i} result={ergebnis} compact />
                ))}
            </section>
          )}
          {(istPaketauswahl(formularentwurf) || wertevorschau) &&
            vorschauFehler && (
              <p role="alert" className="form-error">
                {vorschauFehler}
              </p>
            )}
          {wizardFehler && (
            <p className="form-error" role="alert">
              {wizardFehler}
            </p>
          )}
          {!passendeVorschau && stepResults.length > 0 && (
            <section
              className="step-messages"
              aria-labelledby="step-messages-title"
            >
              <h3 id="step-messages-title">Hinweise zu diesem Schritt</h3>
              {stepResults.map(({ ergebnis }, index) => (
                <ResultCard
                  key={`${ergebnis.code}-${index}`}
                  result={ergebnis}
                  compact
                />
              ))}
            </section>
          )}
          <div className="step-actions">
            <button
              type="button"
              onClick={() => void wechsleZu(Math.max(0, activeIndex - 1))}
              disabled={activeIndex === 0}
            >
              Zurück
            </button>
            {activeStep.schritt !== "abschluss" && (
              <button
                type="button"
                onClick={() => void uebernehmeFormular()}
                disabled={
                  wizardBusy ||
                  (!formularGeaendert && activeStep.status === "abgeschlossen")
                }
              >
                Übernehmen
              </button>
            )}
            {activeStep.schritt === "abschluss" ? (
              <button
                type="button"
                className="primary-button"
                onClick={() => void onSave()}
                disabled={busy || activeStep.status !== "abgeschlossen"}
              >
                Held speichern
              </button>
            ) : (
              <button
                type="button"
                className="primary-button"
                onClick={() =>
                  void uebernehmeFormular().then(async (ok) => {
                    if (ok)
                      await wechsleZu(Math.min(11, activeIndex + 1), true);
                  })
                }
                disabled={wizardBusy || activeIndex === 11}
              >
                Übernehmen und weiter
              </button>
            )}
          </div>
        </section>

        <aside
          className="status-sidebar"
          aria-label="Punkte und Prüfergebnisse"
        >
          <section className="balance-panel">
            <div>
              <span>GP-Saldo</span>
              <strong>{snapshot.heldenentwurf.gp_konto.saldo}</strong>
              <small>von {snapshot.heldenentwurf.gp_konto.startwert} GP</small>
            </div>
            <div>
              <span>AP-Saldo</span>
              <strong>{snapshot.heldenentwurf.ap_konto?.saldo ?? "–"}</strong>
              <small>
                {snapshot.heldenentwurf.ap_konto
                  ? "verfügbar"
                  : "Noch nicht verfügbar"}
              </small>
            </div>
          </section>
          <section className="results-panel">
            <div className="panel-title">
              <div>
                <p className="eyebrow">Gesamtprüfung</p>
                <h2>Prüfergebnisse</h2>
              </div>
              <span className="result-total">
                {snapshot.pruefergebnisse.length}
              </span>
            </div>
            <div className="result-list">
              {snapshot.pruefergebnisse.length === 0 ? (
                <p className="empty-copy">
                  Aktuell liegen keine Prüfergebnisse vor.
                </p>
              ) : (
                snapshot.pruefergebnisse.map((entry, index) => (
                  <div
                    className="result-link"
                    key={`${entry.ergebnis.code}-${index}`}
                  >
                    <ResultCard result={entry.ergebnis} compact />
                    <button
                      type="button"
                      className="result-step"
                      onClick={() => openResult(entry.schritt)}
                    >
                      Zu Schritt{" "}
                      {
                        snapshot.schritte.find(
                          (step) => step.schritt === entry.schritt,
                        )?.nummer
                      }
                    </button>
                  </div>
                ))
              )}
            </div>
          </section>
          {appInfo && (
            <p className="app-version">
              {appInfo.name} {appInfo.version} · Schema{" "}
              {snapshot.schema_version}
            </p>
          )}
        </aside>
      </div>
    </main>
  );
}

function statusText(status: string, blockers: number): string {
  if (status === "aktuell") return "Aktuell";
  if (status === "abgeschlossen") return "Abgeschlossen";
  if (status === "blockiert") return `${blockers} blockierend`;
  return "Offen";
}

function ResultCard({
  result,
  compact = false,
}: {
  result: Pruefergebnis;
  compact?: boolean;
}) {
  const auswahlOffen = result.code === "AUSWAHL_FEHLT";
  return (
    <article
      className={`result-card severity-${auswahlOffen ? "offen" : result.schweregrad}`}
      data-compact={compact}
    >
      <div className="result-heading">
        <span>
          {auswahlOffen ? "Auswahl offen" : severityLabel(result.schweregrad)}
        </span>
        <code>{result.code}</code>
      </div>
      <p>{result.meldung}</p>
      <SourceReference source={result.quelle} />
    </article>
  );
}

function severityLabel(severity: string): string {
  return (
    {
      fehler: "Bitte prüfen",
      "freigabe-erforderlich": "Freigabe nötig",
      warnung: "Warnung",
      hinweis: "Hinweis",
    }[severity] ?? severity
  );
}

function SourceReference({ source }: { source: Quellenreferenz }) {
  const catalog =
    sourceCatalog.sources[
      source.quelle_id as keyof typeof sourceCatalog.sources
    ];
  const pages = source.buchseiten
    .map((range) =>
      range.von === range.bis ? `${range.von}` : `${range.von}–${range.bis}`,
    )
    .join(", ");
  return (
    <div className="source-reference">
      <span>
        {catalog?.title ?? source.quelle_id}
        {pages ? `, S. ${pages}` : ""}
      </span>
      {catalog && (
        <button
          type="button"
          onClick={(event) => {
            event.stopPropagation();
            void openUrl(catalog.shopUrl);
          }}
        >
          Neuauflage im F-Shop ansehen
        </button>
      )}
    </div>
  );
}
