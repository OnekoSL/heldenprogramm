import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { McpStatusDto } from "@heldenprogramm/contracts";

export function KiSteuerung() {
  const [status, setStatus] = useState<McpStatusDto>({
    aktiv: false,
    konfiguration: null,
  });
  const statusAenderungsfolge = useRef(0);
  const [busy, setBusy] = useState(false);
  const [fehler, setFehler] = useState<string | null>(null);
  useEffect(() => {
    let aktiv = true;
    let unlisten: (() => void) | undefined;
    const statusAenderungsfolgeBeimAbruf = statusAenderungsfolge.current;
    void listen<McpStatusDto>("mcp-status-geaendert", ({ payload }) => {
      if (aktiv) setStatus(payload);
    })
      .then((stop) => {
        if (aktiv) unlisten = stop;
        else stop();
      })
      .catch(() => undefined);
    void Promise.resolve()
      .then(() => invoke<McpStatusDto>("mcp_status"))
      .then((antwort) => {
        if (
          aktiv &&
          antwort &&
          statusAenderungsfolgeBeimAbruf === statusAenderungsfolge.current
        )
          setStatus(antwort);
      })
      .catch(() => undefined);
    return () => {
      aktiv = false;
      unlisten?.();
    };
  }, []);

  const umschalten = async () => {
    setBusy(true);
    setFehler(null);
    statusAenderungsfolge.current += 1;
    try {
      setStatus(
        await invoke<McpStatusDto>(
          status.aktiv ? "mcp_trennen" : "mcp_starten",
        ),
      );
    } catch (error) {
      setFehler(error instanceof Error ? error.message : String(error));
    } finally {
      setBusy(false);
    }
  };

  return (
    <details className="ki-steuerung">
      <summary>KI-Steuerung · {status.aktiv ? "Aktiv" : "Aus"}</summary>
      <p>
        Die KI kann den geöffneten Helden lesen, Änderungen prüfen und geprüfte
        Änderungen übernehmen. Speichern erfolgt weiterhin über die
        Dateifunktionen.
      </p>
      <button type="button" onClick={() => void umschalten()} disabled={busy}>
        {status.aktiv ? "KI-Verbindung trennen" : "KI-Steuerung aktivieren"}
      </button>
      {status.konfiguration && (
        <label>
          Verbindungseinstellungen für deine KI-Anwendung
          <textarea
            readOnly
            rows={10}
            value={status.konfiguration}
            onFocus={(event) => event.currentTarget.select()}
          />
          <span>
            Benötigt Node.js 24. Die Einstellungen gelten bis zum Trennen,
            Dateiwechsel oder Schließen des Programms. Sie enthalten den Zugang
            zu dieser Sitzung.
          </span>
        </label>
      )}
      {fehler && <p role="alert">{fehler}</p>}
    </details>
  );
}
