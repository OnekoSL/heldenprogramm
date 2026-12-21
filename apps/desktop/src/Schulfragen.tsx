type Antwort = {
  wert: boolean | null;
  onChange: (neu: boolean | null) => void;
};

export function Schulfrage({
  frage,
  wert,
  onChange,
}: Antwort & { frage: string }) {
  return (
    <label>
      {frage}
      <select
        value={wert == null ? "" : wert ? "ja" : "nein"}
        onChange={(e) =>
          onChange(e.target.value === "" ? null : e.target.value === "ja")
        }
      >
        <option value="">Noch offen</option>
        <option value="ja">Ja</option>
        <option value="nein">Nein</option>
      </select>
    </label>
  );
}

export function Schulstichtag({
  jahr,
  ereignis,
  wert,
  onChange,
}: Antwort & {
  jahr: number;
  ereignis: "Eröffnung" | "Schließung" | "Umsturz";
}) {
  // Das Formular speichert „nach Eröffnung“ bzw. „vor Schließung“.
  const zutreffend = ereignis === "Eröffnung" ? "nach" : "vor";
  const anders = zutreffend === "nach" ? "vor" : "nach";
  return (
    <label>
      Zeitpunkt des Abschlusses im Jahr {jahr} BF
      <select
        value={wert == null ? "" : wert ? zutreffend : anders}
        onChange={(e) =>
          onChange(e.target.value === "" ? null : e.target.value === zutreffend)
        }
      >
        <option value="">Zeitpunkt noch offen</option>
        <option value="vor">
          Vor {ereignis === "Umsturz" ? "dem" : "der"} {ereignis}
        </option>
        <option value="nach">
          Nach {ereignis === "Umsturz" ? "dem" : "der"} {ereignis}
        </option>
      </select>
    </label>
  );
}
