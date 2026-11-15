# ADR 0036: Lokale MCP-Steuerung der Heldensitzung

- Status: akzeptiert
- Datum: 2026-11-09

## Entscheidung

Die Desktop-Anwendung stellt nach ausdrücklicher Aktivierung in „KI-Steuerung“
drei MCP-Werkzeuge bereit: `held_lesen`, `aenderung_pruefen` und
`aenderung_uebernehmen`. Alle verwenden dieselbe `WizardSitzung`, dieselben
`WizardAenderungDto`-Transaktionen und dieselbe Rust-Regelberechnung wie die
Oberfläche. Das private Regelpaket wird nicht als Ganzes exportiert.

Ein mit esbuild gebündelter Node.js-24-Adapter verwendet das offizielle
TypeScript-MCP-SDK über stdio. Er verbindet sich pro Anfrage mit einem nur an
`127.0.0.1` gebundenen zufälligen TCP-Port der laufenden Anwendung. Ein pro
Aktivierung neu erzeugtes zufälliges Token authentifiziert jede Anfrage.
Die Verbindungseinstellungen werden nur in der Anwendung angezeigt; der Dienst
legt keine Zugangsdaten im Repository oder einer globalen Konfiguration ab.
Normale und private Tauri-Builds nehmen das Adapter-Bundle als Ressource auf.

Die Werkzeugschemas werden aus den bestehenden Rust-Eingabetypen mit schemars
erzeugt. Es gibt keinen zweiten fachlichen Änderungsvertrag in JavaScript.
Unbekannte Felder und Operationen werden abgewiesen. Die lokale Brücke begrenzt
Anfragen auf 512 KiB und gleichzeitig offene Verbindungen auf acht; der Adapter
begrenzt Antworten auf 32 MiB. Zeitüberschreitungen werden sichtbar gemeldet.

`aenderung_pruefen` verändert weder Held noch Revision, Dateibindung oder
Speicherzustand. Die Antwort enthält den vorausberechneten Snapshot mit
Regelmeldungen und entfernten Folgeentscheidungen sowie eine einmalige
Prüfungs-ID. Maximal 16 Prüfungen des aktuellen Bearbeitungsstands bleiben in
der Verbindung gespeichert. `aenderung_uebernehmen` akzeptiert ausschließlich
diese ID und prüft die gebundene Basisrevision erneut unter der vorhandenen
Sitzungssperre. Wiederholte oder veraltete Übernahmen scheitern ohne Mutation.
Der Adapter wiederholt fehlgeschlagene Anfragen nicht automatisch.

Ein erfolgreiches `bereit` bezeichnet eine technisch ausgeführte Transaktion.
Unvollständige oder fachlich beanstandete Entwürfe behalten ihre Prüfmeldungen;
die KI darf daraus keine Regelfreigabe ableiten. Würfelwerte und
Spielleiterentscheidungen sind ausdrückliche Eingaben und werden nicht erfunden.

Übernahmen senden ein Ereignis an die Oberfläche. Verspätete ältere Antworten
dürfen keinen neueren Snapshot ersetzen. Unveränderte Formulare folgen dem neuen
Stand; offene lokale Eingaben bleiben erhalten und behalten ihre ursprüngliche
Basisrevision. Die Oberfläche blockiert ihre veraltete Übernahme und bietet
das bewusste Neuladen des Formulars an.

Trennen wartet auf laufende Operationen, widerruft den Zugriff und löscht die
Prüfungen. Neu, Öffnen, Sicherung öffnen und HLD-Import trennen die Verbindung
vor dem Dokumentwechsel, auch wenn der anschließende Dateizugriff fehlschlägt.
Die KI hat in diesem ersten Schnitt keine Speicher-, Öffnen-, Import-, Druck-
oder Regelpaketwechselwerkzeuge. Übernahmen bleiben ungespeicherte Änderungen.

## Prüfung und Grenzen

Rust-Tests prüfen Transaktionen, Revisionskonflikte, Einmaligkeit,
Eingabegrenzen und Authentifizierung. Ein offizieller SDK-Client prüft den
gebündelten stdio-Adapter. React-Tests prüfen Synchronisierung und den Erhalt
offener Formulare. Die Windows-Abnahme steht in
[mcp-steuerung.md](../qa/mcp-steuerung.md).

Die Anwendung selbst bleibt offline nutzbar. Für den MCP-Adapter muss Node.js 24
installiert sein; der KI-Client und dessen Modellzugang bleiben separat.
Die angezeigte Konfiguration gilt nur für die aktuelle Aktivierung.

Grundlagen: [MCP-Werkzeuge](https://modelcontextprotocol.io/specification/2025-11-25/server/tools),
[MCP-Transporte](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports),
[offizielles TypeScript-SDK](https://ts.sdk.modelcontextprotocol.io/server).
