import type { ReactNode } from "react";
import type {
  Eigenschaft,
  Heldenentwurf,
  Quellenreferenz,
  WizardAenderungDto,
  WizardFormularDto,
  WizardKatalogoptionDto,
  WizardWurfanforderungDto,
} from "@heldenprogramm/contracts";

const EIGENSCHAFTEN: Eigenschaft[] = [
  "MU",
  "KL",
  "IN",
  "CH",
  "FF",
  "GE",
  "KO",
  "KK",
];

function CatalogChoice({
  option,
  renderSource,
}: {
  option: WizardKatalogoptionDto;
  renderSource: (source: Quellenreferenz) => ReactNode;
}) {
  return (
    <article className="catalog-choice">
      <span>
        <strong>{option.anzeig_name}</strong>
        <small>{option.id}</small>
      </span>
      {renderSource(option.quelle)}
    </article>
  );
}

function sichereZufallszahl(maximum: number): number {
  const bereich = 0x1_0000_0000;
  const grenze = bereich - (bereich % maximum);
  const wert = new Uint32Array(1);
  do crypto.getRandomValues(wert);
  while (wert[0] >= grenze);
  return (wert[0] % maximum) + 1;
}

function WuerfelFelder({
  anforderung,
  werte,
  onChange,
}: {
  anforderung: WizardWurfanforderungDto;
  werte: number[];
  onChange: (werte: number[]) => void;
}) {
  return (
    <fieldset className="dice-group">
      <legend>{anforderung.titel}</legend>
      <p>
        {anforderung.anzahl}W{anforderung.seiten}
        {anforderung.bonus ? ` + ${anforderung.bonus}` : ""}
      </p>
      <div className="dice-inputs">
        {Array.from({ length: anforderung.anzahl }, (_, index) => (
          <label key={index}>
            Wurf {index + 1}
            <input
              type="number"
              min={1}
              max={anforderung.seiten}
              value={werte[index] ?? ""}
              onChange={(event) => {
                const neu = [...werte];
                neu[index] = Number(event.target.value);
                onChange(neu);
              }}
            />
          </label>
        ))}
        <button
          type="button"
          onClick={() =>
            onChange(
              Array.from({ length: anforderung.anzahl }, () =>
                sichereZufallszahl(anforderung.seiten),
              ),
            )
          }
        >
          Würfeln
        </button>
      </div>
    </fieldset>
  );
}

