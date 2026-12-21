import type {
  Heldenentwurf,
  Namenslehre,
  Namenswahl,
  Konstruktionsthese,
} from "@heldenprogramm/contracts";

type Liste = "grundwissen" | "niedere" | "gehoernte";
const leer: Namenswahl = {
  grundwissen: {},
  integra: null,
  niedere: {},
  gehoernte: {},
  thesen: [],
};

export function NamenswahlFelder({
  lehre,
  wahl = leer,
  zauber,
  onChange,
}: {
  lehre: Namenslehre;
  wahl?: Namenswahl;
  zauber: Heldenentwurf["zauber"];
  onChange: (wahl: Namenswahl) => void;
}) {
  const namen = Object.entries(lehre.namen);
  const aendern = (daten: Partial<Namenswahl>) =>
    onChange({ ...wahl, ...daten });
  function liste(art: Liste, titel: string) {
    const werte = wahl[art];
    const setzen = (name: string, q: number) => {
      const neu = { ...werte };
      if (q) neu[name] = q;
      else delete neu[name];
      aendern({ [art]: neu });
    };
    return (
      <fieldset>
        <legend>
          {titel} · {Object.values(werte).reduce((a, b) => a + b, 0)}{" "}
          Qualitätspunkte
        </legend>
        {Object.entries(werte).map(([name, q]) => (
          <label key={name}>
            {name}
            <select
              aria-label={titel + " · Qualität " + name}
              value={q}
              onChange={(e) => setzen(name, Number(e.currentTarget.value))}
            >
              <option value={0}>Entfernen</option>
              {Array.from(
                { length: lehre.namen[name]?.maximum ?? q },
                (_, i) => (
                  <option key={i} value={i + 1}>
                    {i + 1}
                  </option>
                ),
              )}
            </select>
          </label>
        ))}
        <label>
          {titel} ergänzen
          <select
            value=""
            onChange={(e) => {
              if (e.currentTarget.value) setzen(e.currentTarget.value, 1);
            }}
          >
            <option value="">Namen wählen</option>
            {namen
              .filter(
                ([name, r]) =>
                  !(name in werte) &&
                  (art === "grundwissen"
                    ? r.verbreitung >= 4
                    : art === "niedere"
                      ? r.rang !== "gehoernt"
                      : r.rang !== "nieder"),
              )
              .map(([name, r]) => (
                <option key={name} value={name}>
                  {name} ·{" "}
                  {r.rang === "gehoernt"
                    ? "gehörnt"
                    : r.rang === "nieder"
                      ? "nieder"
                      : "beide Ränge"}{" "}
                  · V {r.verbreitung} · bis Q {r.maximum}
                </option>
              ))}
          </select>
        </label>
      </fieldset>
    );
  }
  const these = (i: number, werte: Partial<Konstruktionsthese>) =>
    aendern({
      thesen: wahl.thesen.map((t, j) => (i === j ? { ...t, ...werte } : t)),
    });
  return (
    <>
      <fieldset>
        <legend>Wahre Namen</legend>
        <p>
          Verteile die beiden Zauberwerte. Die Punkte aus Minor zählen nur für
          niedere Dämonen. V steht für Verbreitung, Q für Qualität.
        </p>
        <p>
          Invocatio Minor {zauber?.[lehre.minor]?.endwert ?? "–"} · Invocatio
          Maior {zauber?.[lehre.maior]?.endwert ?? "–"}
        </p>
        {liste("grundwissen", "Grundwissen")}
        <label>
          Invocatio Integra
          <select
            value={wahl.integra ?? ""}
            onChange={(e) =>
              aendern({ integra: e.currentTarget.value || null })
            }
          >
            <option value="">Bonus wählen</option>
            {namen
              .filter(
                ([name, r]) => name in wahl.grundwissen || r.verbreitung === 3,
              )
              .map(([name, r]) => (
                <option key={name} value={name}>
                  {name} ·{" "}
                  {name in wahl.grundwissen
                    ? "+2 bis höchstens Q " + r.maximum
                    : "neu mit Q 1"}
                </option>
              ))}
          </select>
        </label>
        <details>
          <summary>Zusätzliche Namen aus Besonderem Besitz</summary>
          <p>
            Wähle auch den Vorteil und den zugehörigen Besitz. Ergänze{" "}
            {lehre.niedere} niedere und {lehre.gehoernte} gehörnte Dämonen mit
            zusammen höchstens {lehre.gesamtqualitaet} Punkten. Jeder Name darf
            nur einmal vorkommen.
          </p>
          {liste("niedere", "Niedere Dämonen")}
          {liste("gehoernte", "Gehörnte Dämonen")}
        </details>
      </fieldset>
      {lehre.konstruktion.map((id) => {
        const z = zauber?.[id];
        if (!z?.aktiviert && !wahl.thesen.some((t) => t.zauber === id))
          return null;
        return (
          <fieldset key={id}>
            <legend>
              Konstruktionsthesen · {z?.katalog.anzeig_name ?? id}
            </legend>
            <p>
              Die Gesamtqualität darf den Zauberwert ({z?.endwert ?? 0}) nicht
              übersteigen. Stimme eigene Geschöpfe, Verbreitung und Qualität mit
              der Spielleitung ab.
            </p>
            {wahl.thesen.map(
              (t, i) =>
                t.zauber === id && (
                  <div key={i}>
                    <label>
                      Geschöpf
                      <input
                        value={t.name}
                        maxLength={80}
                        onChange={(e) =>
                          these(i, { name: e.currentTarget.value })
                        }
                      />
                    </label>
                    <label>
                      Verbreitung
                      <input
                        type="number"
                        min={4}
                        max={7}
                        value={t.verbreitung}
                        onChange={(e) =>
                          these(i, {
                            verbreitung: Number(e.currentTarget.value),
                          })
                        }
                      />
                    </label>
                    <label>
                      Qualität
                      <input
                        type="number"
                        min={1}
                        max={7}
                        value={t.qualitaet}
                        onChange={(e) =>
                          these(i, { qualitaet: Number(e.currentTarget.value) })
                        }
                      />
                    </label>
                    <button
                      type="button"
                      onClick={() =>
                        aendern({
                          thesen: wahl.thesen.filter((_, j) => i !== j),
                        })
                      }
                    >
                      These entfernen
                    </button>
                  </div>
                ),
            )}
            {lehre.vorlagen
              .filter((v) => v.zauber === id)
              .map((v) => (
                <button
                  type="button"
                  key={v.name}
                  onClick={() =>
                    aendern({
                      thesen: [...wahl.thesen, { ...v, qualitaet: 1 }],
                    })
                  }
                >
                  {v.name} ergänzen (bis Q {v.qualitaet})
                </button>
              ))}
            <button
              type="button"
              onClick={() =>
                aendern({
                  thesen: [
                    ...wahl.thesen,
                    { zauber: id, name: "", verbreitung: 4, qualitaet: 1 },
                  ],
                })
              }
            >
              These ergänzen
            </button>
          </fieldset>
        );
      })}
    </>
  );
}
