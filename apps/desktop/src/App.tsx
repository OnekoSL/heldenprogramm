import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type {
  AppInfoDto,
  HldAltbestand,
  HeldendateiaktionDto,
  HeldendateiaktionsfehlerDto,
  HeldendateisitzungDto,
  WizardInitialisierungDto,
  WizardAenderungsantwortDto,
  WizardSnapshotDto,
} from "@heldenprogramm/contracts";
import { fehlermeldung, message, open, save } from "./nativeDialogs";
import { useTheme } from "./theme";
import { HldImportDialog } from "./HldImportDialog";
import { LegacyShell } from "./LegacyShell";
import { WizardShell } from "./WizardShell";
import "./App.css";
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

function wizardStand(
  alt: Ladezustand,
  snapshot: WizardSnapshotDto,
  datei: HeldendateisitzungDto,
): Ladezustand {
  return alt.status === "ready" &&
    !istAktuellerWizardstand(snapshot, alt.snapshot)
    ? alt
    : { status: "ready", snapshot, datei };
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
  const formularSchutz = useRef<() => Promise<boolean>>(null);
  const { mode, waehleTheme } = useTheme();

  const initialisieren = () => {
    setLadezustand({ status: "loading" });
    void invoke<WizardInitialisierungDto>("initialisiere_wizard")
      .then((antwort) => {
        if (antwort.status === "bereit") {
          setLadezustand((alt) =>
            wizardStand(alt, antwort.snapshot, antwort.datei),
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
          return wizardStand(alt, payload.snapshot, payload.datei);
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
        setLadezustand((alt) => wizardStand(alt, snapshot, antwort.datei));
      } else if (antwort.dokument.art === "hld-altbestand") {
        istUngespeichert.current = antwort.datei.ungespeichert;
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
      ) {
        setWiederherstellung(null);
        setDateiGeneration((generation) => generation + 1);
      }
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

  const darfWechseln = async () => {
    if (aktionLaeuft) return false;
    if (formularSchutz.current && !(await formularSchutz.current()))
      return false;
    return darfVerwerfen();
  };

  useLayoutEffect(() => {
    schliessschutz.current = darfWechseln;
    istUngespeichert.current =
      (ladezustand.status === "ready" || ladezustand.status === "legacy") &&
      ladezustand.datei.ungespeichert;
  });

  const neuerHeld = async () => {
    if (!(await darfWechseln())) return;
    await fuehreAktionAus("erstelle_neuen_heldenentwurf");
  };

  const heldOeffnen = async () => {
    if (!(await darfWechseln())) return;
    const pfad = await open({
      title: "Held öffnen",
      multiple: false,
      directory: false,
      filters: [{ name: "Heldendatei", extensions: ["held.json"] }],
    });
    if (typeof pfad !== "string") return;
    await fuehreAktionAus("oeffne_heldendatei", { pfad }, pfad);
  };

  const importStarten = async () => {
    if (await darfWechseln()) setHldDialogOffen(true);
  };

  const sicherungOeffnen = async () => {
    // Seit dem Angebot können weitere Eingaben hinzugekommen sein.
    if (!wiederherstellung || !(await darfWechseln())) return;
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
          if (!(await schliessschutz.current())) return;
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
            starte diesen Stand über „RKP-Alpha60 starten.bat“. Der normale
            Starter benötigt das separate Paket Alpha.4.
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

  const hinweise = (
    <>
      {schliesshinweis}
      {aktionsfehler && (
        <section className="file-alert" role="alert">
          <div>
            <strong>Dateiaktion fehlgeschlagen</strong>
            <p>{aktionsfehler.meldung}</p>
            {aktionsfehler.pfaddetail && (
              <code>{aktionsfehler.pfaddetail}</code>
            )}
          </div>
          <button type="button" onClick={() => setAktionsfehler(null)}>
            Schließen
          </button>
        </section>
      )}
      {wiederherstellung && (
        <section className="file-alert recovery-alert" role="alert">
          <div>
            <strong>Sicherung verfügbar</strong>
            <p>
              {wiederherstellung.fehler.meldung} Die geprüfte Sicherung „
              {wiederherstellung.sicherungsname}“ kann als ungespeicherter
              Rettungsstand geöffnet werden.
            </p>
          </div>
          <div className="alert-actions">
            <button
              type="button"
              onClick={() => void sicherungOeffnen()}
              disabled={aktionLaeuft}
            >
              Sicherung öffnen
            </button>
            <button
              type="button"
              onClick={() => setWiederherstellung(null)}
              disabled={aktionLaeuft}
            >
              Abbrechen
            </button>
          </div>
        </section>
      )}
    </>
  );

  const kopf = {
    appInfo,
    datei: ladezustand.datei,
    busy: aktionLaeuft,
    themeMode: mode,
    onThemeChange: waehleTheme,
    onOpen: heldOeffnen,
    onSave: speichernAktuell,
    onSaveAs: speichernUnter,
    onImport: importStarten,
  };
  return (
    <>
      {ladezustand.status === "restricted" ? (
        <main className="setup-screen">
          {hinweise}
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
              <button
                type="button"
                disabled={aktionLaeuft}
                onClick={() => setHldDialogOffen(true)}
              >
                HLD importieren
              </button>
              <button
                type="button"
                disabled={aktionLaeuft}
                onClick={() => void heldOeffnen()}
              >
                Altbestand öffnen
              </button>
              <button
                type="button"
                disabled={aktionLaeuft}
                onClick={initialisieren}
              >
                Regelpaket erneut prüfen
              </button>
            </div>
          </section>
        </main>
      ) : ladezustand.status === "legacy" ? (
        <LegacyShell
          key={dateiGeneration}
          kopf={kopf}
          hinweise={hinweise}
          formularSchutz={formularSchutz}
          altbestand={ladezustand.altbestand}
          onUpdated={uebernehmeAntwort}
        />
      ) : (
        <WizardShell
          key={`${ladezustand.snapshot.heldenentwurf.id}:${dateiGeneration}`}
          snapshot={ladezustand.snapshot}
          kopf={kopf}
          hinweise={hinweise}
          formularSchutz={formularSchutz}
          onNew={neuerHeld}
          onWizardUpdate={(snapshot, datei) => {
            istUngespeichert.current = datei.ungespeichert;
            setLadezustand((alt) => wizardStand(alt, snapshot, datei));
          }}
        />
      )}
      {hldDialogOffen && (
        <HldImportDialog
          onClose={() => setHldDialogOffen(false)}
          onImported={(antwort) => {
            if (uebernehmeAntwort(antwort)) {
              setWiederherstellung(null);
              setDateiGeneration((generation) => generation + 1);
              setHldDialogOffen(false);
            }
          }}
        />
      )}
    </>
  );
}

export default App;
