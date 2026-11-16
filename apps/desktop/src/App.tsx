import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { openUrl } from "@tauri-apps/plugin-opener";
import type {
  AppInfoDto,
  Erstellungsschritt,
  HldAenderung,
  HldAltbestand,
  HldArchivanalyse,
  HldArchivanalyseAntwortDto,
  HldEintragsauswahl,
  HeldendateiaktionDto,
  HeldendateiaktionsfehlerDto,
  HeldendateisitzungDto,
  Pruefergebnis,
  Quellenreferenz,
  WizardInitialisierungDto,
  WizardAenderungDto,
  WizardAenderungsantwortDto,
  WizardSnapshotDto,
  WizardVorschauAntwortDto,
  XmlKnoten,
} from "@heldenprogramm/contracts";
import sourceCatalog from "./sourceCatalog.json";
import { message, open, save } from "./nativeDialogs";
import { type ThemeMode, useTheme } from "./theme";
import { WizardStepForm } from "./WizardStepForm";
import { erstelleFormularentwurf } from "./wizardDraft";
import "./App.css";
import { DEFAULT_OUTPUT_OPTIONS } from "./outputModel";
import { DocumentPreview } from "./DocumentPreview";
import { Regelpaketwechsel } from "./Regelpaketwechsel";
import { KiSteuerung } from "./KiSteuerung";
import { istAktuellerWizardstand } from "./wizardRevision";