export function WizardStepForm({
  formular,
  entwurf,
  draft,
  onChange,
  renderSource,
}: {
  formular: WizardFormularDto;
  entwurf: Heldenentwurf;
  draft: WizardAenderungDto | null;
  onChange: (draft: WizardAenderungDto) => void;
  renderSource: (source: Quellenreferenz) => ReactNode;
}) {
  if (!draft || formular.typ === "abschluss") {
    return (
      <section className="completion-summary">
        <h3>Abschlussprüfung</h3>
        <p>
          Status: <strong>{entwurf.status}</strong>
        </p>
        <p>
          GP-Saldo: {entwurf.gp_konto.saldo} · AP-Saldo:{" "}
          {entwurf.ap_konto?.saldo ?? "noch nicht verfügbar"}
        </p>
      </section>
    );
  }
  if (formular.typ === "konzept" && draft.schritt === "konzept")
    return (
      <div className="wizard-form">
        <label>
          Rolle
          <input
            value={draft.rolle}
            onChange={(e) => onChange({ ...draft, rolle: e.target.value })}
          />
        </label>
        <label>
          Geschlecht
          <select
            value={draft.geschlecht}
            onChange={(e) =>
              onChange({
                ...draft,
                geschlecht: e.target.value as typeof draft.geschlecht,
              })
            }
          >
            <option value="weiblich">Weiblich</option>
            <option value="maennlich">Männlich</option>
            <option value="divers">Divers</option>
          </select>
        </label>
        <label className="wide-field">
          Notizen
          <textarea
            value={draft.notizen ?? ""}
            onChange={(e) =>
              onChange({ ...draft, notizen: e.target.value || null })
            }
          />
        </label>
      </div>
    );
  if (formular.typ === "rasse" && draft.schritt === "rasse")
    return (
      <div className="wizard-form">
        <CatalogChoice option={formular.option} renderSource={renderSource} />
        {formular.wuerfe.map((wurf) => (
          <WuerfelFelder
            key={wurf.id}
            anforderung={wurf}
            werte={draft.wuerfe[wurf.id] ?? []}
            onChange={(werte) =>
              onChange({
                ...draft,
                wuerfe: { ...draft.wuerfe, [wurf.id]: werte },
              })
            }
          />
        ))}
      </div>
    );
  if (formular.typ === "kultur" && draft.schritt === "kultur")
    return (
      <div className="wizard-form">
        <CatalogChoice option={formular.option} renderSource={renderSource} />
        <label>
          Pflichtwahl „Fernkampf“
          <select
            value={draft.fertigkeit}
            onChange={(e) => onChange({ ...draft, fertigkeit: e.target.value })}
          >
            {formular.fernkampf_optionen.map((option) => (
              <option key={option.id} value={option.id}>
                {option.anzeig_name}
              </option>
            ))}
          </select>
        </label>
        <p className="form-help">
          Für den Referenzhelden wird ein Punkt auf Armbrust übernommen.
        </p>
      </div>
    );
  if (formular.typ === "profession" && draft.schritt === "profession")
    return (
      <div className="wizard-form">
        <CatalogChoice option={formular.option} renderSource={renderSource} />
        <p className="form-help">
          Weitere Professionen und Varianten folgen in einem späteren
          Arbeitspaket.
        </p>
      </div>
    );
  if (
    formular.typ === "eigenschaften-und-sozialstatus" &&
    draft.schritt === "eigenschaften-und-sozialstatus"
  ) {
    const summe = Object.values(draft.basiswerte).reduce(
      (sum, wert) => sum + (wert ?? 0),
      0,
    );
    return (
      <div className="wizard-form property-grid">
        {EIGENSCHAFTEN.map((id) => (
          <label key={id}>
            {id}
            <input
              type="number"
              min={formular.minimum}
              max={formular.maximum}
              value={draft.basiswerte[id] ?? ""}
              onChange={(e) =>
                onChange({
                  ...draft,
                  basiswerte: {
                    ...draft.basiswerte,
                    [id]: Number(e.target.value),
                  },
                })
              }
            />
          </label>
        ))}
        <label>
          Sozialstatus
          <input
            type="number"
            min={1}
            value={draft.sozialstatus}
            onChange={(e) =>
              onChange({ ...draft, sozialstatus: Number(e.target.value) })
            }
          />
        </label>
        <output>
          Eigenschaftssumme: <strong>{summe}</strong>
        </output>
      </div>
    );
  }
  if (
    formular.typ === "vor-nachteile-und-sonderfertigkeiten" &&
    draft.schritt === "vor-nachteile-und-sonderfertigkeiten"
  )
    return (
      <div className="wizard-form">
        <label className="check-field">
          <input
            type="checkbox"
            checked={draft.veteran}
            onChange={(e) => onChange({ ...draft, veteran: e.target.checked })}
          />
          {formular.veteran_option.anzeig_name}
        </label>
        <label>
          Gebildet (Stufe)
          <input
            type="number"
            min={0}
            value={draft.gebildet ?? ""}
            onChange={(e) =>
              onChange({
                ...draft,
                gebildet: e.target.value === "" ? null : Number(e.target.value),
              })
            }
          />
        </label>
        <div className="wide-field source-row">
          {renderSource(formular.veteran_option.quelle)}
          {renderSource(formular.gebildet_option.quelle)}
        </div>
        <p className="form-help">
          Automatische Merkmale und Sonderfertigkeiten werden vom Regelpaket
          berechnet.
        </p>
      </div>
    );
  if (
    formular.typ === "start-ap-fertigkeiten-zauber-und-alter" &&
    draft.schritt === "start-ap-fertigkeiten-zauber-und-alter"
  ) {
    const frei = draft.alterswahl.art === "frei";
    const ergebnisse =
      draft.alterswahl.art === "gewuerfelt" ? draft.alterswahl.ergebnisse : [];
    return (
      <div className="wizard-form">
        <div className="radio-row">
          <label>
            <input
              type="radio"
              checked={frei}
              onChange={() =>
                onChange({
                  ...draft,
                  alterswahl: { art: "frei", alter: formular.minimum },
                })
              }
            />
            Alter frei wählen
          </label>
          <label>
            <input
              type="radio"
              checked={!frei}
              onChange={() =>
                onChange({
                  ...draft,
                  alterswahl: { art: "gewuerfelt", ergebnisse: [] },
                })
              }
            />
            Alter würfeln
          </label>
        </div>
        {frei ? (
          <label>
            Grundalter
            <input
              type="number"
              min={formular.minimum}
              max={formular.maximum}
              value={
                draft.alterswahl.art === "frei"
                  ? draft.alterswahl.alter
                  : formular.minimum
              }
              onChange={(e) =>
                onChange({
                  ...draft,
                  alterswahl: { art: "frei", alter: Number(e.target.value) },
                })
              }
            />
          </label>
        ) : (
          <WuerfelFelder
            anforderung={formular.wurf}
            werte={ergebnisse}
            onChange={(werte) =>
              onChange({
                ...draft,
                alterswahl: { art: "gewuerfelt", ergebnisse: werte },
              })
            }
          />
        )}
        <p>
          Start-AP:{" "}
          <strong>
            {entwurf.ap_konto?.startwert ?? "wird nach Übernahme berechnet"}
          </strong>
        </p>
        <div className="wide-field">
          {renderSource(formular.grundgruppe.quelle)}
        </div>
      </div>
    );
  }
  if (formular.typ === "persoenlichkeit" && draft.schritt === "persoenlichkeit")
    return (
      <div className="wizard-form">
        <label>
          Name
          <input
            required
            value={draft.name}
            onChange={(e) => onChange({ ...draft, name: e.target.value })}
          />
        </label>
        {(["aussehen", "hintergrund", "motivation"] as const).map((feld) => (
          <label className="wide-field" key={feld}>
            {feld[0].toUpperCase() + feld.slice(1)}
            <textarea
              value={draft[feld] ?? ""}
              onChange={(e) =>
                onChange({ ...draft, [feld]: e.target.value || null })
              }
            />
          </label>
        ))}
      </div>
    );
  const texte: Record<string, string> = {
    "abgeleitete-werte":
      "Abgeleitete Werte aus den bisherigen Angaben neu berechnen.",
    kampfwerte:
      "Für diesen Referenzpfad wird eine leere Kampfwertaufteilung bestätigt.",
    ausruestung:
      "Professionsausrüstung und Startkapital übernehmen; keine zusätzlichen Käufe.",
  };
  return (
    <div className="wizard-form confirmation-card">
      <p>{texte[formular.typ]}</p>
      <p>
        Mit „Übernehmen“ wird dieser Schritt bestätigt und vollständig in Rust
        neu ausgewertet.
      </p>
    </div>
  );
}
