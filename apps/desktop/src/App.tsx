import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import type {
  AppInfoDto,
  Erstellungsschritt,
  Heldenentwurf,
  Pruefergebnis,
  Quellenreferenz,
  WizardInitialisierungDto,
  WizardSnapshotDto,
} from "@heldenprogramm/contracts";
import sourceCatalog from "./sourceCatalog.json";
import { type ThemeMode, useTheme } from "./theme";
import "./App.css";

type Ladezustand =
  | { status: "loading" }
  | { status: "ready"; snapshot: WizardSnapshotDto }
  | { status: "error"; message: string; detail: string | null };

const STATUS_LABEL: Record<string, string> = {
  entwurf: "Entwurf",
  pruefbar: "Prüfbar",
  regelkonform: "Regelkonform",
  freigegeben: "Freigegeben",
};

function fehlermeldung(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function App() {
  const requested = useRef(false);
  const [appInfo, setAppInfo] = useState<AppInfoDto | null>(null);
  const [ladezustand, setLadezustand] = useState<Ladezustand>({
    status: "loading",
  });
  const { mode, waehleTheme } = useTheme();

  const initialisieren = () => {
    setLadezustand({ status: "loading" });
    void invoke<WizardInitialisierungDto>("initialisiere_wizard")
      .then((antwort) => {
        if (antwort.status === "bereit") {
          setLadezustand({ status: "ready", snapshot: antwort.snapshot });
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
      snapshot={ladezustand.snapshot}
      appInfo={appInfo}
      themeMode={mode}
      onThemeChange={waehleTheme}
    />
  );
}

interface WizardShellProps {
  snapshot: WizardSnapshotDto;
  appInfo: AppInfoDto | null;
  themeMode: ThemeMode;
  onThemeChange: (mode: ThemeMode) => void;
}

function WizardShell({
  snapshot,
  appInfo,
  themeMode,
  onThemeChange,
}: WizardShellProps) {
  const initial = Math.max(
    0,
    snapshot.schritte.findIndex((step) => step.status === "aktuell"),
  );
  const [activeIndex, setActiveIndex] = useState(initial);
  const activeStep = snapshot.schritte[activeIndex];
  const stepResults = snapshot.pruefergebnisse.filter(
    (entry) => entry.schritt === activeStep.schritt,
  );

  const openResult = (schritt: Erstellungsschritt) => {
    const index = snapshot.schritte.findIndex(
      (step) => step.schritt === schritt,
    );
    if (index >= 0) setActiveIndex(index);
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
                  onClick={() => setActiveIndex(index)}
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
          <StepContent
            schritt={activeStep.schritt}
            held={snapshot.heldenentwurf}
          />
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
              onClick={() => setActiveIndex((value) => Math.max(0, value - 1))}
              disabled={activeIndex === 0}
            >
              Zurück
            </button>
            <button
              type="button"
              className="primary-button"
              onClick={() => setActiveIndex((value) => Math.min(11, value + 1))}
              disabled={activeIndex === 11}
            >
              Weiter
            </button>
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

function StepContent({
  schritt,
  held,
}: {
  schritt: Erstellungsschritt;
  held: Heldenentwurf;
}) {
  const values: Partial<Record<Erstellungsschritt, unknown>> = {
    konzept: held.konzept,
    rasse: held.auswahlen?.rasse,
    kultur: held.auswahlen?.kultur,
    profession: held.auswahlen?.profession,
    "eigenschaften-und-sozialstatus": held.eigenschaften ?? held.sozialstatus,
    "vor-nachteile-und-sonderfertigkeiten": held.vorteile ?? held.nachteile,
    "start-ap-fertigkeiten-zauber-und-alter": held.ap_konto ?? held.alter,
    "abgeleitete-werte": held.abgeleitete_werte,
    kampfwerte: held.kampfwerte,
    ausruestung: held.ausruestung,
    persoenlichkeit: held.biografie,
    abschluss:
      held.status === "regelkonform" || held.status === "freigegeben"
        ? held.status
        : null,
  };
  const value = values[schritt];
  if (value == null) {
    return (
      <div className="empty-state">
        <span aria-hidden="true">◇</span>
        <h3>Noch keine Auswahl</h3>
        <p>
          Dieser Schritt ist fachlich vorbereitet. Eingaben werden mit UI-002
          ergänzt; hier siehst du bereits den echten ausgewerteten Zustand.
        </p>
      </div>
    );
  }
  return (
    <pre className="readonly-data" aria-label="Vorhandene Fachwerte">
      {JSON.stringify(value, null, 2)}
    </pre>
  );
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
