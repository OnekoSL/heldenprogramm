import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { openUrl } from "@tauri-apps/plugin-opener";
import type {
  AppInfoDto,
  Erstellungsschritt,
  HeldendateiaktionDto,
  HeldendateiaktionsfehlerDto,
  HeldendateisitzungDto,
  Pruefergebnis,
  Quellenreferenz,
  WizardInitialisierungDto,
  WizardAenderungDto,
  WizardAenderungsantwortDto,
  WizardSnapshotDto,
} from "@heldenprogramm/contracts";
import sourceCatalog from "./sourceCatalog.json";
import { message, open, save } from "./nativeDialogs";
import { type ThemeMode, useTheme } from "./theme";
import { WizardStepForm } from "./WizardStepForm";
import { erstelleFormularentwurf } from "./wizardDraft";
import "./App.css";

type Ladezustand =
  | { status: "loading" }
  | {
      status: "ready";
      snapshot: WizardSnapshotDto;
      datei: HeldendateisitzungDto;
    }
  | { status: "error"; message: string; detail: string | null };

interface Wiederherstellung {
  ursprungspfad: string;
  sicherungsname: string;
  fehler: HeldendateiaktionsfehlerDto;
}

const STATUS_LABEL: Record<string, string> = {
  entwurf: "Entwurf",
  pruefbar: "Prüfbar",
  regelkonform: "Regelkonform",
  freigegeben: "Freigegeben",
};

