import { useImperativeHandle, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type {
  HeldendateiaktionDto,
  HldAenderung,
  HldAltbestand,
  XmlKnoten,
} from "@heldenprogramm/contracts";
import { Dokumentkopf, type EditorProps } from "./Dokumentkopf";
import { fehlermeldung } from "./nativeDialogs";

interface LegacyShellProps extends EditorProps {
  altbestand: HldAltbestand;
  onUpdated: (antwort: HeldendateiaktionDto) => boolean;
}

export function LegacyShell({
  altbestand,
  kopf,
  formularSchutz,
  hinweise,
  onUpdated,
}: LegacyShellProps) {
  const { herkunft } = altbestand;
  const [bereich, setBereich] = useState(
    altbestand.bereiche[0]?.id ?? "technik",
  );
  const [editorFehler, setEditorFehler] = useState<string | null>(null);

  // Die Änderung aus onBlur muss vor einer direkt anschließenden
  // Wiederherstellung, Speicherung oder Schließaktion in Rust angekommen sein.
  const laufend = useRef<Promise<boolean> | null>(null);
  const aendern = async (aenderung: HldAenderung) => {
    try {
      const antwort = await invoke<HeldendateiaktionDto>(
        "aktualisiere_hld_altbestand",
        { aenderung },
      );
      if (antwort.status === "fehler") {
        setEditorFehler(antwort.fehler.meldung);
        return false;
      }
      setEditorFehler(null);
      return onUpdated(antwort);
    } catch (error) {
      setEditorFehler(fehlermeldung(error));
      return false;
    }
  };
  const aktualisieren = async (aenderung: HldAenderung) => {
    const auftrag = laufend.current
      ? laufend.current.then(() => aendern(aenderung))
      : aendern(aenderung);
    laufend.current = auftrag;
    await auftrag;
    if (laufend.current === auftrag) laufend.current = null;
  };
  const eingabeAbschliessen = async () => {
    const feld = document.activeElement;
    if (feld instanceof HTMLElement && feld.closest(".legacy-grid"))
      feld.blur();
    return laufend.current ?? true;
  };
  useImperativeHandle(formularSchutz, () => eingabeAbschliessen);
  const aktiveIds = new Set(
    altbestand.bereiche.find((wert) => wert.id === bereich)?.knoten_ids ?? [],
  );
  return (
    <main className="wizard-app legacy-app">
      <Dokumentkopf
        {...kopf}
        titel="HLD-Altbestand"
        platzhalter="Importierter Altbestand"
        onSave={async () => (await eingabeAbschliessen()) && kopf.onSave()}
        onSaveAs={async () => (await eingabeAbschliessen()) && kopf.onSaveAs()}
        metadaten={
          <>
            <div>
              <dt>Modus</dt>
              <dd>Ohne Regelprüfung</dd>
            </div>
            <div>
              <dt>Quelle</dt>
              <dd>{altbestand.herkunft.archivdateiname}</dd>
            </div>
          </>
        }
      />
      {hinweise}
      {editorFehler && (
        <section className="file-alert" role="alert">
          <p>{editorFehler}</p>
          <button type="button" onClick={() => setEditorFehler(null)}>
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
              <dl className="hld-herkunft" aria-label="Herkunft">
                <dt>Archiv</dt>
                <dd>{herkunft.archivdateiname}</dd>
                <dt>SHA-256 des Archivs</dt>
                <dd>
                  <code>{herkunft.archiv_pruefsumme}</code>
                </dd>
                <dt>XML-Eintrag</dt>
                <dd>{herkunft.eintragsname}</dd>
                <dt>SHA-256 des Eintrags</dt>
                <dd>
                  <code>{herkunft.eintrag_pruefsumme}</code>
                </dd>
                <dt>XML-Version</dt>
                <dd>{herkunft.xml_version ?? "unbekannt"}</dd>
                <dt>Heldenkennung</dt>
                <dd>{herkunft.legacy_key}</dd>
                <dt>Regelsysteme</dt>
                <dd>{herkunft.regelsysteme.join(", ") || "unbekannt"}</dd>
              </dl>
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
