# TODO

Diese Liste ist die operative Quelle für beide Repositories. Die Roadmap bleibt
ergebnisorientiert; Statusänderungen finden hier statt.

## Arbeitsregeln

- Status: `backlog`, `ready`, `in-progress`, `blocked`, `done`
- Priorität: `P0` kritisch, `P1` wichtig, `P2` später
- Präfixe: `FND`, `DATA`, `CORE`, `UI`, `IO`, `DOC`, `QA`, `REL`
- Höchstens ein Eintrag darf gleichzeitig `in-progress` sein.
- `done` bleibt als Verlauf erhalten.
- Ein Eintrag wird erst `done`, wenn sein Akzeptanzkriterium überprüft wurde.

## Aufgaben

CI-Betrieb ab 2026-11-15: Die Windows-Jobs verwenden getrennte lokale Runner
und persistente Build-Caches; die Linux-Jobs bleiben bei GitHub.
Die Zeitlimits betragen 90 Minuten für den Code-Gesamtcheck, 120 Minuten für
die private Windows-Abnahme und 90 Minuten für die Linux-Fachkonformität.
Der vollständige Prüfumfang bleibt verbindlich. Einrichtung und Betrieb sind
im [Windows-Runner-Handbuch](docs/windows-runner.md) dokumentiert.

| ID          | Status    | Prio | Meilenstein | Repository | Abhängigkeiten                                        | Aufgabe und Akzeptanzkriterium                                                                                                                                                                                                                                              |
| ----------- | --------- | ---: | ----------- | ---------- | ----------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `FND-001`   | `done`    |   P0 | M0          | beide      | –                                                     | Code- und Regel-Repository initialisieren und Ignore-Regeln setzen. Erfüllt, wenn beide Git-Wurzeln getrennt sind und PDFs, HLD-Dateien, Buildartefakte sowie generierte Regelpakete ignoriert werden.                                                                      |
| `FND-002`   | `done`    |   P0 | M0          | Code       | `FND-001`                                             | Roadmap, TODO, README und Architekturentscheidungen für Stack, Repository-Grenzen und Rechteprüfung anlegen. Erfüllt, wenn alle Dokumente intern konsistent verlinkt sind.                                                                                                  |
| `FND-003`   | `done`    |   P0 | M0          | Code       | `FND-001`                                             | Tauri-/React-/Rust-Workspace mit `pnpm`, Vite und Cargo einrichten. Erfüllt, wenn die leere Windows-App im Entwicklungsmodus startet und der Produktionsbuild erzeugt wird.                                                                                                 |
| `FND-004`   | `done`    |   P0 | M0          | Code       | `FND-003`                                             | Qualitätsgates für TypeScript, Rust-Formatierung, Clippy, Unit-Tests, Schema-Prüfung und Tauri-Build einrichten. Erfüllt, wenn ein dokumentierter Gesamtcheck lokal fehlschlägt, sobald eines der Gates rot ist.                                                            |
| `DATA-001`  | `done`    |   P0 | M1          | Regeln     | `FND-001`                                             | Bestehende Markdown-Spezifikation unverändert versionieren und Quellen-/ID-Konventionen automatisiert prüfen. Erfüllt, wenn Links, Regel-IDs und Quellenmarker maschinell geprüft werden.                                                                                   |
| `DATA-002`  | `done`    |   P0 | M1          | beide      | `CORE-001`                                            | YAML-Schema für Rassen, Kulturen, Professionen, Merkmale, Sonderfertigkeiten und Regelreferenzen definieren. Erfüllt, wenn gültige Beispiele akzeptiert und fehlende Pflichtfelder, unbekannte Typen und ungültige IDs abgelehnt werden.                                    |
| `DATA-003`  | `done`    |   P0 | M1          | beide      | `DATA-002`                                            | Deterministischen YAML→JSON-Regelpaket-Build erstellen. Erfüllt, wenn Manifest, Paketversion, Schemaversion und Prüfsumme erzeugt werden und zwei Builds bytegleich sind.                                                                                                   |
| `DATA-004`  | `done`    |   P0 | M3          | Regeln     | `DATA-002`, `DATA-003`                                | Referenzpfad und QA-001-Regeldatenausschnitt formal übersetzen. Erfüllt, wenn der Referenzpfad sowie alle von den 172 Fachfällen benötigten Katalogwerte und transitiven Ziele validieren.                                                                                  |
| `DATA-005A` | `done`    |   P1 | M6          | beide      | `DATA-004`, `REL-001`                                 | Vollständigen weltlichen Talentkatalog aus WdS/WdH samt intrinsischer Regelmechanik formal übersetzen. Erfüllt, wenn Schema v3, Quelleninventar, Vollständigkeitsgate und das deterministische Paket `0.2.0-alpha.0` geprüft sind.                                          |
| `DATA-005B` | `done`    |   P1 | M6          | beide      | `DATA-005A`                                           | Vollständigen LC2-Zauberkatalog mit 290 Zaubern und 439 Varianten erfassen. Erfüllt: Schema v4, Quelleninventar, Referenzen, Paket `0.2.0-alpha.1`, beide Gesamtchecks, 172 Fachfälle und sieben Windows-Abnahmeszenarien geprüft.                                          |
| `DATA-005C` | `done`    |   P1 | M6          | beide      | `DATA-005B`                                           | Vollständigen LL2-Liturgiekatalog mit 267 Liturgien/Segnungen, 80 Varianten und 26 Kultprofilen erfassen. Erfüllt: Schema v5, unabhängiges Quelleninventar, Paket `0.2.0-alpha.2`, beide Gesamtchecks, 172 Fachfälle und sieben Windows-Szenarien geprüft.                  |
| `DATA-005D` | `done`    |   P1 | M6          | beide      | `DATA-005C`                                           | Vollständigen WdZ2-/WdA2-Ritualkatalog mit 312 Ritualen/Zeichen und 122 Varianten erfassen. Erfüllt: Schema v6, unabhängiges Quelleninventar, Paket `0.2.0-alpha.3`, beide Gesamtchecks, 172 Fachfälle, neue Ritualprüfungen und sieben Windows-Szenarien geprüft.          |
| `DOC-001`   | `done`    |   P1 | M7          | beide      | `UI-002`, `IO-003`                                    | Acht offizielle Blätter und 42 tatsächliche JAR-Seiten abgeglichen; 930 Vorlagenfelder auf 328 Fachfelder zugeordnet. Typst 0.15.1 nach zwei erfolgreichen Rendererproben gewählt; beide Gesamtchecks, 172 Fachfälle und sieben Windows-Szenarien bestanden.                |
| `DOC-002`   | `done`    |   P1 | M7          | Code       | `DOC-001`                                             | Rust-Druckvertrag v1, reine Projektion und Auswertungsnachweis abgenommen; 144 Feldzuordnungen plus fünf Erstellungsfelder, 15 neutrale und drei private Rust-Prüfungen sowie beide Gesamtchecks, 172 Fachfälle und sieben Windows-Szenarien bestanden.                     |
| `DOC-003`   | `done`    |   P1 | M7          | Code       | `DOC-002`                                             | A4-PDF-Dienst mit Typst 0.15.1 und Layout v1 abgenommen: 149 Felder, 112 visuell geprüfte Musterseiten, bytegleiche Ausgabe, beide Gesamtchecks, 172 Fachfälle, sieben Windows-Szenarien sowie lokale Installer-/Portable-Probe bestanden.                                  |
| `DOC-004`   | `blocked` |   P1 | M7          | Code       | `DOC-003`                                             | Vorschau, Abschnittsauswahl, PDF-Speicherung und nativen Windows-Druck integrieren. Erfüllt, wenn alle Ausgaben denselben Dokumentstand verwenden und Abbruch/Fehler keine Heldendaten verändern.                                                                           |
| `DOC-005`   | `backlog` |   P1 | M7          | beide      | `DOC-001`, `CORE-002`                                 | Fehlende Grundbogen-Zustände ergänzen: Waffen/Rüstung, Ausrüstung, laufende Konten und offene Stammdaten aus der Feldmatrix. Erfüllt, wenn Feldlücken, Eingaben und erforderliche Migrationen belegt und geprüft sind.                                                      |
| `DOC-006`   | `backlog` |   P1 | M7          | beide      | `DOC-003`, `DATA-005B`, `DATA-005C`, `DATA-005D`      | Zauber-, Ritual- und Geweihtenabschnitte samt individuellen Heldenwerten und optionalen Kurzregeln ergänzen. Erfüllt, wenn Referenzprofile und Repräsentationsunterschiede vollständig geprüft sind.                                                                        |
| `DOC-007`   | `backlog` |   P1 | M7          | beide      | `DOC-002`, `DOC-004`, `IO-003`                        | Lesenden Druckadapter für bekannte DSA-4.1-Altbestände entwickeln. Erfüllt, wenn Herkunft und nicht zuordenbare Inhalte sichtbar bleiben und weder Originale noch Regelwerte ungefragt geändert werden.                                                                     |
| `DATA-006`  | `done`    |   P1 | M7          | beide      | `DOC-004` (Abnahme separat freigegeben)               | 413 Katalogeinträge und 45 Varianten mit unabhängigem Quelleninventar abgenommen; Schema v7, Paket 0.2.0-alpha.4, beide Gesamtchecks, 172 Fachfälle, Quellen-/PDF-Prüfungen und neun Windows-Szenarien bestanden. Einzelne Quellenlücken bleiben ausdrücklich dokumentiert. |
| `CORE-004`  | `backlog` |   P1 | M7          | beide      | `DATA-006`, `DOC-005`, `DOC-006`                      | Individuelle Begleiter mit getrennten Grund-/Ausbildungs-/aktuellen Werten, Konten, Inventarzuordnung und Vertrautenfähigkeiten modellieren. Erfüllt nach neutraler und privater Fachabnahme sowie getesteten Migrationen.                                                  |
| `UI-003`    | `backlog` |   P1 | M7          | Code       | `CORE-004`                                            | Begleiter anlegen und Werte, Ausbildung, Zustand, Ausrüstung und Vertrautenmagie bearbeiten. Erfüllt nach Windows-Prüfung einschließlich begründeter Anpassungen und getrennten Konten.                                                                                     |
| `DOC-008`   | `backlog` |   P1 | M7          | beide      | `UI-003`, `DOC-004`                                   | Begleiterübersicht und einzeln ausgebbare Begleiterbögen einschließlich Vertrautenabschnitten ergänzen. Erfüllt nach Feldabgleich, vollständiger PDF-/Sichtprüfung und Integration in den bestehenden Ausgabedienst.                                                        |
| `CORE-001`  | `done`    |   P0 | M1          | Code       | `FND-003`                                             | Rust-Domänenmodell aus der Fachspezifikation implementieren und TypeScript-Verträge daraus erzeugen. Erfüllt, wenn ein Vertragscheck Abweichungen zwischen beiden Seiten erkennt.                                                                                           |
| `CORE-002`  | `done`    |   P0 | M2          | Code       | `CORE-001`, `DATA-003`                                | Reine Regel-Engine für Paketauflösung, GP/AP-Buchungen, Berechnungen und Prüfergebnisse bauen. Erfüllt, wenn dieselben Eingaben deterministisch dasselbe Ergebnis liefern.                                                                                                  |
| `CORE-003`  | `done`    |   P0 | M2          | Code       | `CORE-002`                                            | Abhängige Entscheidungen bei Rücksprüngen neu berechnen. Erfüllt, wenn ungültige Folgeentscheidungen sichtbar entfernt und im Prüfergebnis erklärt werden.                                                                                                                  |
| `IO-001`    | `done`    |   P0 | M1          | Code       | `CORE-001`                                            | JSON-Format mit `format_version`, Regelpaket-Referenz und Migrationen implementieren. Erfüllt, wenn aktuelle und ältere Testdateien geladen und auf das aktuelle Format migriert werden.                                                                                    |
| `IO-002`    | `done`    |   P0 | M4          | Code       | `IO-001`                                              | Atomare Speicherung und Sicherung der letzten gültigen Datei implementieren. Erfüllt, wenn ein simulierter Schreibabbruch die vorherige Datei unverändert lässt.                                                                                                            |
| `UI-001`    | `done`    |   P0 | M3          | Code       | `CORE-002`, `FND-003`                                 | Wizard-Shell, Schrittstatus, GP/AP-Salden und Fehlerübersicht erstellen. Erfüllt, wenn jeder Schritt erreichbar ist und Blockaden verständlich angezeigt werden.                                                                                                            |
| `UI-002`    | `done`    |   P0 | M3          | beide      | `UI-001`, `DATA-004`, `IO-002`                        | Referenzhelden vollständig durch zwölf Schritte führen und wieder öffnen. Erfüllt, wenn der gespeicherte Held nach Neustart identisch validiert wird.                                                                                                                       |
| `IO-003`    | `done`    |   P1 | M4          | beide      | `IO-001`                                              | Lesenden HLD-Importer für ZIP/XML entwickeln. Erfüllt, wenn Originale unverändert bleiben, Herkunft und Prüfsumme protokolliert und nicht abgebildete Inhalte gemeldet werden.                                                                                              |
| `QA-001`    | `done`    |   P0 | M2          | beide      | `CORE-002`, `DATA-004`                                | Prüffälle aus `05-beispiele-und-prueffaelle.md` als Rust-Tests übernehmen. Erfüllt, wenn jeder übernommene Fall seine ursprüngliche Test-ID behält.                                                                                                                         |
| `QA-002`    | `done`    |   P0 | M5          | beide      | `QA-001`, `UI-002`                                    | Schema-, Referenz-, Rundungs-, Konten-, Eigenschafts- und UI-End-to-End-Tests ergänzen. Erfüllt, wenn der Gesamtcheck alle v0.1-Abnahmekriterien abdeckt.                                                                                                                   |
| `QA-003`    | `done`    |   P1 | M4          | beide      | `IO-003`                                              | Synthetische HLD-Fixtures für gültige, beschädigte und unbekannte Inhalte erstellen. Erfüllt, wenn keine persönlichen Daten enthalten sind und alle Importfehler reproduzierbar getestet werden.                                                                            |
| `QA-004`    | `backlog` |   P1 | M7          | beide      | `DOC-004`, `DOC-005`, `DOC-006`, `DOC-007`, `DOC-008` | Heldendokument gegen Feldmatrix und Referenzprofile abnehmen. Erfüllt, wenn PDF-/Layout-/Windows-Prüfungen, bestehende Gesamtchecks und ein protokollierter A4-/Duplex-Papierprobedruck erfolgreich sind.                                                                   |
| `REL-001`   | `done`    |   P1 | M5          | beide      | `QA-002`                                              | Reproduzierbaren Windows-Build und private v0.1-Abnahme dokumentieren. Erfüllt, wenn ein frischer Checkout allein mit der Anleitung gebaut und geprüft werden kann.                                                                                                         |
| `REL-002`   | `blocked` |   P2 | später      | beide      | externe Rechteklärung                                 | Öffentliche Code-Lizenz, Fanprojekt-Kennzeichnung und Freigabe der Regeldaten klären. Erfüllt erst nach dokumentierter rechtlicher beziehungsweise ausdrücklicher Rechtefreigabe vor jeder öffentlichen Verteilung.                                                         |