function fehlermeldung(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function normalisiereHeldendateipfad(pfad: string): string {
  const klein = pfad.toLocaleLowerCase("de-DE");
  if (klein.endsWith(".held.json")) return pfad;
  if (klein.endsWith(".json")) return `${pfad.slice(0, -5)}.held.json`;
  return `${pfad}.held.json`;
}

function App() {
  const requested = useRef(false);
  const [appInfo, setAppInfo] = useState<AppInfoDto | null>(null);
  const [ladezustand, setLadezustand] = useState<Ladezustand>({
    status: "loading",
  });
  const [aktionLaeuft, setAktionLaeuft] = useState(false);
  const [aktionsfehler, setAktionsfehler] =
    useState<HeldendateiaktionsfehlerDto | null>(null);
  const [wiederherstellung, setWiederherstellung] =
    useState<Wiederherstellung | null>(null);
  const schliessenFreigegeben = useRef(false);
  const schliessschutz = useRef<() => Promise<boolean>>(async () => true);
  const istUngespeichert = useRef(false);
  const formularSchliessschutz = useRef<() => Promise<boolean>>(
    async () => true,
  );
  const formularOffen = useRef(false);
  const { mode, waehleTheme } = useTheme();

  const initialisieren = () => {
    setLadezustand({ status: "loading" });
    void invoke<WizardInitialisierungDto>("initialisiere_wizard")
      .then((antwort) => {
        if (antwort.status === "bereit") {
          setLadezustand({
            status: "ready",
            snapshot: antwort.snapshot,
            datei: antwort.datei,
          });
        } else {
          setLadezustand({
            status: "error",
            message: antwort.fehler.meldung,
            detail: antwort.fehler.pfaddetail,
          });
        }
      })
      .catch((error: unknown) => {
        setLadezustand({
          status: "error",
          message: `Die Rust-Schnittstelle ist nicht erreichbar: ${fehlermeldung(error)}`,
          detail: null,
        });
      });
  };

  useEffect(() => {
    if (requested.current) return;
    requested.current = true;
    void invoke<AppInfoDto>("get_app_info")
      .then(setAppInfo)
      .catch(() => undefined);
    initialisieren();
  }, []);

  const uebernehmeAntwort = (
    antwort: HeldendateiaktionDto,
    ursprungspfad?: string,
  ): boolean => {
    if (antwort.status === "bereit") {
      setLadezustand({
        status: "ready",
        snapshot: antwort.snapshot,
        datei: antwort.datei,
      });
      setAktionsfehler(null);
      setWiederherstellung(null);
      return true;
    }
    if (antwort.status === "wiederherstellung-verfuegbar" && ursprungspfad) {
      setAktionsfehler(null);
      setWiederherstellung({
        ursprungspfad,
        sicherungsname: antwort.sicherungsname,
        fehler: antwort.fehler,
      });
      return false;
    }
    setWiederherstellung(null);
    setAktionsfehler(antwort.fehler);
    return false;
  };

  const fuehreAktionAus = async (
    command: string,
    args?: Record<string, string>,
    ursprungspfad?: string,
  ): Promise<{ erfolgreich: boolean; antwort: HeldendateiaktionDto }> => {
    setAktionLaeuft(true);
    try {
      const antwort = args
        ? await invoke<HeldendateiaktionDto>(command, args)
        : await invoke<HeldendateiaktionDto>(command);
      return {
        erfolgreich: uebernehmeAntwort(antwort, ursprungspfad),
        antwort,
      };
    } catch (error) {
      const fehler = {
        code: "schreibfehler" as const,
        meldung: `Die Rust-Schnittstelle ist nicht erreichbar: ${fehlermeldung(error)}`,
        pfaddetail: null,
      };
      setAktionsfehler(fehler);
      return {
        erfolgreich: false,
        antwort: { status: "fehler", fehler },
      };
    } finally {
      setAktionLaeuft(false);
    }
  };

  const speichernUnter = async (): Promise<boolean> => {
    while (true) {
      const pfad = await save({
        title: "Held speichern unter",
        defaultPath:
          ladezustand.status === "ready"
            ? (ladezustand.datei.dateiname ?? "neuer-held.held.json")
            : "neuer-held.held.json",
        filters: [{ name: "Heldendatei", extensions: ["held.json"] }],
      });
      if (pfad === null) return false;
      const ergebnis = await fuehreAktionAus("speichere_heldendatei_unter", {
        pfad: normalisiereHeldendateipfad(pfad),
      });
      if (ergebnis.erfolgreich) return true;
      if (
        ergebnis.antwort.status === "fehler" &&
        ergebnis.antwort.fehler.code === "ziel-nicht-gueltig"
      ) {
        await message(
          "Die ausgewählte Datei ist keine gültige Heldendatei und wurde nicht überschrieben. Bitte wähle einen anderen Namen.",
          { title: "Speicherziel geschützt", kind: "warning" },
        );
        continue;
      }
      return false;
    }
  };

  const speichernAktuell = async (): Promise<boolean> => {
    if (ladezustand.status !== "ready") return false;
    if (!ladezustand.datei.gebunden) return speichernUnter();
    const ergebnis = await fuehreAktionAus("speichere_heldendatei");
    return ergebnis.erfolgreich;
  };

  const darfVerwerfen = async (): Promise<boolean> => {
    if (!istUngespeichert.current) {
      return true;
    }
    const antwort = await message(
      "Der aktuelle Heldenentwurf enthält ungespeicherte Änderungen.",
      {
        title: "Ungespeicherter Heldenentwurf",
        kind: "warning",
        buttons: {
          yes: "Speichern",
          no: "Verwerfen",
          cancel: "Abbrechen",
        },
      },
    );
    if (antwort === "Yes") return speichernAktuell();
    return antwort === "No";
  };
  useEffect(() => {
    schliessschutz.current = darfVerwerfen;
    istUngespeichert.current =
      ladezustand.status === "ready" && ladezustand.datei.ungespeichert;
  });

  const neuerHeld = async () => {
    if (!(await darfVerwerfen())) return;
    await fuehreAktionAus("erstelle_neuen_heldenentwurf");
  };

  const heldOeffnen = async () => {
    if (!(await darfVerwerfen())) return;
    const pfad = await open({
      title: "Held öffnen",
      multiple: false,
      directory: false,
      filters: [{ name: "Heldendatei", extensions: ["held.json"] }],
    });
    if (typeof pfad !== "string") return;
    await fuehreAktionAus("oeffne_heldendatei", { pfad }, pfad);
  };

  const sicherungOeffnen = async () => {
    if (!wiederherstellung) return;
    await fuehreAktionAus("oeffne_heldendatei_sicherung", {
      ursprungspfad: wiederherstellung.ursprungspfad,
    });
  };

  useEffect(() => {
    const appWindow = getCurrentWindow();
    let unlisten: (() => void) | undefined;
    let beendet = false;
    void appWindow
      .onCloseRequested(async (event) => {
        if (
          schliessenFreigegeben.current ||
          (!istUngespeichert.current && !formularOffen.current)
        )
          return;
        event.preventDefault();
        const formularErledigt = await formularSchliessschutz.current();
        const darfSchliessen =
          formularErledigt && (await schliessschutz.current());
        if (darfSchliessen) {
          schliessenFreigegeben.current = true;
          await appWindow.close();
        }
      })
      .then((callback) => {
        if (beendet) callback();
        else unlisten = callback;
      });
    return () => {
      beendet = true;
      unlisten?.();
    };
  }, []);

  if (ladezustand.status === "loading") {
    return (
      <main className="setup-screen" aria-live="polite">
        <div className="loading-mark" aria-hidden="true" />
        <p className="eyebrow">Heldenprogramm</p>
        <h1>Regelpaket wird geprüft</h1>
        <p>Der lokale Fachkern bereitet den Heldenentwurf vor …</p>
      </main>
    );
  }

  if (ladezustand.status === "error") {
    return (
      <main className="setup-screen">
        <section className="setup-card" aria-labelledby="setup-title">
          <p className="eyebrow">Einrichtung erforderlich</p>
          <h1 id="setup-title">Regelpaket nicht verfügbar</h1>
          <p role="alert">{ladezustand.message}</p>
          {ladezustand.detail && (
            <code className="path-detail">{ladezustand.detail}</code>
          )}
          <p className="setup-help">
            Baue das private Paket mit <code>pnpm rules:package:build</code> und
            starte danach erneut über „Heldenprogramm starten.bat“.
          </p>
          <button
            className="primary-button"
            type="button"
            onClick={initialisieren}
          >
            Erneut versuchen
          </button>
        </section>
      </main>
    );
  }

  return (
    <WizardShell
      key={ladezustand.snapshot.heldenentwurf.id}
      snapshot={ladezustand.snapshot}
      datei={ladezustand.datei}
      appInfo={appInfo}
      themeMode={mode}
      onThemeChange={waehleTheme}
      busy={aktionLaeuft}
      error={aktionsfehler}
      recovery={wiederherstellung}
      onNew={async () => void (await neuerHeld())}
      onOpen={async () => void (await heldOeffnen())}
      onSave={speichernAktuell}
      onSaveAs={speichernUnter}
      onRecover={() => void sicherungOeffnen()}
      onDismissError={() => setAktionsfehler(null)}
      onDismissRecovery={() => setWiederherstellung(null)}
      onWizardUpdate={(snapshot, datei) => {
        istUngespeichert.current = datei.ungespeichert;
        setLadezustand({ status: "ready", snapshot, datei });
      }}
      onDraftGuard={(guard, dirty) => {
        formularSchliessschutz.current = guard;
        formularOffen.current = dirty;
      }}
    />
  );
}

interface WizardShellProps {
  snapshot: WizardSnapshotDto;
  datei: HeldendateisitzungDto;
  appInfo: AppInfoDto | null;
  themeMode: ThemeMode;
  onThemeChange: (mode: ThemeMode) => void;
  busy: boolean;
  error: HeldendateiaktionsfehlerDto | null;
  recovery: Wiederherstellung | null;
  onNew: () => Promise<void>;
  onOpen: () => Promise<void>;
  onSave: () => Promise<boolean>;
  onSaveAs: () => Promise<boolean>;
  onRecover: () => void;
  onDismissError: () => void;
  onDismissRecovery: () => void;
  onWizardUpdate: (
    snapshot: WizardSnapshotDto,
    datei: HeldendateisitzungDto,
  ) => void;
  onDraftGuard: (guard: () => Promise<boolean>, dirty: boolean) => void;
}

function WizardShell({
  snapshot,
  datei,
  appInfo,
  themeMode,
  onThemeChange,
  busy,
  error,
  recovery,
  onNew,
  onOpen,
  onSave,
  onSaveAs,
  onRecover,
  onDismissError,
  onDismissRecovery,
  onWizardUpdate,
  onDraftGuard,
}: WizardShellProps) {
  const initial = Math.max(
    0,
    snapshot.schritte.findIndex((step) => step.status === "aktuell"),
  );
  const [activeIndex, setActiveIndex] = useState(initial);
  const activeStep = snapshot.schritte[activeIndex];
  const [formularentwurf, setFormularentwurf] =
    useState<WizardAenderungDto | null>(() =>
      erstelleFormularentwurf(activeStep.formular),
    );
  const [formularGeaendert, setFormularGeaendert] = useState(false);
  const [wizardBusy, setWizardBusy] = useState(false);
  const [wizardFehler, setWizardFehler] = useState<string | null>(null);
  const stepResults = snapshot.pruefergebnisse.filter(
    (entry) => entry.schritt === activeStep.schritt,
  );

  const aktualisiereEntwurf = (neu: WizardAenderungDto) => {
    setFormularentwurf(neu);
    setFormularGeaendert(true);
    setWizardFehler(null);
  };

  const uebernehmeFormular = async (): Promise<boolean> => {
    if (
      !formularentwurf ||
      (!formularGeaendert && activeStep.status === "abgeschlossen")
    )
      return true;
    setWizardBusy(true);
    try {
      const antwort = await invoke<WizardAenderungsantwortDto>(
        "aktualisiere_wizard",
        { aenderung: formularentwurf },
      );
      if (antwort.status === "fehler") {
        setWizardFehler(antwort.fehler.meldung);
        return false;
      }
      onWizardUpdate(antwort.snapshot, antwort.datei);
      setFormularentwurf(
        erstelleFormularentwurf(
          antwort.snapshot.schritte[activeIndex].formular,
        ),
      );
      setFormularGeaendert(false);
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
      return true;
    }
    return false;
  };

  useEffect(() => {
    onDraftGuard(darfFormularVerlassen, formularGeaendert);
  });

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
    setWizardFehler(null);
    setActiveIndex(index);
  };

  const openResult = (schritt: Erstellungsschritt) => {
    const index = snapshot.schritte.findIndex(
      (step) => step.schritt === schritt,
    );
    if (index >= 0) void wechsleZu(index);
  };

  return (
    <main className="wizard-app">
      <header className="topbar">
        <div className="brand-block">
          <span className="brand-mark" aria-hidden="true">
            H
          </span>
          <div>
            <p className="eyebrow">{appInfo?.name ?? "Heldenprogramm"}</p>
            <h1>Heldenerstellung</h1>
          </div>
        </div>
        <dl className="runtime-meta">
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
        </dl>
        <div className="file-controls" aria-label="Heldendatei">
          <span className="file-name" title={datei.dateiname ?? undefined}>
            {datei.dateiname ?? "Neuer Heldenentwurf"}
            {datei.ungespeichert && <strong> · Ungespeichert</strong>}
            {datei.migrationen.length > 0 && (
              <em> · von Format v{datei.migrationen[0].von} migriert</em>
            )}
          </span>
          <div className="file-buttons">
            <button
              type="button"
              onClick={() =>
                void darfFormularVerlassen().then(async (ok) => {
                  if (ok) await onNew();
                })
              }
              disabled={busy || wizardBusy}
            >
              Neu
            </button>
            <button
              type="button"
              onClick={() =>
                void darfFormularVerlassen().then(async (ok) => {
                  if (ok) await onOpen();
                })
              }
              disabled={busy || wizardBusy}
            >
              Öffnen
            </button>
            <button
              type="button"
              onClick={() =>
                void uebernehmeFormular().then((ok) => ok && onSave())
              }
              disabled={busy || wizardBusy}
            >
              Speichern
            </button>
            <button
              type="button"
              onClick={() =>
                void uebernehmeFormular().then((ok) => ok && onSaveAs())
              }
              disabled={busy || wizardBusy}
            >
              Speichern unter
            </button>
          </div>
        </div>
        <label className="theme-control">
          <span>Darstellung</span>
          <select
            value={themeMode}
            onChange={(event) => onThemeChange(event.target.value as ThemeMode)}
          >
            <option value="system">System</option>
            <option value="light">Hell</option>
            <option value="dark">Dunkel</option>
          </select>
        </label>
      </header>

      {error && (
        <section className="file-alert" role="alert">
          <div>
            <strong>Dateiaktion fehlgeschlagen</strong>
            <p>{error.meldung}</p>
            {error.pfaddetail && <code>{error.pfaddetail}</code>}
          </div>
          <button type="button" onClick={onDismissError}>
            Schließen
          </button>
        </section>
      )}
      {recovery && (
        <section className="file-alert recovery-alert" role="alert">
          <div>
            <strong>Sicherung verfügbar</strong>
            <p>
              {recovery.fehler.meldung} Die geprüfte Sicherung „
              {recovery.sicherungsname}“ kann als ungespeicherter Rettungsstand
              geöffnet werden.
            </p>
          </div>
          <div className="alert-actions">
            <button type="button" onClick={onRecover} disabled={busy}>
              Sicherung öffnen
            </button>
            <button type="button" onClick={onDismissRecovery} disabled={busy}>
              Abbrechen
            </button>
          </div>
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
          <WizardStepForm
            formular={activeStep.formular}
            entwurf={snapshot.heldenentwurf}
            draft={formularentwurf}
            onChange={aktualisiereEntwurf}
            renderSource={(source) => <SourceReference source={source} />}
          />
          {wizardFehler && (
            <p className="form-error" role="alert">
              {wizardFehler}
            </p>
          )}
          {stepResults.length > 0 && (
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
                disabled={
                  busy || snapshot.heldenentwurf.status !== "regelkonform"
                }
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
  return (
    <article
      className={`result-card severity-${result.schweregrad}`}
      data-compact={compact}
    >
      <div className="result-heading">
        <span>{severityLabel(result.schweregrad)}</span>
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
      fehler: "Fehler",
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

export default App;
