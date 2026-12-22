import { useId, useRef, useState } from "react";
import type { Heldenentwurf } from "@heldenprogramm/contracts";
import { namensstile } from "./namensstile";
import {
  namensvorschlaege,
  passenderStil,
  type Vornamen,
} from "./namensgenerator";

export function Heldenname({
  name,
  entwurf,
  onChange,
}: {
  name: string;
  entwurf: Pick<Heldenentwurf, "auswahlen" | "geschlecht">;
  onChange: (name: string) => void;
}) {
  const feld = useRef<HTMLInputElement>(null);
  const id = useId();
  const [stil, setStil] = useState(() => passenderStil(entwurf.auswahlen));
  const [vornamen, setVornamen] = useState<Vornamen>(
    entwurf.geschlecht === "weiblich" || entwurf.geschlecht === "maennlich"
      ? entwurf.geschlecht
      : "alle",
  );
  const [nurVorname, setNurVorname] = useState(false);
  const [vorschlaege, setVorschlaege] = useState<string[]>([]);
  const offen = vorschlaege.length > 0;

  function wuerfeln(neuerStil = stil, neueVornamen = vornamen) {
    setStil(neuerStil);
    setVornamen(neueVornamen);
    setVorschlaege(
      namensvorschlaege(neuerStil, neueVornamen, [name, ...vorschlaege]),
    );
  }

  function schliessen() {
    setVorschlaege([]);
    feld.current?.focus();
  }

  return (
    <div
      className="wide-field heldenname"
      onKeyDown={(e) => {
        if (offen && e.key === "Escape") schliessen();
      }}
    >
      <div className="namenszeile">
        <label>
          Name
          <input
            ref={feld}
            required
            value={name}
            onChange={(e) => onChange(e.target.value)}
          />
        </label>
        <button
          type="button"
          className="namensschalter"
          aria-expanded={offen}
          aria-controls={id}
          onClick={() => (offen ? schliessen() : wuerfeln())}
        >
          <svg
            width="20"
            height="20"
            viewBox="0 0 24 24"
            fill="currentColor"
            aria-hidden="true"
          >
            <rect
              x="2.5"
              y="2.5"
              width="19"
              height="19"
              rx="4"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.8"
            />
            <circle cx="7.5" cy="7.5" r="1.55" />
            <circle cx="16.5" cy="7.5" r="1.55" />
            <circle cx="12" cy="12" r="1.55" />
            <circle cx="7.5" cy="16.5" r="1.55" />
            <circle cx="16.5" cy="16.5" r="1.55" />
          </svg>
          Namensgenerator
        </button>
      </div>
      <section
        id={id}
        className="namensgenerator"
        hidden={!offen}
        aria-label="Namensgenerator"
      >
        <div className="namensoptionen">
          <label>
            Namensstil
            <select
              value={stil.titel}
              onChange={(e) => wuerfeln(namensstile[e.target.selectedIndex])}
            >
              {namensstile.map((s) => (
                <option key={s.titel}>{s.titel}</option>
              ))}
            </select>
          </label>
          <label>
            Vornamen
            <select
              value={vornamen}
              onChange={(e) => wuerfeln(stil, e.target.value as Vornamen)}
            >
              <option value="alle">Alle</option>
              <option value="weiblich">Weiblich</option>
              <option value="maennlich">Männlich</option>
            </select>
          </label>
          <label className="check-field">
            <input
              type="checkbox"
              checked={nurVorname}
              onChange={(e) => setNurVorname(e.target.checked)}
            />
            Nur Vorname
          </label>
        </div>
        <div
          className="namensvorschlaege"
          role="group"
          aria-label="Namen einsetzen"
          aria-live="polite"
        >
          {vorschlaege.map((vorschlag) => {
            const text = nurVorname ? vorschlag.split(" ")[0] : vorschlag;
            return (
              <button
                type="button"
                key={vorschlag}
                onClick={() => {
                  onChange(text);
                  schliessen();
                }}
              >
                {text}
              </button>
            );
          })}
        </div>
        <div className="namensaktionen">
          <span>Wähle einen Namen, um ihn einzusetzen.</span>
          <button type="button" onClick={() => wuerfeln()}>
            Neu würfeln
          </button>
        </div>
      </section>
    </div>
  );
}
