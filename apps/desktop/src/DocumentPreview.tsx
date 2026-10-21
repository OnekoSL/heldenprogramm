import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type {
  Ausgabeabschnitt,
  AusgabeaktionDto,
  AusgabeauftragDto,
  AusgabeoptionenDto,
  AusgabestatusDto,
  PdfSpeicherzielDto,
} from "@heldenprogramm/contracts";
import { message, save } from "./nativeDialogs";
import "./DocumentPreview.css";

import { DEFAULT_OUTPUT_OPTIONS, outputError } from "./outputModel";
const TITLES: Record<Ausgabeabschnitt, string> = {
  stammdaten: "Stammdaten",
  talente: "Talente",
  kampf: "Kampf",
  besitz: "Besitz",
};

function PageImage({
  job,
  number,
  width,
  onError,
}: {
  job: string;
  number: number;
  width: number;
  onError: (e: unknown) => void;
}) {
  const [image, setImage] = useState<{ key: string; url: string } | null>(null);
  const key = `${job}:${number}:${width}`;
  const errorHandler = useRef(onError);
  useEffect(() => {
    errorHandler.current = onError;
  });
  useEffect(() => {
    let active = true;
    let url: string | null = null;
    void invoke<ArrayBuffer>("ausgabeseite", {
      id: job,
      nummer: number,
      breite: width,
    })
      .then((bytes) => {
        if (!active) return;
        url = URL.createObjectURL(
          new Blob([new Uint8Array(bytes)], { type: "image/png" }),
        );
        setImage({ key, url });
      })
      .catch((e: unknown) => {
        if (active) errorHandler.current(e);
      });
    return () => {
      active = false;
      if (url) URL.revokeObjectURL(url);
    };
  }, [job, number, width, key]);
  return image?.key === key ? (
    <img src={image.url} alt={`PDF-Seite ${number}`} />
  ) : (
    <span role="status">Seite {number} wird geladen …</span>
  );
}