## Bedienkorrektur: Eigenschaften (`UI-004`)

Am 2026-10-21 umgesetzt und geprüft.

| ID       | Status | Prio | Meilenstein      | Repository | Abhängigkeiten | Aufgabe und Akzeptanzkriterium                                                                                                                                                                                            |
| -------- | ------ | ---: | ---------------- | ---------- | -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `UI-004` | `done` |   P1 | M3-Nachbesserung | Code       | `UI-002`       | Eigenschaften beim ersten Öffnen mit dem Mindestwert vorbelegen und die Pfeilbedienung bis zum korrekten Maximum ermöglichen. Erfüllt nach Prüfung der folgenden Kriterien einschließlich nativer Windows-Pfeilbedienung. |

- MU, KL, IN, CH, FF, GE, KO und KK beginnen im neuen Formularentwurf jeweils
  beim unmodifizierten Mindestwert 8. Bereits eingegebene oder geladene Werte
  bleiben beim Wiederöffnen und bei Rücknavigation erhalten.
- Die Pfeile erhöhen und senken den jeweiligen Basiswert in Einerschritten
  innerhalb von 8 bis 14. Insbesondere müssen 10 → 11 und 13 → 14 funktionieren;
  8 darf nicht unterschritten und 14 nicht überschritten werden.
- Eigenschaften und Sozialstatus erhalten getrennte, von Rust gelieferte
  Grenzen. Der zuvor verwendete SO-Rahmen der Referenzprofession (5 bis 10)
  darf die Eigenschaftseingabe nicht begrenzen. Maßgeblich bleibt
  [ADR 0016](docs/adr/0016-bearbeitbarer-referenzwizard.md).
- Die Summe der acht Basiswerte ist sichtbar und wird gegen höchstens 100
  geprüft; bei acht Startwerten von 8 werden 64 angezeigt. GP-Kosten und
  Professionsvoraussetzungen bleiben Bestandteil der vorhandenen Fachprüfung.
