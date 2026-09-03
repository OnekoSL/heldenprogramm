# TODO

Diese Liste ist die operative Quelle für beide Repositories. Die Roadmap bleibt
ergebnisorientiert; Statusänderungen finden hier statt.

## Arbeitsregeln

- Status: `backlog`, `ready`, `in-progress`, `blocked`, `done`
- Priorität: `P0` kritisch, `P1` wichtig, `P2` später
- Präfixe: `FND`, `DATA`, `CORE`, `UI`, `IO`, `QA`, `REL`
- Höchstens ein Eintrag darf gleichzeitig `in-progress` sein.
- `done` bleibt als Verlauf erhalten.
- Ein Eintrag wird erst `done`, wenn sein Akzeptanzkriterium überprüft wurde.

## Aufgaben

| ID          | Status        | Prio | Meilenstein | Repository | Abhängigkeiten                 | Aufgabe und Akzeptanzkriterium                                                                                                                                                                                                           |
| ----------- | ------------- | ---: | ----------- | ---------- | ------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `FND-001`   | `done`        |   P0 | M0          | beide      | –                              | Code- und Regel-Repository initialisieren und Ignore-Regeln setzen. Erfüllt, wenn beide Git-Wurzeln getrennt sind und PDFs, HLD-Dateien, Buildartefakte sowie generierte Regelpakete ignoriert werden.                                   |
| `FND-002`   | `done`        |   P0 | M0          | Code       | `FND-001`                      | Roadmap, TODO, README und Architekturentscheidungen für Stack, Repository-Grenzen und Rechteprüfung anlegen. Erfüllt, wenn alle Dokumente intern konsistent verlinkt sind.                                                               |
| `FND-003`   | `done`        |   P0 | M0          | Code       | `FND-001`                      | Tauri-/React-/Rust-Workspace mit `pnpm`, Vite und Cargo einrichten. Erfüllt, wenn die leere Windows-App im Entwicklungsmodus startet und der Produktionsbuild erzeugt wird.                                                              |
| `FND-004`   | `done`        |   P0 | M0          | Code       | `FND-003`                      | Qualitätsgates für TypeScript, Rust-Formatierung, Clippy, Unit-Tests, Schema-Prüfung und Tauri-Build einrichten. Erfüllt, wenn ein dokumentierter Gesamtcheck lokal fehlschlägt, sobald eines der Gates rot ist.                         |
| `DATA-001`  | `done`        |   P0 | M1          | Regeln     | `FND-001`                      | Bestehende Markdown-Spezifikation unverändert versionieren und Quellen-/ID-Konventionen automatisiert prüfen. Erfüllt, wenn Links, Regel-IDs und Quellenmarker maschinell geprüft werden.                                                |
| `DATA-002`  | `done`        |   P0 | M1          | beide      | `CORE-001`                     | YAML-Schema für Rassen, Kulturen, Professionen, Merkmale, Sonderfertigkeiten und Regelreferenzen definieren. Erfüllt, wenn gültige Beispiele akzeptiert und fehlende Pflichtfelder, unbekannte Typen und ungültige IDs abgelehnt werden. |
| `DATA-003`  | `done`        |   P0 | M1          | beide      | `DATA-002`                     | Deterministischen YAML→JSON-Regelpaket-Build erstellen. Erfüllt, wenn Manifest, Paketversion, Schemaversion und Prüfsumme erzeugt werden und zwei Builds bytegleich sind.                                                                |
| `DATA-004`  | `done`        |   P0 | M3          | Regeln     | `DATA-002`, `DATA-003`         | Referenzpfad und QA-001-Regeldatenausschnitt formal übersetzen. Erfüllt, wenn der Referenzpfad sowie alle von den 172 Fachfällen benötigten Katalogwerte und transitiven Ziele validieren.                                               |
| `DATA-005A` | `in-progress` |   P1 | M6          | beide      | `DATA-004`, `REL-001`          | Vollständigen weltlichen Talentkatalog aus WdS/WdH samt intrinsischer Regelmechanik formal übersetzen. Erfüllt, wenn Schema v3, Quelleninventar, Vollständigkeitsgate und das deterministische Paket `0.2.0-alpha.0` geprüft sind.       |
| `DATA-005B` | `backlog`     |   P1 | M6          | beide      | `DATA-005A`                    | Vollständigen Zauberkatalog als eigenes Arbeitspaket erfassen. Erfüllt, wenn Quelleninventar, Regeldaten, Referenzen und deterministischer Paketbau vollständig geprüft sind.                                                            |
| `DATA-005C` | `backlog`     |   P1 | M6          | beide      | `DATA-005B`                    | Vollständigen Liturgiekatalog als eigenes Arbeitspaket erfassen. Erfüllt, wenn Quelleninventar, Regeldaten, Referenzen und deterministischer Paketbau vollständig geprüft sind.                                                          |
| `DATA-005D` | `backlog`     |   P1 | M6          | beide      | `DATA-005C`                    | Vollständigen Ritualkatalog als eigenes Arbeitspaket erfassen. Erfüllt, wenn Quelleninventar, Regeldaten, Referenzen und deterministischer Paketbau vollständig geprüft sind.                                                            |
| `CORE-001`  | `done`        |   P0 | M1          | Code       | `FND-003`                      | Rust-Domänenmodell aus der Fachspezifikation implementieren und TypeScript-Verträge daraus erzeugen. Erfüllt, wenn ein Vertragscheck Abweichungen zwischen beiden Seiten erkennt.                                                        |
| `CORE-002`  | `done`        |   P0 | M2          | Code       | `CORE-001`, `DATA-003`         | Reine Regel-Engine für Paketauflösung, GP/AP-Buchungen, Berechnungen und Prüfergebnisse bauen. Erfüllt, wenn dieselben Eingaben deterministisch dasselbe Ergebnis liefern.                                                               |
| `CORE-003`  | `done`        |   P0 | M2          | Code       | `CORE-002`                     | Abhängige Entscheidungen bei Rücksprüngen neu berechnen. Erfüllt, wenn ungültige Folgeentscheidungen sichtbar entfernt und im Prüfergebnis erklärt werden.                                                                               |
| `IO-001`    | `done`        |   P0 | M1          | Code       | `CORE-001`                     | JSON-Format mit `format_version`, Regelpaket-Referenz und Migrationen implementieren. Erfüllt, wenn aktuelle und ältere Testdateien geladen und auf das aktuelle Format migriert werden.                                                 |
| `IO-002`    | `done`        |   P0 | M4          | Code       | `IO-001`                       | Atomare Speicherung und Sicherung der letzten gültigen Datei implementieren. Erfüllt, wenn ein simulierter Schreibabbruch die vorherige Datei unverändert lässt.                                                                         |
| `UI-001`    | `done`        |   P0 | M3          | Code       | `CORE-002`, `FND-003`          | Wizard-Shell, Schrittstatus, GP/AP-Salden und Fehlerübersicht erstellen. Erfüllt, wenn jeder Schritt erreichbar ist und Blockaden verständlich angezeigt werden.                                                                         |
| `UI-002`    | `done`        |   P0 | M3          | beide      | `UI-001`, `DATA-004`, `IO-002` | Referenzhelden vollständig durch zwölf Schritte führen und wieder öffnen. Erfüllt, wenn der gespeicherte Held nach Neustart identisch validiert wird.                                                                                    |
| `IO-003`    | `done`        |   P1 | M4          | beide      | `IO-001`                       | Lesenden HLD-Importer für ZIP/XML entwickeln. Erfüllt, wenn Originale unverändert bleiben, Herkunft und Prüfsumme protokolliert und nicht abgebildete Inhalte gemeldet werden.                                                           |
| `QA-001`    | `done`        |   P0 | M2          | beide      | `CORE-002`, `DATA-004`         | Prüffälle aus `05-beispiele-und-prueffaelle.md` als Rust-Tests übernehmen. Erfüllt, wenn jeder übernommene Fall seine ursprüngliche Test-ID behält.                                                                                      |
| `QA-002`    | `done`        |   P0 | M5          | beide      | `QA-001`, `UI-002`             | Schema-, Referenz-, Rundungs-, Konten-, Eigenschafts- und UI-End-to-End-Tests ergänzen. Erfüllt, wenn der Gesamtcheck alle v0.1-Abnahmekriterien abdeckt.                                                                                |
| `QA-003`    | `done`        |   P1 | M4          | beide      | `IO-003`                       | Synthetische HLD-Fixtures für gültige, beschädigte und unbekannte Inhalte erstellen. Erfüllt, wenn keine persönlichen Daten enthalten sind und alle Importfehler reproduzierbar getestet werden.                                         |
| `REL-001`   | `done`        |   P1 | M5          | beide      | `QA-002`                       | Reproduzierbaren Windows-Build und private v0.1-Abnahme dokumentieren. Erfüllt, wenn ein frischer Checkout allein mit der Anleitung gebaut und geprüft werden kann.                                                                      |
| `REL-002`   | `blocked`     |   P2 | später      | beide      | externe Rechteklärung          | Öffentliche Code-Lizenz, Fanprojekt-Kennzeichnung und Freigabe der Regeldaten klären. Erfüllt erst nach dokumentierter rechtlicher beziehungsweise ausdrücklicher Rechtefreigabe vor jeder öffentlichen Verteilung.                      |

## Nächster Eintrag

`DATA-005A` erweitert als aktiver nächster Eintrag die private Datenbasis um den
vollständigen weltlichen Talentkatalog. `REL-002` bleibt bis zur ausdrücklichen
Rechte- und Veröffentlichungsfreigabe blockiert.