export function DocumentPreview({
  options,
  onOptions,
  onBack,
  heroRevision,
}: {
  options: AusgabeoptionenDto;
  onOptions: (o: AusgabeoptionenDto) => void;
  onBack: () => void;
  heroRevision: string;
}) {
  const [job, setJob] = useState<AusgabeauftragDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [action, setAction] = useState(false);
  const [info, setInfo] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [page, setPage] = useState(1);
  const [zoom, setZoom] = useState("page");
  const [showSettings, setShowSettings] = useState(window.innerWidth >= 800);
  const [size, setSize] = useState({ width: 800, height: 900 });
  const [renderedHero, setRenderedHero] = useState<string | null>(null);
  const viewport = useRef<HTMLDivElement>(null);
  const currentId = useRef<string | null>(null);
  const generation = useRef(0);
  const alive = useRef(true);
  const stale =
    !job ||
    renderedHero !== heroRevision ||
    JSON.stringify(job.optionen) !== JSON.stringify(options);
  const available = !!job && !stale && !busy && !action;

  const refresh = async () => {
    const run = ++generation.current;
    setBusy(true);
    setJob(null);
    setError(null);
    setInfo("Druckdaten und PDF werden erzeugt …");
    const hero = heroRevision;
    if (currentId.current)
      await invoke("freigeben_ausgabe", { id: currentId.current }).catch(
        () => undefined,
      );
    try {
      const id = await invoke<string>("starte_ausgabe", { optionen: options });
      if (!alive.current || run !== generation.current) {
        await invoke("freigeben_ausgabe", { id });
        return;
      }
      currentId.current = id;
      while (alive.current && run === generation.current) {
        const status = await invoke<AusgabestatusDto>("ausgabestatus", { id });
        if (!alive.current || run !== generation.current) return;
        if (status.status === "bereit") {
          setJob(status.auftrag);
          setRenderedHero(hero);
          setPage(1);
          setInfo(`${status.auftrag.seiten.length} Seiten bereit.`);
          break;
        }
        if (status.status === "fehler") throw status.fehler;
        setInfo(status.phase);
        await new Promise((resolve) => setTimeout(resolve, 250));
      }
    } catch (e: unknown) {
      if (alive.current && run === generation.current) setError(outputError(e));
    } finally {
      if (alive.current && run === generation.current) setBusy(false);
    }
  };
  const initialRefresh = useRef(refresh);
  useEffect(() => {
    alive.current = true;
    void initialRefresh.current();
    return () => {
      alive.current = false;
      if (currentId.current)
        void invoke("freigeben_ausgabe", { id: currentId.current }).catch(
          () => undefined,
        );
    };
  }, []);
  useEffect(() => {
    const element = viewport.current;
    if (!element) return;
    const observer = new ResizeObserver(([entry]) =>
      setSize({
        width: entry.contentRect.width,
        height: entry.contentRect.height,
      }),
    );
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  const storePdf = async () => {
    if (!available || !job) return;
    setAction(true);
    setError(null);
    try {
      let path = await save({
        title: "PDF speichern",
        defaultPath: job.dateiname,
        filters: [{ name: "PDF-Dokument", extensions: ["pdf"] }],
      });
      if (!path) return;
      if (!path.toLowerCase().endsWith(".pdf")) path += ".pdf";
      const target = await invoke<PdfSpeicherzielDto>("pdf_speicherziel", {
        id: job.id,
        pfad: path,
      });
      let overwrite = false;
      if (target.vorhanden) {
        overwrite =
          (await message(`Die Datei „${path}“ ersetzen?`, {
            title: "PDF überschreiben",
            kind: "warning",
            buttons: {
              yes: "Ersetzen",
              no: "Nicht ersetzen",
              cancel: "Abbrechen",
            },
          })) === "Yes";
        if (!overwrite) return;
      }
      await invoke<AusgabeaktionDto>("pdf_speichern", {
        id: job.id,
        token: target.token,
        ueberschreiben: overwrite,
      });
      setInfo("PDF gespeichert. Die Heldendatei wurde nicht verändert.");
    } catch (e: unknown) {
      setError(outputError(e));
    } finally {
      setAction(false);
    }
  };
  const print = async () => {
    if (!available || !job) return;
    setAction(true);
    setError(null);
    setInfo(
      "Windows-Druckdialog geöffnet. Bitte A4 und tatsächliche Größe verwenden.",
    );
    try {
      const result = await invoke<AusgabeaktionDto>("pdf_drucken", {
        id: job.id,
      });
      setInfo(
        result === "an-windows-uebergeben"
          ? "Druckauftrag an Windows übergeben."
          : "Druck abgebrochen.",
      );
    } catch (e: unknown) {
      setError(outputError(e));
    } finally {
      setAction(false);
    }
  };
  useEffect(() => {
    const handler = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "p") {
        event.preventDefault();
        void print();
      }
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  });
  const update = (o: AusgabeoptionenDto) => {
    onOptions(o);
    setError(null);
  };
  const reorder = (index: number, delta: number) => {
    const items = [...options.abschnitte];
    [items[index], items[index + delta]] = [items[index + delta], items[index]];
    update({ ...options, abschnitte: items });
  };
  const selected = job?.seiten[page - 1];
  const baseWidth = ((selected?.breite_mm ?? 210) / 25.4) * 96;
  const baseHeight = ((selected?.hoehe_mm ?? 297) / 25.4) * 96;
  const factor =
    zoom === "width"
      ? (size.width - 40) / baseWidth
      : zoom === "page"
        ? Math.min(
            (size.width - 40) / baseWidth,
            (size.height - 40) / baseHeight,
          )
        : Number(zoom) / 100;
  const width = Math.max(100, baseWidth * Math.max(0.1, factor));
  const imageWidth = Math.max(
    100,
    Math.min(
      3400,
      Math.ceil((width * Math.min(window.devicePixelRatio || 1, 2)) / 100) *
        100,
    ),
  );
  const thumbStart = Math.floor((page - 1) / 8) * 8;
  return (
    <main className="document-preview" aria-label="Druckvorschau">
      <header className="preview-toolbar">
        <button type="button" onClick={onBack} disabled={action}>
          Zurück zum Helden
        </button>
        <h1>Druckvorschau</h1>
        <button
          type="button"
          aria-expanded={showSettings}
          aria-controls="preview-settings"
          onClick={() => setShowSettings(!showSettings)}
        >
          Optionen und Seiten
        </button>
        <button
          type="button"
          onClick={() => void refresh()}
          disabled={busy || action || !options.abschnitte.length}
        >
          Vorschau aktualisieren
        </button>
        <button
          type="button"
          onClick={() => void storePdf()}
          disabled={!available}
        >
          PDF speichern
        </button>
        <button
          type="button"
          onClick={() => void print()}
          disabled={!available}
        >
          Drucken …
        </button>
        {(busy || action) && (
          <button
            type="button"
            onClick={() =>
              currentId.current &&
              void invoke("abbrechen_ausgabe", { id: currentId.current })
            }
          >
            Abbrechen
          </button>
        )}
      </header>
      <div className="preview-messages" aria-live="polite">
        {stale && !busy && (
          <p>
            Vorschau nicht aktuell. Bitte vor Speichern oder Drucken
            aktualisieren.
          </p>
        )}
        {info && <p role="status">{info}</p>}
        {error && <p role="alert">{error}</p>}
      </div>
      <div className="preview-body">
        <aside
          id="preview-settings"
          hidden={!showSettings}
          className="preview-settings"
          aria-label="Ausgabeoptionen"
        >
          <fieldset disabled={action || busy}>
            <legend>Abschnitte und Reihenfolge</legend>
            {options.abschnitte.map((s, i) => (
              <div className="preview-section" key={s}>
                <label>
                  <input
                    type="checkbox"
                    checked
                    disabled={options.abschnitte.length === 1}
                    onChange={() =>
                      update({
                        ...options,
                        abschnitte: options.abschnitte.filter((v) => v !== s),
                      })
                    }
                  />
                  {TITLES[s]}
                </label>
                <button
                  type="button"
                  aria-label={`${TITLES[s]} nach oben`}
                  disabled={i === 0}
                  onClick={() => reorder(i, -1)}
                >
                  ↑
                </button>
                <button
                  type="button"
                  aria-label={`${TITLES[s]} nach unten`}
                  disabled={i === options.abschnitte.length - 1}
                  onClick={() => reorder(i, 1)}
                >
                  ↓
                </button>
              </div>
            ))}
            {DEFAULT_OUTPUT_OPTIONS.abschnitte
              .filter((s) => !options.abschnitte.includes(s))
              .map((s) => (
                <label key={s}>
                  <input
                    type="checkbox"
                    checked={false}
                    onChange={() =>
                      update({
                        ...options,
                        abschnitte: [...options.abschnitte, s],
                      })
                    }
                  />
                  {TITLES[s]}
                </label>
              ))}
            {!options.abschnitte.length && (
              <p role="alert">Mindestens einen Kernabschnitt wählen.</p>
            )}
          </fieldset>
          <fieldset disabled={action || busy}>
            <legend>Ergänzungen</legend>
            <label>
              <input
                type="checkbox"
                checked={options.dokument.hintergrund}
                onChange={(e) =>
                  update({
                    ...options,
                    dokument: {
                      ...options.dokument,
                      hintergrund: e.target.checked,
                    },
                  })
                }
              />
              Hintergrundanhang
            </label>
            <label>
              <input
                type="checkbox"
                checked={options.pdf.quellenanhang}
                onChange={(e) =>
                  update({
                    ...options,
                    pdf: { ...options.pdf, quellenanhang: e.target.checked },
                  })
                }
              />
              Ausführliche Quellen
            </label>
            <label>
              <input
                type="checkbox"
                checked={options.pdf.seitenprofil === "duplex"}
                onChange={(e) =>
                  update({
                    ...options,
                    pdf: {
                      ...options.pdf,
                      seitenprofil: e.target.checked ? "duplex" : "einseitig",
                    },
                  })
                }
              />
              Duplexränder
            </label>
            <p>
              Beidseitigen Druck zusätzlich im Windows-Druckdialog einstellen.
            </p>
            <label>
              Ausgabedatum (optional)
              <input
                type="date"
                value={options.dokument.ausgabedatum ?? ""}
                onChange={(e) =>
                  update({
                    ...options,
                    dokument: {
                      ...options.dokument,
                      ausgabedatum: e.target.value || null,
                    },
                  })
                }
              />
            </label>
          </fieldset>
          {job && (
            <nav aria-label="PDF-Seiten" className="preview-thumbnails">
              {job.seiten.slice(thumbStart, thumbStart + 8).map((s) => (
                <button
                  type="button"
                  key={s.nummer}
                  aria-current={page === s.nummer ? "page" : undefined}
                  onClick={() => setPage(s.nummer)}
                >
                  <PageImage
                    job={job.id}
                    number={s.nummer}
                    width={200}
                    onError={(e) => setError(outputError(e))}
                  />
                  <span>Seite {s.nummer}</span>
                </button>
              ))}
            </nav>
          )}
        </aside>
        <section className="preview-document" aria-label="PDF-Ansicht">
          <div className="preview-navigation">
            <button
              type="button"
              disabled={!job || page <= 1}
              onClick={() => setPage(page - 1)}
            >
              Vorherige
            </button>
            <label>
              Seite{" "}
              <input
                aria-label="Seitennummer"
                type="number"
                min={1}
                max={job?.seiten.length ?? 1}
                value={page}
                onChange={(e) =>
                  setPage(
                    Math.max(
                      1,
                      Math.min(
                        job?.seiten.length ?? 1,
                        Number(e.target.value) || 1,
                      ),
                    ),
                  )
                }
              />
            </label>
            <span>von {job?.seiten.length ?? 0}</span>
            <button
              type="button"
              disabled={!job || page >= job.seiten.length}
              onClick={() => setPage(page + 1)}
            >
              Nächste
            </button>
            <label>
              Zoom{" "}
              <select value={zoom} onChange={(e) => setZoom(e.target.value)}>
                <option value="page">Ganze Seite</option>
                <option value="width">Seitenbreite</option>
                {[50, 75, 100, 125, 150, 175, 200].map((n) => (
                  <option value={n} key={n}>
                    {n} %
                  </option>
                ))}
              </select>
            </label>
          </div>
          <div className="preview-viewport" ref={viewport}>
            {job && (
              <div
                className="preview-paper"
                style={{ width, minHeight: (width * baseHeight) / baseWidth }}
              >
                <PageImage
                  job={job.id}
                  number={page}
                  width={imageWidth}
                  onError={(e) => setError(outputError(e))}
                />
              </div>
            )}
          </div>
        </section>
      </div>
    </main>
  );
}