- Rassen- und Kulturmodifikatoren werden getrennt berücksichtigt. Die Grenze
  14 gilt für den unmodifizierten Basiswert; berechnete Endwerte dürfen davon
  abweichen.
- Direkte Tastatureingaben unterliegen denselben Fachgrenzen. Unzulässige
  Eingaben werden verständlich gemeldet und verhindern einen gültigen Abschluss.
- Die Abnahme prüft neue, teilweise ausgefüllte und wieder geladene Entwürfe,
  getrennte SO-/Eigenschaftsgrenzen, die Summengrenze sowie die tatsächliche
  Pfeilbedienung im Windows-Programm.

Fachgrundlage: lokale private Spezifikation
`../regelwerk/dsa-4.1/heldenerstellung/03-heldenerstellung-ablauf.md`, Schritt 5
(`gen-schritt-05-eigenschaften`), und
`../regelwerk/dsa-4.1/heldenerstellung/04-berechnungen-und-validierung.md`
(`gen-eigenschaften-budget`); dort belegt mit WdH3, S. 11–12 und 23.

## Ergebnisanzeige bei Aussehenswürfen (`UI-006`)

Am 2026-11-06 umgesetzt und geprüft.

| ID       | Status | Prio | Meilenstein      | Repository | Abhängigkeiten | Aufgabe und Akzeptanzkriterium                                                                                                                             |
| -------- | ------ | ---: | ---------------- | ---------- | -------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `UI-006` | `done` |   P1 | M3-Nachbesserung | Code       | `UI-002`       | Augenfarbe, Haarfarbe und Größe direkt beim zugehörigen Würfelfeld anzeigen. Nach Änderungen ausschließlich Ergebnisse der aktuellen Rust-Vorschau zeigen. |

- Unter jeder Aussehenswurfgruppe steht das zugeordnete Ergebnis; die Größe
  erhält die Einheit cm. Die Zuordnung stammt aus der bestehenden Regel-Engine.
- Würfelknopf und manuelle Eingaben verwenden dieselbe Vorschau. Solange eine
  passende Auswertung fehlt oder ein Wurf unvollständig ist, steht dort „–“.
- Bereits übernommene Ergebnisse bleiben beim Wiederöffnen sichtbar. Eine
  geänderte Auswahl oder geänderte Würfelwerte zeigen keine alten Ergebnisse.
- Der erweiterte Oberflächentest prüft die Zuordnung aller drei Felder, zwei
  Größenwürfel, Würfelknopf, manuelle Änderungen, unvollständige Würfe und
  erhaltenen Fokus. Alle 43 Oberflächentests sowie der vollständige `pnpm check`
  einschließlich Windows-Build bestehen. Die aktuelle EXE liegt unter
  `target/release/heldenprogramm.exe`.

## Fehlerkorrektur: Programm schließen (`UI-005`)

Am 2026-10-21 vom Nutzer gemeldet: Das laufende Programm lässt sich nicht
schließen. Implementiert am selben Tag; die direkte native Maus-/Dateidialogabnahme
bleibt technisch eingeschränkt (siehe Prüfnachweis unten).

| ID       | Status  | Prio | Meilenstein      | Repository | Abhängigkeiten     | Aufgabe und Akzeptanzkriterium                                                                                                                                                         |
| -------- | ------- | ---: | ---------------- | ---------- | ------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `UI-005` | `ready` |   P0 | M3-Nachbesserung | Code       | `UI-002`, `IO-002` | Das Hauptfenster zuverlässig über X und Alt+F4 schließen; offene Eingaben und ungespeicherte Heldendaten weiterhin schützen. Erfüllt nach nativer Windows-Abnahme der folgenden Fälle. |

Ursache im vorherigen Stand: `App.tsx` registrierte `onCloseRequested` und rief nach
Freigabe `appWindow.close()` auf. Die installierte Tauri-API beendet ein nicht
verhindertes Schließereignis über `destroy()`. In
`apps/desktop/src-tauri/capabilities/default.json` fehlten sowohl
`core:window:allow-close` als auch `core:window:allow-destroy`; beide sind laut
lokalem ACL-Manifest nicht in `core:default` enthalten. Damit fehlte auch beim
Schließen eines unveränderten Entwurfs die erforderliche Berechtigung. Der
bisherige UI-Test ersetzt die Fenster-API durch Mocks und erkennt diesen Fehler
nicht. Zusätzlich lieferte das native Dialog-Plugin bei eigenen Beschriftungen
„Speichern“/„Verwerfen“ zurück; die Anwendung erwartete „Yes“/„No“.

- Ein unverändertes Dokument schließt ohne Rückfrage über X oder Alt+F4.
- Offene Formulare bieten Übernehmen, Verwerfen oder Weiterbearbeiten;
  ungespeicherte Heldendaten bieten Speichern, Verwerfen oder Abbrechen.
  Eine unvollständige oder ungültige Eingabe darf bewusstes Verwerfen und
  anschließendes Schließen nicht verhindern.
- Abbrechen erhält alle Eingaben und hält das Fenster offen. Nach erfolgreichem
  Speichern oder bewusstem Verwerfen endet der Schließvorgang zuverlässig.
- Bei Speicher-, Dialog- oder Fensterfehlern bleibt der Entwurf erhalten, eine
  verständliche Fehlermeldung erscheint und ein erneuter Versuch bleibt möglich.
  Eine fehlgeschlagene Schließaktion darf keine dauerhafte Freigabe hinterlassen,
  die bei späteren Versuchen den Schutz ungespeicherter Daten überspringt.
- Mehrfache Schließversuche erzeugen keine parallelen Rückfragen. Nur das
  Hauptfenster erhält die für den gewählten Schließablauf benötigten Rechte.
- Die Abnahme verwendet die gebaute Windows-Anwendung und prüft X und Alt+F4,
  unveränderte und geänderte Entwürfe, offene Formulare, Speichern, Verwerfen,
  Abbrechen und erneute Versuche. Ein erfolgreiches Schließen hinterlässt keinen
  laufenden Anwendungsprozess; reine API-Mocks reichen als Nachweis nicht aus.

## Prüfnachweis für UI-004/UI-005 (2026-10-21)

- Die Anwendung verhindert nun parallele Schließabläufe, prüft offene Formulare
  und Heldendaten und beendet anschließend mit `destroy()`. Nur das Hauptfenster
  erhält `core:window:allow-destroy` (auch in der E2E-Konfiguration). Fehler
  bleiben sichtbar und erlauben einen erneuten Versuch ohne dauerhafte Freigabe.
- Eigene Dialogbeschriftungen werden in `nativeDialogs.ts` auf die semantischen
  Antworten abgebildet. UI-Tests prüfen unter anderem Verwerfen, Abbrechen,
  Speicherabbruch, erfolgreiches Speichern und Fehler mit anschließendem Retry.
- Alle 34 UI-Tests und die Rust-Prüfungen bestehen. Die Gates von `pnpm check`
  wurden ausgeführt: Nach Ergänzung der E2E-Capability wurden das betroffene Gate
  und die verbleibenden Release-/Build-Gates erfolgreich abgeschlossen. PDF-Tests
  verwenden die vorhandene Python-Laufzeit mit PyMuPDF 2.0.
- Die Produktions-EXE wurde neu gebaut. In ihrem echten Windows-WebView wurden
  alle acht Startwerte, Summe 64, Pfeiltasten 10 → 11 und 13 → 14, beide Grenzen,
  ungültige Eingabe 15, Summenwarnung und Erhalt nach Rücknavigation geprüft.
- Speichern und Wiederöffnen über die echten Rust-Dateibefehle der laufenden
  Produktions-EXE erhalten MU 14 und die übrigen sieben Basiswerte 8. Verwendet
  wurde ausschließlich `.cache/ui004-ui005-probe.held.json`.
- Native Windows-Proben: Alt+F4 beendet einen unveränderten Entwurf vollständig;
  offene Formulare zeigen die Rückfrage; Abbrechen erhält die Eingabe; erneutes
  Schließen mit Verwerfen beendet auch den Prozess. Auch die Rückfrage für
  übernommene, ungespeicherte Heldendaten wurde angezeigt.
- Offen bleibt die direkte Mausprüfung des Fenster-X und der vollständige native
  Ablauf „Speichern und schließen“. Die Windows-Automation meldete
  `window capture timed out` bzw. `coordinate input geometry is unavailable`
  und steuerte den Dateidialog nicht zuverlässig. Diese Fälle sind nicht als
  native Abnahme verbucht; UI-005 bleibt für diese ausstehende Abnahme `ready`. Der Schließfix ist
  bereits in der ausführbaren Version enthalten.

## Nächster Eintrag

