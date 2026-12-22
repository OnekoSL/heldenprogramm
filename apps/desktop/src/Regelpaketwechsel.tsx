import { useEffect, useState } from "react";
import { Channel, invoke } from "@tauri-apps/api/core";
import type {
  HeldendateiaktionDto,
  HeldendateisitzungDto,
  RegelpaketoptionDto,
  RegelpaketwechselDto,
  WizardSnapshotDto,
} from "@heldenprogramm/contracts";
import { save } from "./nativeDialogs";

function meldung(error: unknown): string {
  if (typeof error === "object" && error !== null && "meldung" in error)
    return String(error.meldung);
  return error instanceof Error ? error.message : String(error);
}

export function Regelpaketwechsel({
  snapshot,
  onBack,
  onUpdate,
  onBusyChange,
}: {
  snapshot: WizardSnapshotDto;
  onBack: () => void;
  onUpdate: (snapshot: WizardSnapshotDto, datei: HeldendateisitzungDto) => void;
  onBusyChange?: (busy: boolean) => void;
}) {
  const [optionen, setOptionen] = useState<RegelpaketoptionDto[] | null>(null);
  const [suche, setSuche] = useState("");
  const [stand, setStand] = useState<[number, number] | null>(null);
  const [vorschau, setVorschau] = useState<RegelpaketwechselDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [fehler, setFehler] = useState<string | null>(null);
  useEffect(() => {
    onBusyChange?.(busy);
    return () => onBusyChange?.(false);
  }, [busy, onBusyChange]);
  useEffect(() => {
    let aktiv = true;
    const fortschritt = new Channel<[number, number]>((wert) => {
      if (aktiv) setStand(wert);
    });
    void invoke<RegelpaketoptionDto[]>("regelpaketoptionen", { fortschritt })
      .then((liste) => {
        const sortierung = new Intl.Collator("de", { numeric: true });
        if (aktiv)
          setOptionen(
            [...liste].sort((a, b) =>
              sortierung.compare(
                b.referenz.paket_version,
                a.referenz.paket_version,
              ),
            ),
          );
      })
      .catch((error: unknown) => {
        if (aktiv) setFehler(meldung(error));
      });
    return () => {
      aktiv = false;
    };
  }, []);

  async function vergleichen(ziel: RegelpaketoptionDto) {
    setBusy(true);
    setFehler(null);
    setVorschau(null);
    try {
      setVorschau(
        await invoke<RegelpaketwechselDto>("vorschau_regelpaketwechsel", {
          ziel,
          basisrevision: snapshot.sitzungsrevision,
        }),
      );
    } catch (error) {
      setFehler(meldung(error));
    } finally {
      setBusy(false);
    }
  }

  async function uebernehmen() {
    if (!vorschau || busy) return;
    setBusy(true);
    setFehler(null);
    try {
      const pfad = await save({
        title: "Held mit geändertem Regelpaket als neue Datei speichern",
        defaultPath: `held-${vorschau.ziel.referenz.paket_version}.held.json`,
        filters: [{ name: "Heldendatei", extensions: ["held.json"] }],
      });
      if (!pfad) return;
      const klein = pfad.toLocaleLowerCase("de-DE");
      const neuerPfad = klein.endsWith(".held.json")
        ? pfad
        : `${klein.endsWith(".json") ? pfad.slice(0, -5) : pfad}.held.json`;
      const antwort = await invoke<HeldendateiaktionDto>(
        "uebernehme_regelpaketwechsel",
        {
          ziel: vorschau.ziel,
          basisrevision: vorschau.basisrevision,
          neuerPfad,
        },
      );
      if (antwort.status === "bereit" && antwort.dokument.art === "wizard") {
        onUpdate(antwort.dokument.snapshot, antwort.datei);
        onBack();
      } else if (antwort.status !== "bereit") setFehler(antwort.fehler.meldung);
    } catch (error) {
      setFehler(meldung(error));
    } finally {
      setBusy(false);
    }
  }

  const suchtext = suche.trim().toLowerCase();
  const treffer = optionen?.filter(
    (option) =>
      option.referenz.paket_version.toLowerCase().includes(suchtext) ||
      option.dateiname.toLowerCase().includes(suchtext),
  );
  return (
    <main className="regelpaketwechsel">
      <header>
        <h1>Regelpaket wechseln</h1>
        <button type="button" disabled={busy} onClick={onBack}>
          Abbrechen
        </button>
      </header>
      <p>
        Aktuelles Paket: {snapshot.paket_version}. Die Vorschau verändert den
        Helden nicht. Übernehmen speichert den neu berechneten Helden in einer
        neuen Datei.
      </p>
      {fehler && <p role="alert">{fehler}</p>}
      {optionen === null && !fehler && (
        <p role="status">
          {stand
            ? `Lese Paket ${stand[0]} von ${stand[1]} …`
            : "Verfügbare Paketversionen werden gesucht …"}
        </p>
      )}
      {optionen?.length === 0 && (
        <p>
          Im eingerichteten Regelpaketverzeichnis liegt kein anderes passendes
          Paket.
        </p>
      )}
      {optionen && optionen.length > 0 && (
        <fieldset disabled={busy}>
          <legend>Verfügbares Regelpaket wählen</legend>
          {optionen.length > 10 && (
            <label>
              Version oder Dateiname
              <input
                type="search"
                value={suche}
                onChange={(e) => setSuche(e.target.value)}
              />
            </label>
          )}
          {treffer?.length === 0 && (
            <p role="status">Keine passende Version gefunden.</p>
          )}
          <div className="regelpaket-liste">
            {treffer?.map((option) => (
              <button
                key={option.dateiname}
                type="button"
                aria-pressed={option.dateiname === vorschau?.ziel.dateiname}
                onClick={() => void vergleichen(option)}
              >
                {option.referenz.paket_version} · {option.dateiname}
              </button>
            ))}
          </div>
        </fieldset>
      )}
      {busy && <p role="status">Regelpaketwechsel wird geprüft …</p>}
      {vorschau && (
        <section aria-label="Vergleichsvorschau">
          <h2>
            {vorschau.bisher.paket_version} →{" "}
            {vorschau.ziel.referenz.paket_version}
          </h2>
          <p>
            Verbleibende GP: {snapshot.heldenentwurf.gp_konto.saldo} →{" "}
            {vorschau.snapshot.heldenentwurf.gp_konto.saldo}
          </p>
          {vorschau.erneute_freigaben > 0 && (
            <p>
              {vorschau.erneute_freigaben} Freigabe(n) benötigen eine erneute
              Bestätigung.
            </p>
          )}
          {vorschau.snapshot.verworfene_folgeentscheidungen.length > 0 && (
            <div>
              <h3>Entfallende Eingaben</h3>
              <ul>
                {vorschau.snapshot.verworfene_folgeentscheidungen.map(
                  (v, i) => (
                    <li key={i}>
                      {v.anzeig_name}: {v.meldung}
                    </li>
                  ),
                )}
              </ul>
            </div>
          )}
          <h3>Neu berechnete Unterschiede</h3>
          {vorschau.differenzen.length === 0 && (
            <p>Keine Änderungen an den Werten und Entscheidungen.</p>
          )}
          {vorschau.differenzen.map((d) => (
            <details key={d.bereich}>
              <summary>{d.bereich}</summary>
              <div className="regelpaket-vergleich">
                <section>
                  <h4>Bisher</h4>
                  <pre>{d.vorher}</pre>
                </section>
                <section>
                  <h4>Neues Paket</h4>
                  <pre>{d.nachher}</pre>
                </section>
              </div>
            </details>
          ))}
          <h3>Anforderungen im neuen Paket</h3>
          <ul>
            {vorschau.snapshot.pruefergebnisse.map((p, i) => (
              <li key={i}>{p.ergebnis.meldung}</li>
            ))}
          </ul>
          <button
            type="button"
            disabled={busy}
            onClick={() => void uebernehmen()}
          >
            Übernehmen und als neue Datei speichern
          </button>
        </section>
      )}
    </main>
  );
}