type Ladezustand =
  | { status: "loading" }
  | {
      status: "ready";
      snapshot: WizardSnapshotDto;
      datei: HeldendateisitzungDto;
    }
  | {
      status: "legacy";
      altbestand: HldAltbestand;
      datei: HeldendateisitzungDto;
    }
  | {
      status: "restricted";
      message: string;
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
  const [dateiGeneration, setDateiGeneration] = useState(0);
  const [aktionsfehler, setAktionsfehler] =
    useState<HeldendateiaktionsfehlerDto | null>(null);
  const [wiederherstellung, setWiederherstellung] =
    useState<Wiederherstellung | null>(null);
  const [hldDialogOffen, setHldDialogOffen] = useState(false);
  const schliessvorgang = useRef(false);
  const [schliessfehler, setSchliessfehler] = useState<string | null>(null);
  const [kiSynchronisierungsfehler, setKiSynchronisierungsfehler] = useState<
    string | null
  >(null);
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
          setLadezustand((alt) =>
            alt.status === "ready" &&
            !istAktuellerWizardstand(antwort.snapshot, alt.snapshot)
              ? alt
              : {
                  status: "ready",
                  snapshot: antwort.snapshot,
                  datei: antwort.datei,
                },
          );
        } else if (antwort.status === "eingeschraenkt") {
          setLadezustand({
            status: "restricted",
            message: antwort.grund,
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

  useEffect(() => {
    let aktiv = true;
    let unlisten: (() => void) | undefined;
    void listen<WizardAenderungsantwortDto>(
      "mcp-held-geaendert",
      ({ payload }) => {
        if (!aktiv || payload.status !== "bereit") return;
        setLadezustand((alt) => {
          if (alt.status !== "ready" && alt.status !== "loading") return alt;
          if (
            alt.status === "ready" &&
            !istAktuellerWizardstand(payload.snapshot, alt.snapshot)
          )
            return alt;
          return {
            status: "ready",
            snapshot: payload.snapshot,
            datei: payload.datei,
          };
        });
      },
    )
      .then((stop) => {
        if (aktiv) unlisten = stop;
        else stop();
      })
      .catch((error: unknown) => {
        if (aktiv)
          setKiSynchronisierungsfehler(
            `KI-Änderungen können nicht angezeigt werden: ${fehlermeldung(error)}`,
          );
      });
    return () => {
      aktiv = false;
      unlisten?.();
    };
  }, []);

  const uebernehmeAntwort = (
    antwort: HeldendateiaktionDto,
    ursprungspfad?: string,
  ): boolean => {
    if (antwort.status === "bereit") {
      if (antwort.dokument.art === "wizard") {
        const snapshot = antwort.dokument.snapshot;
        setLadezustand((alt) =>
          alt.status === "ready" &&
          !istAktuellerWizardstand(snapshot, alt.snapshot)
            ? alt
            : { status: "ready", snapshot, datei: antwort.datei },
        );
      } else if (antwort.dokument.art === "hld-altbestand") {
        setLadezustand({
          status: "legacy",
          altbestand: antwort.dokument.altbestand,
          datei: antwort.datei,
        });
      } else {
        setLadezustand({
          status: "restricted",
          message: antwort.dokument.grund,
          datei: antwort.datei,
        });
      }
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
      if (
        antwort.status === "bereit" &&
        [
          "erstelle_neuen_heldenentwurf",
          "oeffne_heldendatei",
          "oeffne_heldendatei_sicherung",
        ].includes(command)
      )
        setDateiGeneration((generation) => generation + 1);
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
          ladezustand.status === "ready" || ladezustand.status === "legacy"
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
    if (ladezustand.status !== "ready" && ladezustand.status !== "legacy")
      return false;
    if (!ladezustand.datei.gebunden) return speichernUnter();
    const ergebnis = await fuehreAktionAus("speichere_heldendatei");
    return ergebnis.erfolgreich;
  };

  const darfVerwerfen = async (): Promise<boolean> => {
    if (!istUngespeichert.current) {
      return true;
    }
    const antwort = await message(
      "Das aktuelle Heldendokument enthält ungespeicherte Änderungen.",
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
  useLayoutEffect(() => {
    schliessschutz.current = darfVerwerfen;
    istUngespeichert.current =
      (ladezustand.status === "ready" || ladezustand.status === "legacy") &&
      ladezustand.datei.ungespeichert;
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
        event.preventDefault();
        if (schliessvorgang.current) return;
        schliessvorgang.current = true;
        setSchliessfehler(null);
        try {
          if (
            formularOffen.current &&
            !(await formularSchliessschutz.current())
          )
            return;
          if (istUngespeichert.current && !(await schliessschutz.current()))
            return;
          // Die Rückfragen sind abgeschlossen. Direkt beenden, ohne ein zweites
          // Schließereignis oder eine dauerhaft gespeicherte Freigabe auszulösen.
          await appWindow.destroy();
        } catch (error) {
          setSchliessfehler(
            `Das Programm konnte nicht geschlossen werden: ${fehlermeldung(error)}. Bitte erneut versuchen.`,
          );
        } finally {
          schliessvorgang.current = false;
        }
      })
      .then((callback) => {
        if (beendet) callback();
        else unlisten = callback;
      })
      .catch((error: unknown) => {
        if (!beendet)
          setSchliessfehler(
            `Der Schutz beim Schließen konnte nicht eingerichtet werden: ${fehlermeldung(error)}`,
          );
      });
    return () => {
      beendet = true;
      unlisten?.();
    };
  }, []);

  const schliesshinweis = (schliessfehler || kiSynchronisierungsfehler) && (
    <p className="file-alert" role="alert">
      {schliessfehler || kiSynchronisierungsfehler}
    </p>
  );

  if (ladezustand.status === "loading") {
    return (
      <main className="setup-screen" aria-live="polite">
        {schliesshinweis}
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
        {schliesshinweis}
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

  if (ladezustand.status === "restricted") {
    return (
      <main className="setup-screen">
        {schliesshinweis}
        <section className="setup-card" aria-labelledby="restricted-title">
          <p className="eyebrow">Eingeschränkter Modus</p>
          <h1 id="restricted-title">Altbestände bleiben verfügbar</h1>
          <p>{ladezustand.message}</p>
          <p className="setup-help">
            Ohne Regelpaket kannst du HLD-Archive importieren und gespeicherte
            Altbestände öffnen und bearbeiten. Die DSA-4.1-Erstellung bleibt
            gesperrt.
          </p>
          <div className="file-buttons">
            <button type="button" onClick={() => setHldDialogOffen(true)}>
              HLD importieren
            </button>
            <button type="button" onClick={() => void heldOeffnen()}>
              Altbestand öffnen
            </button>
            <button type="button" onClick={initialisieren}>
              Regelpaket erneut prüfen
            </button>
          </div>
        </section>
        {hldDialogOffen && (
          <HldImportDialog
            onClose={() => setHldDialogOffen(false)}
            onImported={(antwort) => {
              if (uebernehmeAntwort(antwort)) setHldDialogOffen(false);
            }}
          />
        )}
      </main>
    );
  }

  if (ladezustand.status === "legacy") {
    return (
      <>
        {schliesshinweis}
        <LegacyShell
          altbestand={ladezustand.altbestand}
          datei={ladezustand.datei}
          appInfo={appInfo}
          themeMode={mode}
          onThemeChange={waehleTheme}
          busy={aktionLaeuft}
          error={aktionsfehler}
          onOpen={async () => void (await heldOeffnen())}
          onSave={speichernAktuell}
          onSaveAs={speichernUnter}
          onImport={() =>
            void darfVerwerfen().then((ok) => ok && setHldDialogOffen(true))
          }
          onDismissError={() => setAktionsfehler(null)}
          onUpdated={(antwort) => uebernehmeAntwort(antwort)}
        />
        {hldDialogOffen && (
          <HldImportDialog
            onClose={() => setHldDialogOffen(false)}
            onImported={(antwort) => {
              if (uebernehmeAntwort(antwort)) setHldDialogOffen(false);
            }}
          />
        )}
      </>
    );
  }

  return (
    <>
      {schliesshinweis}
      <WizardShell
        key={`${ladezustand.snapshot.heldenentwurf.id}:${dateiGeneration}`}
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
        onImport={() =>
          void darfVerwerfen().then((ok) => ok && setHldDialogOffen(true))
        }
        onSave={speichernAktuell}
        onSaveAs={speichernUnter}
        onRecover={() => void sicherungOeffnen()}
        onDismissError={() => setAktionsfehler(null)}
        onDismissRecovery={() => setWiederherstellung(null)}
        onWizardUpdate={(snapshot, datei) => {
          istUngespeichert.current = datei.ungespeichert;
          setLadezustand((alt) =>
            alt.status === "ready" &&
            !istAktuellerWizardstand(snapshot, alt.snapshot)
              ? alt
              : { status: "ready", snapshot, datei },
          );
        }}
        onDraftGuard={(guard, dirty) => {
          formularSchliessschutz.current = guard;
          formularOffen.current = dirty;
        }}
      />
      {hldDialogOffen && (
        <HldImportDialog
          onClose={() => setHldDialogOffen(false)}
          onImported={(antwort) => {
            if (uebernehmeAntwort(antwort)) setHldDialogOffen(false);
          }}
        />
      )}
    </>
  );
}

interface HldImportDialogProps {
  onClose: () => void;
  onImported: (antwort: HeldendateiaktionDto) => void;
}

function HldImportDialog({ onClose, onImported }: HldImportDialogProps) {
  const [pfad, setPfad] = useState<string | null>(null);
  const [analyse, setAnalyse] = useState<HldArchivanalyse | null>(null);
  const [suche, setSuche] = useState("");
  const [fehler, setFehler] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const waehleArchiv = async () => {
    const gewaehlt = await open({
      title: "HLD-Archiv auswählen",
      multiple: false,
      directory: false,
      filters: [{ name: "Helden-Software-Archiv", extensions: ["hld"] }],
    });
    if (typeof gewaehlt !== "string") return;
    setBusy(true);
    setFehler(null);
    try {
      const antwort = await invoke<HldArchivanalyseAntwortDto>(
        "analysiere_hld_archiv",
        { pfad: gewaehlt },
      );
      if (antwort.status === "fehler") {
        setFehler(antwort.fehler.meldung);
      } else {
        setPfad(gewaehlt);
        setAnalyse(antwort.analyse);
      }
    } catch (error) {
      setFehler(fehlermeldung(error));
    } finally {
      setBusy(false);
    }
  };

  const importiere = async (eintragsname: string) => {
    if (!pfad || !analyse) return;
    const eintrag = analyse.eintraege.find(
      (wert) => wert.eintragsname === eintragsname,
    );
    if (!eintrag) return;
    const auswahl: HldEintragsauswahl = {
      archivdateiname: pfad.split(/[\\/]/).pop() ?? "helden.zip.hld",
      archiv_pruefsumme: analyse.archiv_pruefsumme,
      eintragsname,
      eintrag_pruefsumme: eintrag.eintrag_pruefsumme,
    };
    setBusy(true);
    try {
      const antwort = await invoke<HeldendateiaktionDto>(
        "importiere_hld_eintrag",
        { pfad, auswahl },
      );
      if (antwort.status === "fehler") setFehler(antwort.fehler.meldung);
      else onImported(antwort);
    } catch (error) {
      setFehler(fehlermeldung(error));
    } finally {
      setBusy(false);
    }
  };

  const eintraege =
    analyse?.eintraege.filter((eintrag) =>
      `${eintrag.anzeigename ?? ""} ${eintrag.eintragsname} ${eintrag.regelsysteme.join(" ")}`
        .toLocaleLowerCase("de-DE")
        .includes(suche.toLocaleLowerCase("de-DE")),
    ) ?? [];

  return (
    <div className="modal-backdrop" role="presentation">
      <section
        className="hld-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="hld-import-title"
      >
        <div className="step-header">
          <div>
            <p className="eyebrow">Nur lesender Quellzugriff</p>
            <h2 id="hld-import-title">HLD-Altbestand importieren</h2>
          </div>
          <button type="button" onClick={onClose}>
            Schließen
          </button>
        </div>
        <p>
          Das Archiv wird ausschließlich im Speicher analysiert und niemals
          verändert.
        </p>
        <button
          type="button"
          onClick={() => void waehleArchiv()}
          disabled={busy}
        >
          HLD-Archiv auswählen
        </button>
        {analyse && (
          <>
            <label className="hld-search">
              Held suchen
              <input
                value={suche}
                onChange={(event) => setSuche(event.target.value)}
              />
            </label>
            <div className="hld-entry-list">
              {eintraege.map((eintrag) => (
                <article key={eintrag.eintragsname} className="hld-entry">
                  <div>
                    <strong>
                      {eintrag.anzeigename ?? eintrag.eintragsname}
                    </strong>
                    <small>
                      {eintrag.regelsysteme.join(", ") ||
                        "Regelsystem unbekannt"}{" "}
                      · XML {eintrag.xml_version ?? "unbekannt"}
                    </small>
                    {eintrag.meldung && <p>{eintrag.meldung}</p>}
                  </div>
                  <button
                    type="button"
                    disabled={!eintrag.importierbar || busy}
                    onClick={() => void importiere(eintrag.eintragsname)}
                  >
                    Importieren
                  </button>
                </article>
              ))}
            </div>
          </>
        )}
        {fehler && (
          <p className="form-error" role="alert">
            {fehler}
          </p>
        )}
      </section>
    </div>
  );
}

interface LegacyShellProps {
  altbestand: HldAltbestand;
  datei: HeldendateisitzungDto;
  appInfo: AppInfoDto | null;
  themeMode: ThemeMode;
  onThemeChange: (mode: ThemeMode) => void;
  busy: boolean;
  error: HeldendateiaktionsfehlerDto | null;
  onOpen: () => Promise<void>;
  onSave: () => Promise<boolean>;
  onSaveAs: () => Promise<boolean>;
  onImport: () => void;
  onDismissError: () => void;
  onUpdated: (antwort: HeldendateiaktionDto) => boolean;
}

function LegacyShell({
  altbestand,
  datei,
  appInfo,
  themeMode,
  onThemeChange,
  busy,
  error,
  onOpen,
  onSave,
  onSaveAs,
  onImport,
  onDismissError,
  onUpdated,
}: LegacyShellProps) {
  const [bereich, setBereich] = useState(
    altbestand.bereiche[0]?.id ?? "technik",
  );
  const [editorFehler, setEditorFehler] = useState<string | null>(null);
  const aktualisieren = async (aenderung: HldAenderung) => {
    try {
      const antwort = await invoke<HeldendateiaktionDto>(
        "aktualisiere_hld_altbestand",
        { aenderung },
      );
      if (antwort.status === "fehler") setEditorFehler(antwort.fehler.meldung);
      else {
        setEditorFehler(null);
        onUpdated(antwort);
      }
    } catch (error) {
      setEditorFehler(fehlermeldung(error));
    }
  };
  const aktiveIds = new Set(
    altbestand.bereiche.find((wert) => wert.id === bereich)?.knoten_ids ?? [],
  );
  return (
    <main className="wizard-app legacy-app">
      <header className="topbar">
        <div className="brand-block">
          <span className="brand-mark" aria-hidden="true">
            H
          </span>
          <div>
            <p className="eyebrow">{appInfo?.name ?? "Heldenprogramm"}</p>
            <h1>HLD-Altbestand</h1>
          </div>
        </div>
        <dl className="runtime-meta">
          <div>
            <dt>Modus</dt>
            <dd>Ohne Regelprüfung</dd>
          </div>
          <div>
            <dt>Quelle</dt>
            <dd>{altbestand.herkunft.archivdateiname}</dd>
          </div>
        </dl>
        <div className="file-controls">
          <span className="file-name">
            {datei.dateiname ?? "Importierter Altbestand"}
            {datei.ungespeichert && <strong> · Ungespeichert</strong>}
          </span>
          <div className="file-buttons">
            <button type="button" onClick={onImport}>
              HLD importieren
            </button>
            <button type="button" onClick={() => void onOpen()}>
              Öffnen
            </button>
            <button type="button" disabled={busy} onClick={() => void onSave()}>
              Speichern
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={() => void onSaveAs()}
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
      {(error || editorFehler) && (
        <section className="file-alert" role="alert">
          <p>{error?.meldung ?? editorFehler}</p>
          <button
            type="button"
            onClick={() => {
              onDismissError();
              setEditorFehler(null);
            }}
          >
            Schließen
          </button>
        </section>
      )}
      <div className="legacy-grid">
        <nav className="step-nav" aria-label="Altbestandsbereiche">
          <p className="nav-heading">Bereiche</p>
          {altbestand.bereiche.map((wert) => (
            <button
              key={wert.id}
              className="step-button"
              data-active={bereich === wert.id}
              type="button"
              onClick={() => setBereich(wert.id)}
            >
              <span className="step-copy">
                <strong>{wert.titel}</strong>
                <small>{wert.knoten_ids.length} XML-Bereiche</small>
              </span>
            </button>
          ))}
          <button
            className="step-button"
            data-active={bereich === "technik"}
            type="button"
            onClick={() => setBereich("technik")}
          >
            <span className="step-copy">
              <strong>Technischer Baum</strong>
              <small>Vollständiger Inhalt</small>
            </span>
          </button>
        </nav>
        <section className="step-workspace">
          <p className="eyebrow">Editierbarer Altbestand</p>
          <h2>
            {bereich === "technik"
              ? "Technischer XML-Baum"
              : altbestand.bereiche.find((wert) => wert.id === bereich)?.titel}
          </h2>
          <p>
            Änderungen werden nur in der neuen Heldendatei gespeichert. Herkunft
            und Importbericht bleiben unveränderlich.
          </p>
          <XmlTreeEditor
            knoten={altbestand.xml_baum}
            filter={bereich === "technik" ? null : aktiveIds}
            onChange={aktualisieren}
            root
          />
        </section>
        <aside className="status-sidebar">
          <section className="results-panel">
            <div className="panel-heading">
              <div>
                <p className="eyebrow">Import</p>
                <h2>Bericht</h2>
              </div>
              <span className="result-total">
                {altbestand.importbericht.length}
              </span>
            </div>
            <div className="result-list">
              {altbestand.importbericht.map((eintrag, index) => (
                <article
                  className={`result-card severity-${eintrag.schweregrad}`}
                  key={`${eintrag.code}-${index}`}
                >
                  <div className="result-heading">
                    <span>{eintrag.schweregrad}</span>
                    <code>{eintrag.code}</code>
                  </div>
                  <p>{eintrag.meldung}</p>
                  <code>{eintrag.xml_pfad}</code>
                  {eintrag.quellwert && <pre>{eintrag.quellwert}</pre>}
                </article>
              ))}
            </div>
          </section>
        </aside>
      </div>
    </main>
  );
}

function XmlTreeEditor({
  knoten,
  filter,
  onChange,
  root = false,
  parentId,
  index = 0,
  siblingCount = 1,
}: {
  knoten: XmlKnoten;
  filter: Set<string> | null;
  onChange: (aenderung: HldAenderung) => Promise<void>;
  root?: boolean;
  parentId?: string;
  index?: number;
  siblingCount?: number;
}) {
  const [neuesAttribut, setNeuesAttribut] = useState("");
  if (
    filter &&
    !filter.has(knoten.id) &&
    knoten.inhalt.art === "element" &&
    !knoten.inhalt.kinder.some((kind) => filter.has(kind.id))
  )
    return null;
  const positionsaktionen = !root && parentId && (
    <span className="xml-position-actions">
      <button
        type="button"
        disabled={index === 0}
        onClick={() =>
          void onChange({
            art: "knoten-verschieben",
            knoten_id: knoten.id,
            neues_eltern_id: parentId,
            position: index - 1,
          })
        }
      >
        Nach oben
      </button>
      <button
        type="button"
        disabled={index >= siblingCount - 1}
        onClick={() =>
          void onChange({
            art: "knoten-verschieben",
            knoten_id: knoten.id,
            neues_eltern_id: parentId,
            position: index + 1,
          })
        }
      >
        Nach unten
      </button>
    </span>
  );
  if (knoten.inhalt.art !== "element") {
    const inhalt = knoten.inhalt;
    return (
      <div className="xml-leaf">
        <span>{inhalt.art}</span>
        {"wert" in inhalt && (
          <textarea
            defaultValue={inhalt.wert}
            onBlur={(event) => {
              if (event.target.value !== inhalt.wert)
                void onChange({
                  art: "text-aendern",
                  knoten_id: knoten.id,
                  wert: event.target.value,
                });
            }}
          />
        )}
        {!root && (
          <button
            type="button"
            onClick={() =>
              void onChange({ art: "knoten-entfernen", knoten_id: knoten.id })
            }
          >
            Entfernen
          </button>
        )}
        {positionsaktionen}
      </div>
    );
  }
  const inhalt = knoten.inhalt;
  return (
    <details className="xml-node" open={root || !!filter}>
      <summary>&lt;{inhalt.name.lokal}&gt;</summary>
      <div className="xml-attributes">
        {inhalt.attribute.map((attribut) => (
          <label
            key={`${attribut.name.namensraum ?? ""}:${attribut.name.lokal}`}
          >
            {attribut.name.lokal}
            <input
              defaultValue={attribut.wert}
              onBlur={(event) => {
                if (event.target.value !== attribut.wert)
                  void onChange({
                    art: "attribut-aendern",
                    knoten_id: knoten.id,
                    name: attribut.name,
                    wert: event.target.value,
                  });
              }}
            />
            <button
              type="button"
              aria-label={`${attribut.name.lokal} entfernen`}
              onClick={() =>
                void onChange({
                  art: "attribut-entfernen",
                  knoten_id: knoten.id,
                  name: attribut.name,
                })
              }
            >
              ×
            </button>
          </label>
        ))}
        <label>
          Neues Attribut
          <input
            value={neuesAttribut}
            placeholder="name"
            onChange={(event) => setNeuesAttribut(event.target.value)}
          />
          <button
            type="button"
            disabled={!neuesAttribut.trim()}
            onClick={() => {
              void onChange({
                art: "attribut-aendern",
                knoten_id: knoten.id,
                name: { lokal: neuesAttribut.trim(), namensraum: null },
                wert: "",
              });
              setNeuesAttribut("");
            }}
          >
            Hinzufügen
          </button>
        </label>
      </div>
      <div className="xml-children">
        {inhalt.kinder.map((kind, kindIndex) => (
          <XmlTreeEditor
            key={kind.id}
            knoten={kind}
            filter={filter}
            onChange={onChange}
            parentId={knoten.id}
            index={kindIndex}
            siblingCount={inhalt.kinder.length}
          />
        ))}
      </div>
      {!root && (
        <button
          type="button"
          onClick={() =>
            void onChange({ art: "knoten-entfernen", knoten_id: knoten.id })
          }
        >
          Knoten entfernen
        </button>
      )}
      {positionsaktionen}
      <button
        type="button"
        onClick={() =>
          void onChange({
            art: "knoten-einfuegen",
            eltern_id: knoten.id,
            position: inhalt.kinder.length,
            knoten: {
              id: `neu-${knoten.id}-${inhalt.kinder.length}-text`,
              inhalt: { art: "text", wert: "" },
            },
          })
        }
      >
        Textknoten hinzufügen
      </button>
      <button
        type="button"
        onClick={() =>
          void onChange({
            art: "knoten-einfuegen",
            eltern_id: knoten.id,
            position: inhalt.kinder.length,
            knoten: {
              id: `neu-${knoten.id}-${inhalt.kinder.length}-element`,
              inhalt: {
                art: "element",
                name: { lokal: "neu", namensraum: null },
                attribute: [],
                kinder: [],
              },
            },
          })
        }
      >
        Elementknoten hinzufügen
      </button>
    </details>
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
  onImport: () => void;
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
  onImport,
  onSave,
  onSaveAs,
  onRecover,
  onDismissError,
  onDismissRecovery,
  onWizardUpdate,
  onDraftGuard,
}: WizardShellProps) {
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
  const formularstruktur =
    formularentwurf?.schritt === "paketauswahl"
      ? JSON.stringify({
          bereich: formularentwurf.auswahl.bereich,
          eintrag: formularentwurf.auswahl.eintrag,
          varianten: formularentwurf.auswahl.varianten,
        })
      : "";
  useEffect(() => {
    if (
      !(
        formularentwurf?.schritt === "kampfwertaufteilung" ||
        (formularentwurf?.schritt === "paketauswahl" &&
          formularentwurf.auswahl.eintrag)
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
  }, [formularentwurf, formularstruktur, formularBasisrevision]);
  const passendeVorschau =
    paketvorschau?.entwurf === JSON.stringify(formularentwurf) &&
    paketvorschau?.basisrevision === snapshot.sitzungsrevision
      ? paketvorschau.snapshot
      : null;
  const angezeigtesFormular =
    paketvorschau &&
    (formularentwurf?.schritt === "kampfwertaufteilung"
      ? passendeVorschau !== null
      : paketvorschau?.formularstruktur === formularstruktur) &&
    paketvorschau?.basisrevision === snapshot.sitzungsrevision
      ? paketvorschau.snapshot.schritte[activeIndex].formular
      : activeStep.formular;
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
      if (formularentwurf.schritt === "paketauswahl") {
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
        const formular = vorschau.snapshot.schritte[activeIndex].formular;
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
        const verluste = vorschau.snapshot.verworfene_folgeentscheidungen;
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

  useLayoutEffect(() => {
    onDraftGuard(
      paketwechselBusy ? async () => false : darfFormularVerlassen,
      formularGeaendert || paketwechselBusy,
    );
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
                void darfFormularVerlassen().then((ok) => {
                  if (ok) onImport();
                })
              }
              disabled={busy || wizardBusy}
            >
              HLD importieren
            </button>
            <button
              type="button"
              onClick={() =>
                void uebernehmeFormular(true).then((ok) => ok && onSave())
              }
              disabled={busy || wizardBusy}
            >
              Speichern
            </button>
            <button
              type="button"
              onClick={() =>
                void uebernehmeFormular(true).then((ok) => ok && onSaveAs())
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
              entwurf={snapshot.heldenentwurf}
              aussehen={
                (passendeVorschau ?? (!formularGeaendert ? snapshot : null))
                  ?.heldenentwurf.aussehen ?? null
              }
              draft={formularentwurf}
              onChange={aktualisiereEntwurf}
              renderSource={(source) => <SourceReference source={source} />}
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
          {(formularentwurf?.schritt === "kampfwertaufteilung" ||
            (formularentwurf?.schritt === "paketauswahl" &&
              formularentwurf.auswahl.eintrag)) &&
            snapshot.sitzungsrevision &&
            !passendeVorschau &&
            !vorschauFehler && <p role="status">Vorschau wird berechnet …</p>}
          {formularentwurf?.schritt === "paketauswahl" && passendeVorschau && (
            <section className="paket-vorschau" aria-label="Auswahlvorschau">
              <h3>Vorschau</h3>
              <p>
                GP-Saldo nach Übernahme:{" "}
                {passendeVorschau.heldenentwurf.gp_konto.saldo}
              </p>
              {passendeVorschau.verworfene_folgeentscheidungen.map((v, i) => (
                <p key={i}>{v.meldung}</p>
              ))}
              {passendeVorschau.pruefergebnisse
                .filter((p) => p.schritt === activeStep.schritt)
                .map(({ ergebnis }, i) => (
                  <ResultCard key={i} result={ergebnis} compact />
                ))}
            </section>
          )}
          {formularentwurf?.schritt === "kampfwertaufteilung" &&
            passendeVorschau && (
              <section
                className="paket-vorschau"
                aria-label="Prüfung der Kampfwertaufteilung"
              >
                {passendeVorschau.pruefergebnisse
                  .filter((p) => p.schritt === activeStep.schritt)
                  .map(({ ergebnis }, i) => (
                    <ResultCard key={i} result={ergebnis} compact />
                  ))}
              </section>
            )}
          {(formularentwurf?.schritt === "paketauswahl" ||
            formularentwurf?.schritt === "kampfwertaufteilung") &&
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