Stand: 2026-11-16. `CORE-005` bleibt die einzige Aufgabe mit Status
`in-progress` und Priorität P0. Nach dem Novadi-Geländekunde-Kontext ist der
begrenzte Fernhändler-/Kauffahrer-Teilauftrag **Kommerzielles Interesse** umgesetzt
(Schema 15 / alpha.14): Quellen- und Fallmatrix, Talentwahl +4/+2/+1/+1,
quellgebundene Umverteilung ursprünglicher Professionsboni, Rust-Auswertung,
Wizard und Regressionstests. Der aktuelle Abnahmestand steht im eigenen
Abschnitt unten. Die 724 RKP-Pakete erhalten dadurch keine Gesamtfreigabe.

Die anschließende Quellenabgrenzung ist abgeschlossen: Alle 32 offenen Stellen
von Fernhändler und Kauffahrer sind fünf getrennten Teilaufträgen zugeordnet.
Begabung (Sprachen) ist eine Empfehlung, keine Pflichtalternative.

Der Teilauftrag **Neugier 5 oder Goldgier 5** ist in Schema 16 / alpha.15
implementiert: ausdrückliche automatische Wahl einschließlich Kauffahrer,
quellgebundene Punkteanteile, freiwillige Erhöhungen, GP-/Limits, Wizard,
Verlustabgleich und Dateirundlauf. Alle 21 Abnahmefälle, beide Gesamtprüfungen
und die vollständige Windows-Regression bestehen (Prüfstand im Abschnitt unten).
Als Nächstes folgen die Sprach-/Schriftvergaben aus der Restmatrix; anschließend
Grundausrüstung, Besonderer Besitz und empfohlene/ungeeignete Merkmale.
Weitere Hirtenkontexte und vollständige Novadi-Profile bleiben gesondert offen.
Maßgeblich ist der [aktuelle RKP-Plan](docs/plans/freie-rkp-auswahl.md).

Der zuvor konsolidierte Fernhändler-/Novadi-Stand (alpha.13) ergänzt bei der
Konsolidierung keine neue Regelmechanik. Für diesen Stand sind beide `pnpm check` am
2026-11-16 bestanden, einschließlich 66 Oberflächenprüfungen, 303 privaten
Node-Prüfungen und normalem Windows-Build. Auch die 325 privaten Rust-Tests und
alle 13 Windows-Szenarien bestehen. Das gesonderte RKP-Vollständigkeitsgate
meldet weiterhin 0 fehlende und 724 nicht vollständig freigegebene Quellpakete.
Die 539 technischen Professionspfade belegen Erreichbarkeit und Auswertung;
vollständig gewählte Helden je eigenständig wählbarem Profil bleiben Teil der
offenen Abnahme. Diese gepushte Git-Basis ist im privaten Repository über `qa/upstream-code.json`
an den zugehörigen Code-Commit gebunden.

`DATA-005D`, M6 sowie `DOC-001` bis `DOC-003` und `DATA-006` sind abgenommen.
Die anschließende Reihenfolge für das Heldendokument bleibt `DOC-005`/`DOC-006`,
danach `CORE-004`, `UI-003`, `DOC-008` und `DOC-007`. `DOC-004` bleibt wegen der
technisch blockierten nativen Druckdialogabnahme offen; M7 und der tatsächliche
Papierprobedruck sind nicht abgeschlossen. Tierbegleiter gehören verbindlich zu
M7. `REL-002` bleibt bis zur ausdrücklichen Rechte- und Veröffentlichungsfreigabe
blockiert.

Umfang, Vorlagen, Datenbedarf, Reihenfolge und Abnahme des Heldendokuments
stehen im [Druckplan](docs/plans/heldendokument.md). Die Kataloge liefern die
Datenbasis für die späteren Magie-, Ritual- und Geweihtenabschnitte in `DOC-006`.

## Freie RKP-Auswahl (`CORE-005`)

| ID         | Status        | Prio | Meilenstein | Repository | Abhängigkeiten       | Aufgabe und Akzeptanzkriterium                                                                                                                                                                                                                                                       |
| ---------- | ------------- | ---: | ----------- | ---------- | -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `CORE-005` | `in-progress` |   P0 | M6-RKP      | beide      | `DATA-004`, `UI-002` | Den [freigegebenen RKP-Plan](docs/plans/freie-rkp-auswahl.md) vollständig umsetzen: Quelleninventar, alle WdH3-Pakete, allgemeine Paketauflösung, Auswahloberfläche, Anlassfreigaben, Paketwechsel und komplette Fach-/Windows-Abnahme. Erst nach allen dort genannten Gates `done`. |

Der bisherige QA-Ausschnitt ist keine vollständige RKP-Datenbasis. Das private
Gate `rules:rkp:coverage` erfasst jetzt 33 Rassen-, 153 Kultur- und 538
Professionspakete. Alle 724 Datensätze sind im Laufzeitkatalog vorhanden;
652 offene Pakete und elf zusätzlich im Quellenabgleich gefundene wurden ergänzt.
Die ursprünglichen 48 Pakete sind erneut quellengeprüft; die privaten Einzelberichte
halten Korrekturen und offene fachliche Anforderungen fest. Kein Paket ist damit
als vollständig freigegeben. Der neue Datenstand bleibt ein Prüfkandidat;
Formalisation, vollständige Auswahlpfade und Windows-Abnahme bleiben offen.
Der normale Regelpaketbau bleibt von der strengeren RKP-Abnahme getrennt.
Der aktuelle Abgleich im [RKP-Plan](docs/plans/freie-rkp-auswahl.md) trennt die
abgeschlossene Handwerkerabnahme von den verbleibenden Daten-, Auswahlpfad- und
Windows-Aufgaben. Frühere alpha.6-Referenzfehler sind behoben und historische
Nachweise bleiben erhalten.

### Handwerker-Referenzpfad (2026-11-06)

Der abgeschlossene Teilauftrag ergänzt den bewusst gewählten Beruf Schreiner/Tischler
mit quellengebundenen Haupt-/Hilfstalenten, Waffenwahl, Orts-/Kulturkenntnis,
Spezialisierung, Aufenthaltsbelegen und Paketgegenständen. Die allgemeine
Vollständigkeitsfreigabe anderer Berufs- und Kulturpfade bleibt offen.
[ADR 0033](docs/adr/0033-handwerker-referenzpfad-und-schema-v11.md) beschreibt
Schema 11, begrenzte Teilpfade und Erhalt der Heldendatei v6. Gemeinsame
Referenzfixture, Abschluss, echte Speicherung/Laden mit Sicherung sowie
Druckprojektion werden zusammen geprüft. Die vier Abschlussfälle, unabhängige
Talent-/SF-/Inventarwerte und der echte Datei-/Sicherungs-/Druckrundlauf bestehen.
Der vollständige Windows-Erstellungsweg mit Speicherung, Wiederöffnung und zwei
bytegleichen PDF-Speicherungen ist bestanden. Die beiden HTML-Ortsauswahllisten
verwenden im Test dokumentierte DOM-Eingabeereignisse, da der WebView-Treiber
native Select-Eingaben nicht zuverlässig übermittelt; die Eingaben laufen durch
die reguläre React-/Rust-Übernahme. Eine physische Dropdownbedienung ist dadurch
nicht behauptet. Alle 58 privaten PDF-Musterseiten und die sechs Seiten der
exportierten Referenz-PDF sind visuell geprüft. Der vollständige Code-Gesamtcheck
`pnpm check` einschließlich normalem Windows-Build ist bestanden; 48
Oberflächentests sind grün. Der private Gesamtcheck besteht mit 281 Node-Tests;
der offizielle `pnpm qa:conformance` besteht mit 244/244 Fachprüfungen ohne
Fehler oder ignorierte Fälle, darunter sämtliche 539 Professionspfade. Die fünf
bisherigen Referenz-Abnahmefehler sind behoben. Der Gesamtauftrag CORE-005 bleibt
wegen der übrigen RKP-Pfade `in-progress`.

Die Prüfung hat zusätzlich drei tatsächliche Fehler geschlossen: Paketboni
müssen vor SF-Voraussetzungen gelten, Kultur-/Wahlboni dürfen nicht überschrieben
werden, und erneut geladene Paketgegenstände dürfen sich nicht vervielfachen.
SF-Auswahl-/Belegmaps werden bei Scopewechsel begrenzt bereinigt; gespeicherte
Belege bleiben im Heldenzustand erhalten. Ein anderer Ort verlangt einen neuen
Aufenthaltsnachweis. Die UI-Regressionen sichern diese Fälle ab.

