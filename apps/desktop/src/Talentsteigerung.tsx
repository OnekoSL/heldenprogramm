import type {
  WizardAenderungDto,
  WizardTalentgrenzenDto,
  WizardLerntalentDto,
} from "@heldenprogramm/contracts";

export function Talentsteigerung({
  angebot,
  draft,
  onChange,
}: {
  angebot: WizardTalentgrenzenDto;
  draft: Extract<WizardAenderungDto, { alterswahl: unknown }>;
  onChange: (neu: WizardAenderungDto) => void;
}) {
  const wahl = draft.schritt === "talentwerte-steigern" ? draft.ziele : {};
  const gesperrt =
    draft.schritt !== "talentwerte-steigern" &&
    draft.schritt !== "start-ap-fertigkeiten-zauber-und-alter";
  const wert = (t: WizardLerntalentDto) => wahl[t.talent]?.ziel ?? t.wert;
  const belegt = angebot.talente.reduce(
    (n, t) => n + Number(wert(t) > t.start) - Number(t.wert > t.start),
    angebot.belegt,
  );
  function setzen(t: WizardLerntalentDto, ziel: number) {
    const ziele = { ...wahl };
    if (ziel === t.wert) delete ziele[t.talent];
    else ziele[t.talent] = { erwartet: t.wert, ziel };
    const alterswahl = draft.alterswahl;
    onChange(
      Object.keys(ziele).length
        ? { schritt: "talentwerte-steigern", alterswahl, ziele }
        : { schritt: "start-ap-fertigkeiten-zauber-und-alter", alterswahl },
    );
  }
  const felder = (liste: WizardLerntalentDto[], grundlage: boolean) => (
    <ul className="talentsteigerungen">
      {liste.map((t) => (
        <li key={t.talent}>
          <label>
            TaW für {t.name}
            <select
              value={wert(t)}
              disabled={
                !grundlage &&
                angebot.maximum > 0 &&
                belegt >= angebot.maximum &&
                wert(t) === t.start
              }
              onChange={(e) => setzen(t, Number(e.target.value))}
            >
              {t.ziele.map((z) => (
                <option key={z} value={z}>
                  {z}
                  {z === t.start
                    ? grundlage && z === 0
                      ? " (kein Kauf)"
                      : " (Paketwert)"
                    : ""}
                </option>
              ))}
            </select>
          </label>
          <small>
            {wert(t) > t.start
              ? `+${wert(t) - t.start} gegenüber Paketwert`
              : grundlage && t.start === 0
                ? "kein Kauf"
                : "Paketwert"}
            {t.ap > 0 && ` · bisher ${t.ap} AP`}
          </small>
        </li>
      ))}
    </ul>
  );
  return (
    <>
      {angebot.grundlagen?.length ? (
        <fieldset className="wide-field" disabled={gesperrt}>
          <legend>Benötigte Talentwerte</legend>
          <p>
            Hier kannst du fehlende Kenntnisse mit Start-AP bis zum benötigten
            Wert steigern. Für neue Spezialtalente ist die Aktivierung im Preis
            enthalten. Wähle den Ausgangswert, um den Kauf zurückzunehmen.
          </p>
          {felder(angebot.grundlagen, true)}
        </fieldset>
      ) : null}
      {angebot.talente.length > 0 && (
        <fieldset className="wide-field" disabled={gesperrt}>
          <legend>Körper- und Kampftalente</legend>
          {angebot.maximum > 0 ? (
            <p aria-live="polite">
              {angebot.merkmal} · {belegt} von {angebot.maximum} Talenten
              gesteigert. Beide Gruppen zählen zusammen. Wähle den Paketwert, um
              einen Platz freizugeben.
            </p>
          ) : (
            <p>Hier kannst du frühere Talentsteigerungen zurücknehmen.</p>
          )}
          {felder(angebot.talente, false)}
        </fieldset>
      )}
    </>
  );
}