Der separat startbare Arbeitsstand liegt unter `Handwerker-Referenz starten.bat`.
Beispielheld und geprüfte PDF liegen in `../output/handwerker-referenz-20261106`.
Die bekannten allgemeinen Druckvertragslücken (unter anderem
Gegenstandsanzahlen und laufende Zustände) bleiben als solche gekennzeichnet und
gehören weiterhin zu DOC-005. Die native Papier-/Druckdialogabnahme von DOC-004
und die vollständige RKP-Abnahme sind hierdurch nicht abgeschlossen.

### Talentkampfwerte (2026-11-07)

[ADR 0034](docs/adr/0034-talentkampfwerte-und-aufteilung.md) ergänzt die echte
AT-/PA-Aufteilung statt der bisherigen leeren Bestätigung. Der Fachkern prüft
aktive Katalogtalente, Summe, Differenz und vollständige Eingaben; Modus und TaW
stammen aus dem Paket und dem ausgewerteten Helden. Positive Nahkampftalente
erhalten keine stille Verteilung. TaW 0 ergibt eindeutig 0/0. Fehlerhafte
Aufteilungen zeigen keine scheinbar gültigen Endwerte. Bestehende Anteile
bleiben bei Wiederöffnung und Bestätigung erhalten. Nahkampf, Fernkampf und
gegebenenfalls reine Attacke stehen in getrennten Tabellen ohne unpassende
Spalten. Die Prüfung verwendet das private WdS-Original und dokumentierte,
ausdrückliche Entscheidungen für den Referenzhelden.

51 Oberflächen-, 61 Engine-, 16 Projektions- und acht Wizardprüfungen bestehen.
Der vollständige Windows-Erstellungsweg besteht mit sechs expliziten
Nahkampfaufteilungen und acht kanonischen Kampfzeilen: Abschluss,
Speichern/Wiederöffnen und zwei bytegleiche PDF-Ausgaben ohne Heldenänderung.
Alle sechs Seiten der tatsächlichen nativen PDF sind geprüft. Die private
Abnahme umfasst 57 Musterseiten (40 pixelgleich, 17 veränderte Seiten visuell
geprüft); zusätzlich sind sämtliche geänderten öffentlichen Musterseiten
geprüft. Der private Gesamtcheck besteht mit 282 Node-Tests.
Der Code-Gesamtcheck `pnpm check` einschließlich normalem Windows-Build besteht.
Die offizielle private Konformität besteht mit 244/244 Prüfungen ohne
ignorierte Fälle, einschließlich sämtlicher 539 Professionspfade und erneutem
Datei-/Lade-/Druckrundlauf der Referenz.
Aktualisierte Heldendatei und sechsseitige PDF stehen unter
`../output/handwerker-referenz-20261107`. Frühere Beispiele bleiben erhalten.

### Feste Paketbelege (2026-11-07)

Der nächste gemeinsame Formularbaustein nach dem Handwerker ist umgesetzt:
Feste belegpflichtige Paket-Sonderfertigkeiten zeigen ihre vorgegebene
Ausprägung und erlauben ausdrückliche Aufenthaltsbelege. Im bestehenden
alpha.9-Paket betrifft das 47 automatische Geländekundevergaben in 44 Profilen.
Verbilligte Angebote und tatsächlicher Erwerb werden getrennt angezeigt;
das Formular kauft keine Sonderfertigkeiten. Quellinstanzen und Kultur-/
Professionsbereiche bleiben getrennt. Feste Ausprägungen lassen sich weder
löschen noch austauschen. Eine abweichende Altbindung bleibt bis zur bewussten
Wiederherstellung erhalten. Ein semantischer Variantenwechsel ohne neue
Belegangabe übernimmt den alten Beleg auch im Rust-Wizard nicht.

64 Engine-, 14 Wizard- und 57 Oberflächentests bestehen. Vier neue reale
Fjarninger-/Seefahrerfälle und der bestehende Handwerker-Datei-/Lade-/
Druckrundlauf sind grün. Der neue Windows-Fall Thorwaler → Fjarninger bestätigt
zwei feste Ausprägungen, getrennte Belege, Monatsgrenzen, Unterbrechungen und
Speichern/Wiederöffnen des partiellen Entwurfs. Dabei wurde ein echter
Speicherfehler geschlossen: Unveränderte leere Folgeformulare verhindern keine
Dateiaktion mehr; geänderte ungültige Angaben bleiben blockierend.
Regeldaten, Schema 11 und Heldendateiformat 6 bleiben erhalten.
Beide Gesamtchecks bestehen; der abschließende Codecheck enthält alle 57
Oberflächenprüfungen und den normalen Windows-Build. Die neue Formularfähigkeit
steht im vorhandenen alpha.9-Arbeitsstand bereit.

### Quelllokale Ersetzungen und Entfernungen (2026-11-07)

Alle 18 abgegrenzten Basis-/Variantenpakete sind im separaten alpha.10-Paket
mit Schema 12 umgesetzt. Jede Änderung adressiert Ursprung und Vergabe-ID eines
Vorfahren; unabhängige Quellen und eigene Käufe bleiben erhalten. Optionale
Ersetzungen benötigen eine ausdrückliche Wahl. Rückwechsel entfernt keine
fremden Vergaben und übernimmt keine Lernbelege auf einen neuen Quellslot.
Entfallende unbezahlte Eingaben benötigen Bestätigung; bezahlte Altzustände
bleiben sichtbar und blockieren als Konflikt. Abbrechen erhält auch lokal
geänderte Belege. Historische Schemas 1–11 und alpha.9 bleiben bytegleich;
Heldendateiformat 6 und Druckvertrag 1 bleiben erhalten.

Im damaligen Schema-12-Stand blieb die passende Hirten-Geländeart ausdrücklich
ungeklärt. Die Variante Kleintierzüchter entfernt genau diesen benannten Slot.
Eine beliebige freie Geländeauswahl wird daraus nicht abgeleitet. Die
[Modellentscheidung](docs/adr/0035-quelllokale-paket-sf-aenderungen.md) und der
[RKP-Plan](docs/plans/freie-rkp-auswahl.md) dokumentieren die verbleibenden Grenzen.

Gezielt bestehen 75 Engine-, 76 Regeldaten-, 15 Wizard- und 59
Oberflächenprüfungen sowie 21 neue private Fachfälle. Der neue Windows-Test
Andergast Basis → Gebirge → Küste → Basis besteht einschließlich
Verlustabbruch/-bestätigung, Erhalt eines lokal geänderten 18-Monats-Belegs,
vier gespeicherten Dateien und Wiederöffnung des Rückwechselstands. Alle
57 privaten PDF-Seiten sind geprüft: 50 pixelgleich, sieben ausschließlich
mit aktualisiertem Dokumentstand alpha.10. Die Fachwerte des Handwerkers
bleiben unverändert.

Beide technischen Gesamtchecks bestehen einschließlich des normalen
Windows-Builds. Der offizielle private Gesamtrunner besteht mit 269/269
Prüfungen ohne ignorierte Fälle, einschließlich aller 539 Professionspfade
und des vollständigen Handwerker-Abschluss-/Datei-/Lade-/Druckrundlaufs.
Der gesonderte Starter `RKP-Ersetzungen starten.bat` verwendet alpha.10;
der bisherige Handwerker-Starter bleibt bei alpha.9.

Kontextabhängig passende Geländearten, SF-übergreifende Alternativen, weitere
Paketwirkungen und die vollständige RKP-/Windows-Abnahme bleiben offen.
CORE-005 bleibt `in-progress`.

### Begrenzte Hirten-Kontextwahl (2026-11-15)

Der abgegrenzte Teilauftrag umfasst Quellen-/Fallmatrix, reproduzierbare private
Regeldaten, Rust-Auswertung, Wizard und Tests. Schema 13 / Arbeitsstand alpha.11
ergänzt quellengebundene Kontextoptionen mit Voraussetzungen. Der Wizard zeigt
die tatsächlich passenden Angebote; auch eine einzelne Option wird nicht
vorausgewählt. Kontext, Aufenthaltsbeleg und Erwerb bleiben getrennte Eingaben.

Ein bewusster Kontextwechsel leert den alten Beleg. Unpassende gespeicherte
Wahlen und bezahlte Altangebote bleiben als unwirksame Konflikte erhalten.
Kleintierzüchter entfernt weiterhin nur den Hirtenplatz. Fremde Paketquellen
und eigene Käufe bleiben erhalten. Wasserbüffelhirte erhält keine unbelegte
pauschale Geländezuordnung. Andere offene Professionsregeln bleiben sichtbar.

Die private Quellen-/Fallmatrix liegt unter `qa/hirte-gelaendekunde.md` und
`qa/hirte-gelaendekunde-faelle.json`; der neue Audit schützt den Übergang aus
dem unveränderten Schema-12-Nachweis. Alle 16 neuen Fachfälle und die 21
bisherigen Ersetzungsfälle bestehen. [ADR 0037](docs/adr/0037-kontextgebundene-paket-sf-auswahl.md)
beschreibt den generischen Vertrag. Heldendateiformat 6, historische Schemas
und Regelpakete bleiben erhalten.

Abnahme: Beide `pnpm check` bestehen, einschließlich 64 Oberflächen- und
294 privaten Node-Prüfungen sowie normalem Windows-Build. Die private
Rust-Gesamtsuite besteht mit 285 Prüfungen ohne ignorierte Fälle; nach der
Korrektur des Profilwechsel-Abgleichs bestehen die 16 Hirten- und 21
Ersetzungsfälle erneut. Der Windows-Rundlauf prüft Wald-/Gebirgswahl,
getrennte Lernbelege, den Wechsel zum Rinderhirten und unverändertes
Speichern/Wiederöffnen. Er ist in die bestehende Windows-Abnahme eingebunden.
Die 57 privaten PDF-Seiten wurden erneut geprüft: 50 pixelgleich, sieben
ausschließlich mit aktualisiertem Dokumentstand alpha.11; die fachlichen
Druckwerte bleiben unverändert. `RKP-Hirten starten.bat` öffnet den separaten
Arbeitsstand.

Die strenge RKP-Abnahme meldet weiterhin 0 fehlende und 724 nicht vollständig
freigegebene Quellpakete. Dieser Teilabschluss ist keine vollständige
Hirtenprofession und keine allgemeine CORE-005-Freigabe.

### Begrenzte Fernhändler-Alternative (2026-11-15)

Umgesetzt mit Schema 14 / Arbeitsstand alpha.12: genau ein quellengebundener
Rabattplatz für Geländekunde **oder** Ortskenntnis. Kauffahrer erbt denselben
Platz unverändert. Die private Quellenmatrix bindet WdH3 S.124–125/276–277
an Original-PDF, Vollseiten und Textbelege; die Fallmatrix umfasst 20 Rust-Fälle.
[ADR 0038](docs/adr/0038-alternative-paket-sf-und-benannte-auspraegungen.md)
dokumentiert den neutralen Vertrag.

Geländeauswahl bzw. benannte Örtlichkeit, Lernbeleg und Erwerb sind getrennt.
Es gibt keine Vorauswahl und keinen automatischen Erwerb. Geländekunde verlangt
zwölf Monate; Ortskenntnis sechs Monate oder ausdrücklich von der Spielleitung
anerkannte und begründete häufige Reisen. Räumliche Grenzen bleiben eine
begründete Benutzer-/Spielleiterangabe. Der Zweigwechsel betrifft nur den eigenen
unbezahlten Platz; bezahlte Zweige und Ausprägungen sind nicht umdeutbar. Fremde
Paketquellen und eigene Käufe bleiben erhalten. Staffel, Duplikatprüfung,
Speichern/Laden und Druckprojektion berücksichtigen benannte Ausprägungen.

Die bislang zusammengeklebte SF-/Kommerzielles-Interesse-Klausel ist getrennt.
Die Talentwahl und Umverteilung, restliche Ausrüstung/Referenzen und die
vollständige Professionsabnahme bleiben offen. Freie Zusatzkäufe erhalten keine
neue Generierungsfreigabe. Historische Schema-Snapshots bleiben unverändert;
ein gebundener Fortsetzungsnachweis sichert den reproduzierbaren Transfer.
`RKP-Fernhaendler starten.bat` öffnet alpha.12; bestehende Starter bleiben erhalten.

Prüfstand 2026-11-16: `pnpm check` in beiden Repositories bestanden, einschließlich 66 UI-
und 299 Node-Tests. Die vollständige private Rust-Konformität besteht mit
305 Tests, darunter alle 20 Fernhändler-Fälle; kein Fall ist übersprungen.
Alle zwölf Windows-Szenarien sind abgenommen: elf Bestandsszenarien im gesamten
Lauf und der neue Fernhändlerfall im gezielten Abschlusslauf nach Korrektur eines
über den Dateiwechsel hinweg gehaltenen WebDriver-Elements. Wahl, Reisebeleg,
Kauffahrer sowie Speichern/Wiederöffnen sind dabei über die echte Oberfläche geprüft.
Quellenprüfung, vollständiger RKP-Transfer und zwei bytegleiche Paketbauten sind
grün. Alle 57 privaten PDF-Seiten sind technisch geprüft; 14 geänderte Seiten
(elf verschiedene Rasterbilder) zusätzlich visuell, 43 Seiten pixelgleich zur
bisherigen Freigabe. Die strenge RKP-Abnahme bleibt erwartungsgemäß bei
0 fehlenden und 724 nicht vollständig freigegebenen Quellpaketen.
Die gemeinsame Konsolidierung mit Novadi ist im folgenden Abschnitt dokumentiert.
CORE-005 bleibt `in-progress`; keine vollständige Fernhändler- oder RKP-Freigabe.

### Begrenzter Novadi-Geländekundekontext (2026-11-16)

Umgesetzt im bestehenden Schema 14 / Arbeitsstand alpha.13. Die Quellenmatrix
bindet WdH3 S.54–55/276 an visuell geprüfte Vollseiten und Textbelege; 20 private
Rust-Fälle sichern beide Geschlechtskontexte, beide Oasen, Belege, Bereichsgrenzen,
Kontextwechsel, alte Quellversion, Fremdherkunft, Fernhändler-Kostenstaffel,
Duplikate und echte Dateispeicherung ab.

Ein fester Kulturplatz vergibt Wüstenkunde automatisch und enthalten. Zwölf
Monate Aufenthalt bleiben eine eigene Eingabe; Reisen ersetzen sie nicht.
Bei längeren Unterbrechungen sind Anerkennung und Begründung erforderlich.
Männlich/weiblich und die passende Oasenvariante erhalten Platz und Beleg.
Fehlender oder nicht formalisiert zugeordneter Kontext erzeugt keine neue
Vergabe. Ein entfallener rein abgeleiteter Eintrag wird entfernt, eigene Belege
bleiben als unwirksamer Konflikt erhalten; fremde Vergaben und Käufe bleiben
unangetastet. Der Wizard nutzt die vorhandene feste Bindung und Belegeingabe.

Die drei historischen Vollprofilregeln werden nicht aktiviert. GP-Angaben,
Talente, Kulturkunde, Unauer Schule, Professionszugänge, Merkmalswerte und eine
unabhängige Vollprofilwahl (einschließlich Achmad'Sunni) bleiben ausdrücklich
außerhalb dieses Teilauftrags. Historische Nachweise bleiben unverändert; die
neue gebundene Fortsetzung stellt den reproduzierbaren Kulturtransfer sicher.
`RKP-Novadi starten.bat` öffnet das separate alpha.13-Arbeitsregelpaket.

Prüfstand 2026-11-16: Beide `pnpm check` bestanden, einschließlich 91 Engine-,
23 Wizard-, 66 UI- und 303 privater Node-Tests. Die vollständige private
Rust-Konformität besteht mit 325 Tests, darunter alle 20 Novadi-Fälle; kein Fall
ist übersprungen. Alle 13 Szenarien der Windows-Gesamtabnahme bestehen in einem
Lauf, einschließlich fester Wüstenkunde, leerem Anfangsbeleg, 11/12 Monaten,
Oasenvererbung und Speichern/Wiederöffnen des Novadi-Teilentwurfs.

Originalquellen, historische Nachweise und vollständiger Kultur-/RKP-Transfer
sind geprüft; zwei Paketbauten sind bytegleich. Alle 57 privaten PDF-Seiten sind
technisch geprüft: 50 Seiten pixelgleich, sieben geänderte Dokumentstand-Seiten
(sechs unterschiedliche Rasterbilder) visuell geprüft. Die Druckprojektionen
ändern ausschließlich Paketversion und Prüfsumme, keine Fachwerte. Die
Git-Zeilenendenprüfung erhält alle 15 gebundenen Textdateien bytegleich.
Das strenge RKP-Gate meldet weiterhin 0 fehlende und 724 nicht vollständig
freigegebene Quellpakete.

Der normale Windows-Build ist nach der Abnahme wiederhergestellt; die Grenzen
für Testinstrumentierung und private Regeldaten sind erneut geprüft.
Der gemeinsame Fernhändler-/Novadi-Stand wird in beiden Repositories versioniert;
`qa/upstream-code.json` bindet die private CI an den zugehörigen Code-Commit.
GitHub prüft den Code-Gesamtcheck, die private Dokumentation, Fachkonformität und
Windows-Abnahme. CORE-005 bleibt `in-progress`; keine vollständige Novadi- oder
RKP-Freigabe.

## Erste Sonderfertigkeitsgruppe (`DATA-007`)

| ID         | Status | Prio | Meilenstein | Repository | Abhängigkeiten                          | Aufgabe und Akzeptanzkriterium                                                                                                                                                                                                                                                               |
| ---------- | ------ | ---: | ----------- | ---------- | --------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `DATA-007` | `done` |   P1 | M6          | beide      | `DATA-004`, Freundesimport-Vorbereitung | Die sechs quellengeprüften Sonderfertigkeiten mit Aufmerksamkeit, Kampfreflexe, Schlangenmensch sowie den nötigen Balance-Abhängigkeiten integrieren. Belegte Mechanik und Kompatibilität im Rust-Kern abnehmen, Schemas/Verträge generieren und verbleibende Grenzen konkret dokumentieren. |

Implementiert: Schema 9 und Heldendatei 6, transitive SF-Voraussetzungen,
Ausweichbonus, kumulative Rabatte, Generierungsbeschränkungen, enthaltenes
Standfest und Balance-Aufwertung sowie mehrere parametrisierte Geländekunden
mit Erwerbsstaffel und Lernbelegen. Der private Arbeitsstand verwendet
`0.2.0-alpha.7`; Standardpaket und historische Pakete bleiben erhalten.

Der private Nachweis `regelwerk/qa/sonderfertigkeiten-gruppe1.md` trennt
ausgeführte Mechanik und beschreibende Spielregeln. Ohne konkrete
Variantenbindung bleiben automatische beziehungsweise verbilligte
RKP-Geländekunden blockiert. Die Übertragung einer Ersatzverbilligung benötigt
weiter eine konkrete Spielleiterentscheidung. Allgemeine RKP-Abnahme,
Kampfabläufe und spätere Eigenschaftssteigerungen sind dadurch nicht erledigt.
Die begrenzte RKP-Folgearbeit erfasst 197 Verknüpfungen zu Gruppenprofilen,
66 belegte SF-Einzelklauseln, zwei weiter offene Qualifizierungen und zwei
Balance-Empfehlungskorrekturen. Acht gleichnamige Zauberklauseln werden nicht
als SF-Verbilligungen aktiviert. Andere RKP-Werte und die ausstehende
Vollständigkeitsfreigabe bleiben erhalten.

Abnahme am 2026-11-05: 25 neue Fachtests und beide `pnpm check` bestanden;
der private Gesamtcheck umfasst 268 bestandene Tests. Die vollständig
ausgeführte private Konformitätsdiagnose ergibt 213 bestandene und die fünf
bereits dokumentierten RKP-/Referenzheldenfehler. Diese waren zu diesem
Abnahmestand offen und sind seit der Handwerkerabnahme am 2026-11-06 behoben;
die allgemeine `CORE-005`-Abnahme bleibt offen. Herkunftsversionen im Paketindex bewahren alte Alterszuordnungen;
Heldendateien v0 bis v5 werden ohne erfundene Lernbelege nach v6 migriert.

## Variantenbindung von RKP-Geländekunden (`DATA-008`)

| ID         | Status | Prio | Meilenstein | Repository | Abhängigkeiten | Aufgabe und Akzeptanzkriterium                                                                                                                                                                                                                                             |
| ---------- | ------ | ---: | ----------- | ---------- | -------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `DATA-008` | `done` |   P1 | M6          | beide      | `DATA-007`     | Automatische und verbilligte Geländekunden an konkrete Paketvergaben binden. Quellenbelegte Mehrfachvergaben, Variantenrabatte und Erwerbsstaffeln sowie Erhalt bestehender Heldendaten prüfen; offene Ersetzungen und unbestimmte Auswahlklauseln getrennt dokumentieren. |

Schema 10 bindet 95 Vergaben in 76 vorhandenen RKP-Profilen. Feste Gelände,
Auswahlplätze und komplementäre Rabatte besitzen stabile Ursprungs- und
Vergabe-IDs. Gleiche Kenntnisse wirken einmal; Rabatte und Erwerbsstaffel folgen
der tatsächlichen Variante und erhalten die gespeicherte Erwerbsreihenfolge.
Heldendatei 6 bleibt unverändert. Varianten, Lernbelege und Käufe bleiben auch
bei Konflikten erhalten; alte Eltern-ID-Zustände erhalten keinen geratenen Ursprung.

Abnahme am 2026-11-05: beide `pnpm check` bestanden (privat 276 Tests),
26 neue und 25 bestehende SF-Fachtests sowie die betroffene Kulturpreisprüfung
gegen das endgültige Paket `0.2.0-alpha.8` bestanden. Schemas/Verträge wurden
generiert, Quellen und reproduzierbare Paketbytes geprüft. Der begrenzte
Nachweis `regelwerk/qa/gelaendekunde-paketbindung.md` hält 32 offene Pakete fest:
quelllokale Ersetzungen/Entfernungen, kontextabhängig passende Wahlen,
SF-übergreifende Alternativen und die nicht ausgewerteten Novadi-Kontextregeln.
648 unbeteiligte RKP-Profile sowie historische Pakete und Schema-Snapshots bleiben
bytegleich. Die fünf damals bekannten Konformitätsfehler sind seit der
Handwerkerabnahme am 2026-11-06 behoben; die allgemeine `CORE-005`-Abnahme bleibt
offen. Der spätere Schema-12-Stand ergänzt die oben dokumentierten 18
Ersetzungs-/Entfernungsprofile. Die übrigen historischen Befunde werden dadurch
nicht pauschal als erledigt gewertet.

## Lokale KI-Steuerung (`IO-004`)

| ID       | Status | Prio | Meilenstein | Repository | Abhängigkeiten                 | Aufgabe und Akzeptanzkriterium                                                                                                                                                                                                                                                     |
| -------- | ------ | ---- | ----------- | ---------- | ------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `IO-004` | `done` | P1   | KI-Einstieg | Code       | `UI-002`, `CORE-003`, `IO-002` | Held lesen, Änderung prüfen und genau diese Änderung über MCP in der laufenden Heldensitzung übernehmen. Erfüllt, wenn Vorschauen den Stand erhalten, veraltete und doppelte Übernahmen abgewiesen werden, die Oberfläche aktualisiert wird und offene Formulare erhalten bleiben. |

Am 2026-11-09 umgesetzt und abgenommen. Der gebündelte offizielle MCP-SDK-Adapter
verwendet ausschließlich die bestehende Rust-Sitzung und Regelberechnung.
Aktivieren und Trennen erfolgen im Programm; Dokumentwechsel widerrufen den
Zugang. Übernahmen bleiben bis zum normalen Speichern ungespeichert.

Nachweise: sechs neue Rust-MCP-Tests, zwei Adaptertests mit offiziellem SDK-Client,
63 UI-Tests, vollständiger Windows-MCP-Ablauf und `pnpm check` bestanden. Die
normale Windows-EXE ohne Testinstrumentierung ist abschließend gebaut.
[ADR 0036](docs/adr/0036-lokale-mcp-steuerung.md) und das
[Prüfprotokoll](docs/qa/mcp-steuerung.md) dokumentieren Einrichtung, Grenzen und
Nachweise. Die bestehende allgemeine RKP- und Papierabnahme bleibt unverändert.

### Begrenztes Kommerzielles Interesse einschließlich Kauffahrer (2026-11-16)

Umgesetzt in beiden Repositories: neutraler Schema-15-Vertrag für gekoppelte
Talentwahl und quellgebundene Bonusumverteilung, private Regeldaten alpha.14,
Quellenmatrix WdH3 S.124–125 und 27 registrierte Rust-Fachfälle. Vier verschiedene
Talente erhalten +4/+2/+1/+1. Bei Überschneidung werden Hauswirtschaft +2 sowie
beim Kauffahrer Fischen/Angeln +1 und Seefahrt +2 jeweils vollständig auf ein
anderes Listentalent übertragen. Gleichzeitige Transfers verhindern Kaskaden;
fremde Rassen-/Kulturboni bleiben erhalten. Unvollständige oder widersprüchliche
Wahlen vergeben keine Teilboni.

Der Wizard zeigt abhängige Transferfelder ohne Vorauswahl und benennt die
vorhandenen Quellboni. Hauptwahl und neue Transferziele können gemeinsam
übernommen werden. Varianten- und Hauptwechsel melden entfallene Entscheidungen;
Heldendateien behalten die vorhandenen Paketwahl-IDs ohne Formatmigration.
`RKP-Kommerzielles Interesse starten.bat` öffnet den separaten alpha.14-Stand.
Historische Schema-Snapshots sowie Fernhändler-/Novadi-Nachweise bleiben erhalten;
eine geprüfte neue Fortsetzung liefert ihre unveränderten Vorgängerbytes.
Das Paket umfasst 40.242.146 Byte; seine Manifest-Prüfsumme lautet
`aa315743bc15285815abe30423f600d49778125caea3a837166a2db3f89d7119`.
Die vier Druckprofile ändern ausschließlich Paketversion, Prüfsumme und Schema;
50 von 57 PDF-Seiten sind pixelgleich, die sieben geänderten Dokumentstand-Seiten
(sechs verschiedene Rasterbilder) sind visuell geprüft.

Prüfstand: Beide `pnpm check` sind bestanden, einschließlich 67 UI- und 309
privaten Node-Prüfungen. Die vollständige private Rust-Abnahme besteht mit
352 Tests, darunter die 27 neuen Fachfälle und alle 539 technischen
Professionspfade; keine Fehler oder übersprungenen Tests. Auch alle 14 Szenarien
der echten Windows-Abnahme bestehen, einschließlich Umverteilung,
Variantenwechsel und Dateiroundtrip. Der globale WDIO-Wrapper verwendet dafür
nun vier Minuten statt zwei. Der historische Schema-12-Hirtentest rekonstruiert
seinen alten Vertrag ohne spätere Schema-14/15-Operationen. Der normale
Desktop-Build ist wiederhergestellt; E2E- und Release-Grenzen sind geprüft.
Das gesonderte RKP-Vollständigkeitsgate meldet weiterhin 0 fehlende und 724
nicht vollständig freigegebene Quellpakete.

Zum Abschluss dieser Fachumsetzung blieb der private CI-Verweis auf dem zuletzt
erfolgreichen Code-Stand. Die oben dokumentierten Ergebnisse betreffen die
lokale Abnahme vor der anschließenden Commit-/Push-Konsolidierung.

CORE-005 bleibt `in-progress`. Insbesondere Merkmalsalternativen,
Sprach-/Schriftklauseln, Ausrüstung, Besitz und andere offene Fachregeln sind
nicht Teil dieser Abnahme.

### Quellenabgrenzung der Fernhändler-Restregeln (2026-11-16)

Der nach Kommerziellem Interesse vorgesehene Quellenabgleich ist abgeschlossen.
Im privaten Repository dokumentieren `qa/fernhaendler-restregeln.md` und
`qa/fernhaendler-restregeln.json` 13 visuell geprüfte Originalseiten, gebundene
Quellen-/YAML-Hashes und alle 32 offenen Pfade von Fernhändler und Kauffahrer.
Die fünf Teilaufträge sind automatische Nachteilswahl (1 Stelle), Sprache/Schrift
(4), Grundausrüstung (15), Besonderer Besitz (2) und Empfehlungen/ungeeignete
Merkmale (10).

Die Quellen klären drei bisher irreführende Zuordnungen: Begabung (Sprachen)
ist eine Empfehlung; die Kauffahrer-Schiffsbeteiligung ist eine Besitzoption;
Meeresangst ist ein ungeeigneter Nachteil. Die beiden letzten Klauseln sind im
konservativen Transfer noch fälschlich als SF-Inhalte offen und müssen in den
zugehörigen Umsetzungsaufträgen korrigiert werden.

Aus diesem Quellenabgleich folgte der inzwischen implementierte Auftrag Neugier 5
oder Goldgier 5 (siehe folgenden Abschnitt). Die zuvor vorhandene binäre
Merkmalsvergabe und die als Talentwerte ausgewerteten allgemeinen Wahlgruppen
reichten dafür nicht aus. Die damals geplanten 21 Abnahmefälle grenzen
Auswahl, Kauffahrer-Vererbung, Quellenanteile, GP/Limits, Wechsel,
Historie und Datei-/Windows-Rundlauf ab. Die allgemeine Ersatzwahl bei doppelten
Schlechten Eigenschaften und der vollständige Merkmalskatalog bleiben separat.

Dieser Quellenabgleich änderte nur Dokumentation und Quellenbelege; Schema 15,
alpha.14, Regeldaten und vorhandene Laufzeit-Abnahmen blieben unverändert.
Die Fälle waren in diesem historischen Prüfstand ausdrücklich geplant.
`CORE-005` bleibt `in-progress`.

Prüfung: Alle 32 offenen Pfade sind genau einmal zugeordnet; Original-PDF,
26 Text-/Bildbelege und beide YAML-Hashes stimmen überein. Dokumentationsprüfung
einschließlich privater Quellenlinks, acht bestehende Dokumentationstests und
Formatprüfung bestehen. Die erweiterte Linkprüfung umfasst 41 Dokumente und
645 Links. Der Dateivergleich bestätigt den unveränderten vorgefundenen
Implementierungs-, Daten- und Historienstand.

### Automatische Fernhändler-Nachteilswahl (2026-11-16)

Der begrenzte Teilauftrag umfasst Neugier 5 oder Goldgier 5 einschließlich
Kauffahrer. Schema 16 ergänzt einen neutralen Punktebereich und eine
quellgebundene automatische Vergabe mit ausdrücklicher Alternative.
[ADR 0040](docs/adr/0040-quellgebundene-punktmerkmale.md) beschreibt Speicherung,
Abrechnung und Verlustabgleich. Bestehende Heldendateien benötigen keine Migration.

Private Regeldaten alpha.15, 13 belegte Quellseiten und die Fallmatrix
`qa/fernhaendler-nachteilswahl-faelle.json` binden die 21 zuvor geplanten Fälle
an 20 Rust-Tests und einen echten Windows-Test. Automatische fünf Punkte bringen
keine zusätzlichen GP; eine Erhöhung auf acht bringt nur drei. Quellanteile
bleiben getrennt, während der Druckbogen ihren Gesamtwert ausgibt.
Variantenwechsel bewahren die Basisvergabe; andere Wechsel melden den Verlust
und erhalten eigene sowie fremde Beiträge. Ungültige Eingaben bringen keine GP.

Die historischen RKP-Transfers bleiben eingefroren: Neue Punktmerkmale lösen
außerhalb dieses Teilauftrags keine offenen Referenzen auf. Historische Schemas 7–15
und Auditdateien bleiben erhalten. Der private CI-Verweis wird bei der
anschließenden Konsolidierung an den neuen vollständigen Code-Commit gebunden.
`RKP-Nachteilswahl starten.bat` öffnet den separaten alpha.15-Stand.

Abnahme: Alle 21 Fälle der Matrix bestehen: 20 Rust-Fälle und ein echter
Windows-Fall für Nachteilswahl, Wechsel, freiwillige Punkte und Dateirundlauf.
Die vollständige Windows-Regression besteht mit 15/15 Szenarien.
Beide vollständigen `pnpm check`-Läufe bestehen, einschließlich
315 privater Node-Tests, 68 UI-Tests und der öffentlichen Rust-Prüfungen.
Die private Rust-Konformitätsprüfung besteht mit 372 Tests ohne Fehler oder
übersprungene Fälle; darin sind alle 20 Rust-Fälle dieser Matrix enthalten.
Fünf neutrale Engine-Tests sichern die neue Semantik im öffentlichen Repository.
Das alpha.15-Paket wurde zweimal bytegleich gebaut. Quellenbindung und sämtliche
historischen Transfers bestehen. Die PDF-Regression umfasst 57 private Seiten:
50 sind pixelgleich, sieben unterscheiden sich nur durch die neue Paketkennung
und sind visuell geprüft. Alle 149 Feldzuordnungen bestehen.
Der normale Desktop-Build ist wiederhergestellt; E2E-Grenze, Release-Grenze
und Versionsabgleich bestehen. Der Build enthält keine Testinstrumentierung
und keine privaten Regeldaten.

Das strenge RKP-Vollständigkeitsgate bleibt erwartungsgemäß gesperrt:
0 fehlende, aber 724 noch nicht vollständig freigegebene RKP-Pakete.
31 offene Fernhändler-/Kauffahrer-Pfade bleiben bestehen. Als Nächstes folgt der
begrenzte Sprach-/Schriftauftrag aus der vorhandenen Quellenmatrix. Danach
folgen Grundausrüstung, Besonderer Besitz und Empfehlungen/ungeeignete Merkmale.
Die allgemeine Ersatzwahl bei doppelten schlechten Eigenschaften bleibt separat.
CORE-005 bleibt `in-progress`. Diese Nachweise dokumentieren die lokale Abnahme;
die CI prüft anschließend die gepushten Commits und den festgeschriebenen Code-Verweis.
