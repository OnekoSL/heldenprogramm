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

Sicherheitsstand ab 2026-12-06: `heldenprogramm` bleibt öffentlich, `regelwerk`
ist wieder privat. Der Projektinhaber hat die öffentliche Weitergabe des
benötigten Regelpakets für den Testerdownload ausdrücklich bestätigt.
Die begrenzte Testverteilung von `v0.1.0` und die verbleibenden Grenzen sind in
[ADR 0047](docs/adr/0047-oeffentliche-testverteilung.md) beschrieben.
`REL-002` bleibt für die allgemeine Lizenzierung und weitere Veröffentlichungen
offen; die Freigabe veröffentlicht keine internen Quellen oder Arbeitsdaten.
Die lokalen Windows-Runner bleiben auf ausdrücklichen Wunsch erhalten.
Externe Workflow-Läufe im öffentlichen Repository benötigen jedes Mal eine
Freigabe nach Prüfung des gesamten Beitrags. Das `if` in der Workflow-Datei
allein ist keine Sicherheitsgrenze.

Die Abhängigkeitswartung vom 2026-12-06 aktualisiert die betroffenen npm- und
Rust-Pakete in beiden Repositories. Die Audits melden für die aktualisierten
Lockfiles keine bekannten Schwachstellen. Sicherheitsregressionen für die
Browser-Archive und Testwerkzeuge sind dauerhaft im Gesamtcheck enthalten;
der HLD-Import prüft widersprüchliche ZIP-Metadaten und gültige Streaming-Archive.
Die vollständigen Builds, Fachprüfungen und Windows-Funktionen werden gegen
denselben festgeschriebenen Code-Stand abgenommen. Entscheidungen und Grenzen
stehen in [ADR 0048](docs/adr/0048-sichere-abhaengigkeiten.md).

Die Testausgabe `v0.1.1` mit Alpha.34 ist in [ADR 0049](docs/adr/0049-testversion-0-1-1.md)
dokumentiert. [Beta 2](docs/release-0.2.0-beta.2.md) bündelt UI-007 bis UI-010
und verwendet wie [Beta 1](docs/release-0.2.0-beta.1.md) Alpha.112 mit Schema 78.
Vor der Veröffentlichung sind der gemeinsame
Windows-Check, die private Abnahme und der Vergleich von Installer, ZIP,
Herkunftsmanifest und Prüfsummen erforderlich. Die Node-Typen bleiben passend
zur Laufzeit auf 24.x. Eine Umstellung auf Node 26 ist separat zu prüfen.

CI-Betrieb ab 2026-11-15: Die Windows-Jobs verwenden getrennte lokale Runner
und persistente Build-Caches; die Linux-Jobs bleiben bei GitHub.
Die Zeitlimits betragen 90 Minuten für den Code-Gesamtcheck, 120 Minuten für
die private Windows-Abnahme, 15 Minuten für die Linux-Dokumentation und
150 Minuten für die Linux-Fachkonformität.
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

## Lesbarkeit und feste Punkte (`UI-007`)

| ID       | Status | Prio | Meilenstein      | Repository | Abhängigkeiten | Aufgabe und Akzeptanzkriterium                                                                                                                                                                                                             |
| -------- | ------ | ---: | ---------------- | ---------- | -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `UI-007` | `done` |   P1 | M3-Nachbesserung | Code       | `UI-002`       | Hauptaktion in beiden Farbschemata lesbar machen, Überschriften korrigieren und offene Pflichtwahlen verständlich kennzeichnen. Feste Punkte bei Auswahl, Wechsel und Abwahl automatisch zuordnen. Freie Verteilungen bleiben bearbeitbar. |

## Enthaltene Ortskenntnis (`UI-008`)

| ID       | Status | Prio | Meilenstein      | Repository | Abhängigkeiten | Aufgabe und Akzeptanzkriterium                                                                                                                                                |
| -------- | ------ | ---: | ---------------- | ---------- | -------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `UI-008` | `done` |   P1 | M3-Nachbesserung | Code       | `UI-002`       | Automatisch enthaltene Ortskenntnis nach Benennung oder Wahl des Orts ohne Aufenthalts- oder Reisebeleg nutzbar machen. Beim eigenen Erwerb bleibt der Nachweis erforderlich. |

## Paketwechsel und Standardstart (`UI-009`)

| ID       | Status | Prio | Meilenstein      | Repository | Abhängigkeiten | Aufgabe und Akzeptanzkriterium                                                                                                                                                                                                                                      |
| -------- | ------ | ---: | ---------------- | ---------- | -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `UI-009` | `done` |   P1 | M3-Nachbesserung | Code       | `UI-002`       | Paketversionen im Hintergrund aus Manifesten auflisten und große Listen durchsuchbar machen. Vorschau, Übernahme und Dateiöffnung prüfen das gewählte Paket vollständig. Der Standardstarter lädt die höchste lokale Paketversion, sofern kein Pfad vorgegeben ist. |

## Namensvorschläge für die Biografie (`UI-010`)

| ID       | Status | Prio | Meilenstein      | Repository | Abhängigkeiten | Aufgabe und Akzeptanzkriterium                                                                                                                                                           |
| -------- | ------ | ---: | ---------------- | ---------- | -------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `UI-010` | `done` |   P2 | M3-Nachbesserung | Code       | `UI-002`       | Im Schritt Persönlichkeit vier Namen offline vorschlagen. Stil und Vornamen passend zum Entwurf vorbelegen und frei ändern lassen. Erst die Wahl eines Vorschlags ändert das Namensfeld. |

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

Stand: 2026-12-20. `CORE-005` bleibt die einzige Aufgabe mit Status
`in-progress` und Priorität P0. Der aktuelle Arbeitsstand ist
**Schema 78 / 0.2.0-alpha.112**. Die historische Abnahme vom 2026-11-24 bestätigt alle
sechs Wüstenkrieger-/Achmad’Sunni-Pfade einschließlich Speichern und
Wiederöffnen als regelkonform. Bei den vier Pfaden mit Männerwerten wird
die doppelte Vergabe der Unauer Schule durch die ausdrückliche
Ersatzverbilligungswahl für Hammerfaust aufgelöst; die beiden Frauenwerte-Pfade
benötigen diese Wahl nicht. Alpha.49 ergänzt Gladiatorenstil als weiteres Ziel:
Die ausdrückliche Wahl Raufen/Ringen bindet die Vergünstigung an genau diese
Ausprägung einer einzelnen Stilkenntnis. Alpha.50 berechnet zusätzlich die
AT-/PA-Stilboni dieser erworbenen und einsetzbaren Kenntnis. Alpha.51 ergänzt
Unauer Schule und Hammerfaust sowie ihre Kombination mit Gladiatorenstil.
Alpha.52 ergänzt Bornländisch, Hruruzat und Mercenario und damit die
AT-/PA-Stilboni aller sechs waffenlosen WdH3-Stile. Alpha.53 ergänzt die
Dschungelstämme-Pflichtgrundlagen mit drei Varianten und Professionszugängen
sowie den Lebenszyklus merkmalgebundener Gaben. Zur Alpha.53-Abnahme sind alle 49 privaten
Fachfälle, vier Originalpaket-Gegentests und beide Gesamtchecks
bestanden. Die drei gezielten Windows-Fälle mit Dateirundlauf und PDF-Export
sowie drei Kampfansichten und sechs PDF-Seiten sind abgenommen. Alpha.54
bindet Hammerfaust einmal als Kulturrabatt an Thorwal, einschließlich
Binnenland. Alpha.55 ergänzt die Thorwal-Pflichtgrundlagen, bedingte
Professionszugänge, die ausdrückliche Binnenland-Handwerkswahl und Jähzorn 6
der Rasse Thorwaler. Vollständige Pflichtangaben liefern bestimmte Druckwerte;
fehlende oder ungültige Handwerkswahlen bleiben sichtbar. Alpha.56 bindet
Hruruzat einmal als Rabatt an Darna, Miniwatu, Tocamuyac und die Verlorenen
Stämme einschließlich Chirakah und Shokubunga. Alpha.57 ergänzt die
Miniwatu-Pflichtgrundlagen, Professionszugänge und die ausdrückliche Sprachwahl
Garethi oder Tulamidya +4. Vollständige Eingaben liefern bestimmte
Hruruzat-Druckwerte; fehlende Pflichtwahlen bleiben unbekannt.
Alpha.58 ergänzt Tocamuyac samt Rassenvariante und Fischergrundlagen.
Schema 30 bindet Einzelbegabung, ersetzende Kulturzugänge und automatische
binäre Rassenmerkmale. Der Tocamuyac-Fischer liefert bestimmte Hruruzat-Druckwerte.
Alpha.59 ergänzt die Darna-Pflichtgrundlagen mit Viertelzauberer, den beiden
ausdrücklichen Sprach-/Handwerkswahlen und bestimmten AsP-/Hruruzat-Druckwerten.
Schema 31 bindet die magische Grundlage und getrennte Begabungsoptionen.
Alpha.60 ergänzt die Pflichtgrundlagen der Verlorenen Stämme samt Chirakah und
Shokubunga. Schema 32 bindet geerbte Kulturwahl-Ersetzungen; alle drei
Hirtenpfade liefern bei vollständigen Angaben bestimmte Hruruzat-Druckwerte.
Die Teilnachweise und ihre verbleibenden Grenzen
stehen in den datierten Abschnitten unten.

Der Stand umfasst außerdem die Fernhändler-/Kauffahrer-Referenzen, die
Professionszugänge der Mittelländischen Landbevölkerung, beide Peraine-Noviziate,
die erweiterten Hirtenprofile, Novadi-Kulturprofile und Oasen, Beni Dervez,
die optionale Sharisad-Ausbildung sowie das Tulamiden-Startalter. Die
Konsolidierung von Alpha.48 ergänzte keine weitere Fachregel; die neue
Talentfestlegung ist separat als Alpha.49 nachgewiesen.

Der [RKP-Plan](docs/plans/freie-rkp-auswahl.md) führt seit dem 20. Dezember
2026 Alpha.112 als Prüfstand. `RKP-Alpha112 starten.bat` öffnet ihn nach dem
Programmbau und `node scripts/build-rkp-abgleich.mjs` im privaten Regelwerk.
Die bisherigen Starter für Alpha.60 bis Alpha.111 bleiben verfügbar. Der
normale Start verwendet die höchste lokale Paketversion, sofern kein anderes Paket über
`HELDENPROGRAMM_RULEPACK` festgelegt ist.

Für den Standardmagier, 44 direkte Ausbildungen und 18 weitere Zweige werden
die Startzauber einschließlich Hauszaubermarkierung, Pflichtwahlen und
Ausschlüssen ausgewertet. Das spätere Lehrangebot ist getrennt. Empfehlungen
eines konkreten Zweigs haben Vorrang vor gegenteiligen Hinweisen seiner
Grundprofession. Die privaten Nachweise stehen in `qa/magier-abgleich.md`
und für Alpha.61 in `qa/rkp-abgleich.md`.

Im damaligen Stand Alpha.62 blieben von 837 direkten Fundstellen im Magierzweig 170 offen. Die 34
Fundstellen im Grundprofil sind zugeordnet. Alpha.63 behandelt die 13
verknüpften Merkmale, deren Wirkungen oder Preise in Alpha.62 noch offen
waren. Zwölf werden als freie Wahl angeboten, sofern kein Paket sie bereits
vergibt. Eine weitere Vergabe ist paketgebunden. Die Einzelnachweise und
der Geltungsbereich stehen im privaten `qa/magiermerkmale.md`.

Alpha.64 ergänzt 44 Lehrsprachen im Magierzweig, zwei daran gebundene
Sprachboni sowie sechs Lehrsprachen in Alchimie und Druidentum. Bei fünf
Alchimieausbildungen wurde die Zuordnung zur Grundausbildung berichtigt.
Acht Kulturen und acht Varianten liefern weitere Sprachrollen. In Alpha.64 enthielten
die 725 Bestandsprofile noch 5.596 direkte offene Stellen. Die zwölf
Ergänzungen enthalten weitere 52. Die Einzelfälle und die Auslegung für
bereits bekannte Sprachen stehen im privaten `qa/lehrsprachen.md`.
Die 110 Auswertungen und 49 Grenzfälle prüfen Teile der Magierausbildung.
Der damals offene Nachweis der Grundprofession liegt seit Alpha.75 vor.

Alpha.65 schließt die 88 Klauseln zu Merkmalskenntnissen und berichtigt
die Merkmale von vier Zaubern. Die 55 Ausbildungswege enthalten 64 Kenntnisse
und 40 Rabattangebote. Die Abrechnung berücksichtigt die wirksame Klugheit,
die Paketvergaben und die Akademische Ausbildung. Der Fachnachweis steht
unter `qa/merkmalskenntnisse.md` im privaten Repository. Die 725
Bestandsprofile hatten in Alpha.65 noch 5.508 direkte offene Stellen.

Alpha.66 schließt 19 weitere Angaben, darunter drei Spezialisierungen der
Magiekunde und zwei falsch zugeordnete Rabatte für eine zweite Repräsentation.
Der Assistent prüft die Zauberwerte, Vorstufen, Lernbelege und Preise der
magischen Angebote. Von den 725 Bestandsprofilen sind 138 ohne direkte
Lücke. Die übrigen enthalten zusammen 5.489 direkt offene Angaben.
Siehe [ADR 0052](docs/adr/0052-magische-ausbildung.md)
und `qa/magier-sf.md` im privaten Repository.

Alpha.67 schließt 22 Startzauberangaben in 13 Magierausbildungen.
47 der 55 Wege haben vollständige Startzauberlisten einschließlich
der Komplexität aller Optionen. Die 725 Bestandsprofile enthalten
5.467 direkte offene Angaben. 142 haben keine direkte Lücke.
Der historische Abschluss in Ysilia war in diesem Stand noch gesperrt.
In Drakonia, Rashdul und Tuzak fehlten damals Elementarformeln
oder Tiergestalten. Der Fachnachweis steht in `qa/fremdzauber.md` im
privaten Repository. Siehe [ADR 0053](docs/adr/0053-fremde-startzauber.md).

Alpha.68 ergänzt die Suche nach Ausbildungsprofilen und die
[historische Ausbildung](docs/adr/0054-historische-ausbildung.md).
Für Ysilia sind drei vollständige Wege einschließlich Kulturwahlen,
GP und AP, Dateirundlauf und Ausgabe geprüft. Zusatzformeln, Zeitgrenze
und spätere Spielzeit werden getrennt ausgewertet. Im Erstellungsbogen
erscheinen Hauszauber und weitere aktive Formeln. Die vollständigen
Magie- und Ritualabschnitte von DOC-006 bleiben im Backlog.
Im Bestand sind 5.447 Regelangaben offen. 144 von 725 Profilen haben
keine direkte Lücke. Die 63 Magierprofile enthalten noch 164 offene
Angaben. Die Einzelfreigabe der Grundprofession bleibt ausstehend.
Fachnachweis im
privaten Repository unter `qa/ysilia.md`.

Alpha.69 ergänzt die [Schule in Tuzak](docs/plans/historische-magierschulen.md)
nach [ADR 0055](docs/adr/0055-wandelschule.md). Beide üblichen Kulturen,
zwei Schulnachteile, Zugang, 20 Startzauber und das besondere Lehrangebot
sind abgebildet. Drei Adlerschwinge-Gestalten haben eigene Werte, Lernkosten
und Namen auf dem Bogen. 48 von 55 Zauberlisten sind vollständig belegt.
Im Magierzweig bleiben 156 offene Angaben. Von 725 RKP-Profilen sind 145
ohne direkte Lücke. 5.433 Angaben sind offen. Die zwölf zusätzlichen
Profile enthalten weitere 52. Der damals fehlende Grundnachweis liegt seit Alpha.75 vor.
Der private Nachweis steht in
`qa/tuzak.md`.

Alpha.70 ergänzt [Elburum](docs/plans/historische-magierschulen.md)
nach [ADR 0056](docs/adr/0056-schmerzschule.md). Drei Beispiele aus
Mittelländischen Städten und Aranien decken beide Abschlusswege, beide
Spruchalternativen, persönliche Voraussetzungen, Zusatzunterricht,
Dateirundlauf und Ausdruck ab. 151 Angaben im Magierzweig bleiben
offen. Von 725 Bestandsprofilen haben 146 keine direkte Lücke.
5.423 Angaben sind offen, weitere 52 in den zwölf Zusatzprofilen.
Die Grundprofession war in Alpha.70 noch offen. Nachweise im
privaten Repository unter `qa/elburum.md` und `qa/elburum-kultur.md`.

Alpha.71 ergänzt den [dämonischen Zweig in Rashdul](docs/plans/historische-magierschulen.md)
nach [ADR 0057](docs/adr/0057-gemeinsame-lehre.md). Der Abschluss muss
vor dem Umsturz 1021 BF liegen. Zwei Kulturen, zwölf Domänen und beide
Wahlzauber sind belegt. Die sechs Elementarwände sind für die Erstellung
nutzbar. Damit sind 50 von 55 Zauberlisten vollständig belegt. Im
Magierzweig bleiben 146 Angaben offen. Von 725 Bestandsprofilen haben
148 keine direkte Lücke. 5.410 Angaben sind offen, weitere 52 in den
zwölf Zusatzprofilen. Der private Nachweis steht in `qa/rashdul.md`.

Alpha.72 ergänzt den [elementaren Zweig von Rashdul](docs/plans/historische-magierschulen.md#elementarer-zweig-nach-dem-umsturz)
nach [ADR 0058](docs/adr/0058-elementarschule.md). Der Lehrplan ab dem
Umsturz 1021 BF enthält 20 Startzauber. Sechs Elemente, sechs Wände
und drei Aura-Rabatte ergeben 108 Kombinationen. Der Assistent berechnet
Aktivierung und Steigerungen mit Start-AP einschließlich Selbststudium.
Die Prüfzahlen des Profilbestands bleiben unverändert. Die Nachweise stehen
in `qa/rashdul-elementar.md`. Für die Zeit vor Hasrabal fehlt ein Beleg
für die frühere Hauszauberliste.

Alpha.73 ergänzt [Drakonia](docs/plans/drakonia.md) mit allen sechs
Zweigen und beiden üblichen Kulturvarianten. Die sieben fehlenden
Startkomplexitäten sind geklärt. Der Quellennachweis zu elf ergänzten
Formeln und der freiwilligen Hexalogieregel steht in `qa/drakonia-quellen.md`.
Alle 55 Magierpfade haben berechenbare Startzauber. In 63 Magierprofilen
bleiben 143 Angaben offen. Von 725 Bestandsprofilen haben 149 keine direkte
Lücke. In Alpha.73 waren 5.407 Angaben und 52 in zwölf Zusatzprofilen offen.

Alpha.74 ergänzt die neun freiwilligen Konzilsmerkmale und die
Zustimmung der Spielleitung bei acht Ausnahmen. Hinzu kommen der Kauf
von Flammenschwert im Feuerzweig, Ritualkenntnis mit Start-AP und
Sumpfstrudel in allen sechs Zweigen. Die [Entscheidung](docs/adr/0060-ritualunterricht.md)
trennt Kauf und Einsatz. Den Nachweis enthält `qa/konzilslehre.md`.

Alpha.75 prüft die [gemeinsame Basis der Standardmagier](docs/plans/standardmagier.md)
über 55 Endpfade. [ADR 0061](docs/adr/0061-akademielehre.md) erläutert
die Lernkosten, die privaten Ausnahmen und die Bindung der Zustimmung
an die konkrete Ausbildung. Der Einzelbeleg steht in `qa/standardmagier.md`.
Die Grundprofession zählt als sechste Einzelfreigabe im Bestand von 725.

Alpha.76 setzt [Stubenhocker](docs/plans/stubenhocker.md) bei der
Erschaffung um. Der offene Merkmalshinweis in 29 der 62 Unterprofile
entfällt.
Bei drei weiteren Berufen ist die Zuordnung als ungeeignet jetzt eindeutig.
Es bleiben 5.404 direkte Angaben im Bestand und 52 in den zwölf Ergänzungen
offen. Der Eintrag beim Medizinmann verweist außerdem auf Linkshänder,
dessen eigene Wirkung noch geprüft werden muss.
[ADR 0062](docs/adr/0062-erschaffungsgrenzen.md) erläutert die Berechnung.
Die spätere Entwicklung mit wochenweisem Abbau bleibt ein eigener Schritt.

Alpha.77 schließt die Einzelfreigabe der [Bannakademie Ysilia](docs/plans/historische-magierschulen.md)
für die belegte Ausbildung ab 1004 BF bis zum Fall 1020 BF ab.
[ADR 0063](docs/adr/0063-schulordnung.md) beschreibt Bindungen,
Reisekleidung und den verbilligten Ritualkauf. Die Belege stehen in
`qa/ysilia-freigabe.md`.

Alpha.78 schließt die Einzelfreigabe der [Schule des Wandelbaren in Tuzak](docs/plans/historische-magierschulen.md#tuzak-im-assistenten)
für den Lehrplan ab 987 BF bis zur Besetzung 1020 BF ab.
[ADR 0064](docs/adr/0064-wandelschulordnung.md) beschreibt die verbotenen
Tierarten, den Unterrichtszeitraum, die Bindung und die Reiseausstattung.
Der private Nachweis in `qa/tuzak-freigabe.md` umfasst beide Kulturen,
beide Schulnachteile und die Steigerung der Gestalten.

Alpha.79 schließt die Einzelfreigabe der [Schule der Schmerzen zu Elburum](docs/plans/historische-magierschulen.md#elburum-im-assistenten)
für den Abschluss nach privater Vorbildung und die Fertigstellung nach
der Flucht ab. [ADR 0065](docs/adr/0065-schmerzschulordnung.md) beschreibt
die Prüfung der Lehrperson und der Angaben zum Stigma. Der private Nachweis
in `qa/elburum-freigabe.md` umfasst fünf vollständige Figuren. Mit Alpha.79
waren neun von 725 Bestandsprofilen freigegeben, darunter vier von 63 Magierprofilen.

Alpha.80 gibt die gemeinsame Akademiebasis von [Rashdul](docs/plans/historische-magierschulen.md#rashdul-im-assistenten)
und den historischen dämonischen Pflichtzweig frei. Vier Figuren belegen
den Abschluss vor dem Umsturz, beide Wahlzauber und den optionalen
[Kreiskauf](docs/adr/0066-kreisunterricht.md). Die privaten Prüfergebnisse stehen
in `qa/rashdul-freigabe.md`. Damit waren elf von 725 Bestandsprofilen und
innerhalb dieses Bestands sechs von 63 Magierprofilen freigegeben.

Alpha.81 gibt den [elementaren Zweig nach dem Umsturz](docs/plans/historische-magierschulen.md#elementarer-zweig-nach-dem-umsturz)
frei. Acht vollständige Figuren und 108 Kombinationen belegen die Vergaben,
die Zeitgrenze und den Unterricht. Der Astrale Block ist freiwillig und
[verdoppelt die Lernkosten](docs/adr/0067-doppelte-lernkosten.md) der drei
Regenerationsfertigkeiten. Nachweis in `qa/rashdul-elementar-freigabe.md`.
Für den älteren elementaren Lehrplan fehlt eine Quelle.

Alpha.82 gibt die gemeinsame Ausbildung am [Konzil der Elemente zu Drakonia](docs/plans/drakonia.md)
und alle sechs Pflichtzweige einzeln frei. Die 126 Startzauberzeilen,
beide üblichen Kulturvarianten, beide Erzabschlüsse und der zusätzliche
Feuerfall sind in `qa/drakonia-freigabe.md` belegt. Der Erzzweig erfüllt
mit Gesteinskunde +5 die Voraussetzung für Steinmetz. Er vergibt kein
zusätzliches Werkzeug. Die [Talentprüfung](docs/adr/0068-talentvoraussetzungen.md)
unterscheidet Paketwerte, Aktivierungen und Steigerungen.

Alpha.83 gibt die gemeinsame Ausbildung in [Punin](docs/plans/punin.md)
mit den Zweigen I und II frei. Beide lassen sich mit allen vier üblichen
Kulturen abschließen. Die Prüfung umfasst die 52 Startzaubereinträge,
die Kenntniswahl, den Ruf für seltene Formeln, beide Ritualkäufe und die
Werte von Tulamidya als Muttersprache. [Schema 51](docs/adr/0069-regulaere-lehre.md)
ordnet die Regeln für den Unterricht dem jeweiligen Zweig zu.

Alpha.84 gibt die [Schule der Austreibung zu Perricum](docs/plans/perricum.md)
für das gildenmagische Erststudium frei. Zwei Abschlüsse aus Mittelländischen
Städten belegen beide Zauberwahlen, die optionale Verpflichtung gegenüber
den Noioniten, das Reisegewand und den Rabatt auf das Bannschwert.
[Schema 52](docs/adr/0070-aufnahmeordnung.md) ergänzt die Aufnahmeordnung.

Alpha.85 gibt die [Drachenei-Akademie zu Khunchom](docs/plans/khunchom.md)
für das gildenmagische Erststudium frei. Geprüft sind 56 Kombinationen
je Kultur in den Tulamidischen Stadtstaaten, in Mhanadistan und in Aranien.
[Schema 53](docs/adr/0071-lernerschwernis.md) berücksichtigt den erschwerten
Unterricht und die Ausnahme für Antimagie. Fehlende Talentgrundlagen lassen
sich mit Start-AP erwerben.

Alpha.86 gibt den [Magier der Sulman Al-Nassori](docs/plans/sulman.md) ab
dem Abschlussjahr 1029 BF für das gildenmagische Erststudium frei. Sechs
Abschlüsse belegen die drei Kulturen. Getrennt geprüft sind 90 Kombinationen
aus Wahlformel und Vergünstigung sowie 152 Sprachwahlen. [Schema 54](docs/adr/0072-bordunterricht.md)
trennt die fünf zusätzlichen Bordformeln vom Lehrangebot an Land.

Alpha.87 gibt die [Halle der Antimagie zu Kuslik](docs/plans/kuslik-antimagie.md)
für das gildenmagische Erststudium frei. Geprüft sind beide Wahlzauber in
Horasreich, Almada und Mittelländischen Städten, die strenge Aufnahme und
die Ausnahme für antimagische Zauber. [Schema 55](docs/adr/0073-aufnahme-und-ausruestungsbudget.md)
unterstützt das Bekenntnis ohne Ordenspflicht und trennt das zusätzliche
Ausrüstungsbudget vom Handgeld.

Alpha.88 gibt die [Halle der Metamorphosen zu Kuslik](docs/plans/kuslik-metamorphosen.md)
für Horasreich, Almada und Mittelländische Städte frei. [Schema 56](docs/adr/0074-lehrliste-und-tiergestalt.md)
trennt die Bibliothek vom Unterricht und verknüpft den Schulkodex mit
der Prinzipientreue. Die Wahl der Tierart für Adlerschwinge gilt auch
für spätere Start-AP-Käufe. Bei SO 6 ist die vollständige Ablösung der
Ausbildungsschulden für zehn GP geprüft.

Alpha.89 gibt die [Halle der Macht zu Lowangen](docs/plans/lowangen-macht.md)
für Svellttal und Nordlande, Andergast und Nostria sowie Mittelländische
Städte frei. Geprüft sind die drei Sprachschwerpunkte, die Aufnahme
ohne Ängste und Jähzorn, die Verpflichtungen und die abgestufte
[Lehrfreigabe in Schema 57](docs/adr/0075-lehrfreigabe.md).
Tierfreund ist bei der Empfehlung durch Andergast und Nostria wählbar.
Bei freiwillig erlerntem Adlerschwinge wird die Tierart an die Formel gebunden.

Alpha.90 gibt die [Akademie der Verformungen zu Lowangen](docs/plans/lowangen-verformungen.md)
für dieselben drei Kulturen frei. Sechs Abschlüsse decken Form und Eigenschaften
in beiden Vergaben ab. Für Adlerschwinge wird die Tierart festgelegt.
[Schema 58](docs/adr/0076-fremdunterricht.md) unterscheidet elfischen Unterricht,
Selbststudium und Gastunterricht mit Einzelentscheidung.

Alpha.91 gibt die [Akademie des Magischen Wissens zu Methumis](docs/plans/methumis.md)
frei. Vier horasische Abschlüsse decken beide Zauberpaare ab. Zwei weitere
Figuren durchlaufen die Gesinnungsprüfung als Ausnahme. Die Abnahme erfasst
alle 286 Kombinationen der drei zusätzlichen Wissenstalente, die Schriftgrenze,
die Ersatzverbilligung und das [erweiterte Lehrangebot](docs/adr/0077-lehrplan.md)
ab 1033 BF.

Alpha.92 gibt die [Zauberschule des Kalifen zu Mherwed](docs/plans/mherwed.md)
frei. Geprüft sind die drei üblichen Kulturen, das Bekenntnis zu Rastullah,
beide Zauberwahlen und alle sechs Elemente. Die sechs Beispielhelden decken
auch die freiwilligen Nachteile und den Kauf des Großen Elementariums ab.

Alpha.93 gibt die [Schule der variablen Form zu Mirham](docs/plans/mirham.md)
frei. Geprüft sind die Kultur Südaventurien, alle vier Kombinationen der
beiden Zauberwahlen und die Lernkosten einschließlich des schelmischen
Zagibu. Der Ortsbonus kommt nur zur Geltung, wenn die Figur aus Mirham stammt.

Alpha.94 gibt die [Schule der Beherrschung zu Neersand](docs/plans/neersand.md)
frei. Geprüft sind beide üblichen Kulturen, beide Handwerke, die weitere
Fremdsprache und der frühere und heutige Unterricht. Die Probe auf
Viehzucht und ihre Obergrenze verwenden KL, IN und KK.

Alpha.95 gibt die [Halle des Lebens zu Norburg](docs/plans/norburg.md) frei.
Geprüft sind die beiden üblichen Kulturen, Totenangst, gruppenbezogene
Vorurteile, der Kodex, die Sprachwahl, die 23 Startzauber und die Lehrliste.

Alpha.96 gibt die [Akademie von Licht und Dunkelheit zu Nostria](docs/plans/nostria.md)
frei. Geprüft sind beide üblichen Kulturen, die drei Verpflichtungen, die
Schuldentilgung, beide Berufswahlen, die Fremdsprache, der Wahlzauber,
Meisterhandwerk und der Zusatzunterricht.

Alpha.97 gibt die [Halle des Windes zu Olport](docs/plans/olport.md)
frei. Geprüft sind Thorwal mit und ohne Binnenland, der Ausnahmefall
Norbardensippe, die drei Schulwahlen, Runenkunde, Ottagaldr und die
Lehrangebote einschließlich der Gastlehrer aus Thorwal.

Alpha.98 gibt das [Stoerrebrandt-Kolleg zu Riva](docs/plans/riva.md)
mit beiden Abschlüssen frei. Geprüft sind die drei üblichen Kulturen,
die Sprach- und Schriftwahl, die Aufteilung der beiden Hellsichtzauber,
das gemeinsame Lehrangebot und die zusätzlichen 10 Dukaten.

Alpha.99 gibt das [Informations-Institut zu Rommilys](docs/plans/rommilys.md)
für beide üblichen Kulturen frei. Acht Figuren belegen die vier
Zauberkombinationen je Kultur. Bekenntnis, Verpflichtungen und
Ausschlüsse werden gemeinsam geprüft.

Alpha.100 gibt die [Schule der Vierfachen Verwandlung zu Sinoda](docs/plans/sinoda.md)
für die Insel und das Exil frei. Geprüft sind die Wahl zwischen Form und
Eigenschaften, die Tiergestalt und die sechs einzeln zu bestätigenden
Zusatzzauber.

Alpha.101 gibt die [Schule der Hellsicht zu Thorwal](docs/plans/thorwal.md)
frei. Geprüft sind die drei üblichen Kulturen, das Binnenland und drei
seltene Hafenherkünfte. Beide Fremdsprachen, die Zusatzformeln und
der Kauf der Bindung der Kugel sind an vollständigen Figuren belegt.

Alpha.102 gibt die [Anatomische Akademie zu Vinsalt](docs/plans/vinsalt.md)
frei. Neun Figuren decken das Horasreich und seine acht Varianten ab.
Geprüft sind auch die Aufnahmeausschlüsse und der besondere Unterricht
für Transmutare.

Alpha.103 gibt die [Schule des Seienden Scheins zu Zorgan](docs/plans/zorgan.md)
frei. Geprüft sind die drei üblichen Kulturen, beide Sprachfolgen in
Aranien, die Talentwahl, die beiden Zauberränge, 60 zusätzliche Formeln
und der Besondere Besitz. Acht Beispielhelden belegen den Abschluss.

Alpha.104 gibt den [Kreis der Einfühlung](docs/plans/einfuehlung.md)
frei. Geprüft sind sechs Figuren aus Svellttal und Nordlanden, beide
Lehrsprachen, drei Ausprägungen von Weltfremd, die Handwerkswahl,
288 Startkombinationen und 72 mögliche zusätzliche Formeln. Die
Kulturzuordnung folgt den Ortsangaben zur Ausbildung.

Alpha.105 gibt die [Schülerin der Magistra Kiranya von Kutaki](docs/plans/kiranya.md)
frei. Die sechs Beispiele decken die Zyklopeninseln mit und ohne
Landadel, beide Sprachfolgen, die freiwillige Verpflichtung, die
Kugelbindung und alle 17 zusätzlichen Formeln ab.

Alpha.106 gibt den [Schüler der Sevastana Gevendar](docs/plans/sevastana.md)
frei. Geprüft sind alle sechs Kombinationen aus Waffentalent und Zauber,
der Nachweis für Meereskundig, die Schulden bei SO 5 bis 8, Apport
und der zusätzliche Unterricht.

Alpha.107 gibt den [Schüler des Rafim Bey](docs/plans/rafim.md) frei.
Acht Figuren belegen beide Kulturen und alle vier Kombinationen der
Zauberwahl. Geprüft sind auch die Aufnahmebedingung, die gemeinsame
Verpflichtung, die beiden Dämonenkreise und das verbilligte Bannschwert.

Alpha.108 gibt die Universität von [Al’Anfa](docs/plans/alanfa.md)
mit beiden Pflichtzweigen frei. Geprüft sind die ersten regulären
Abschlüsse ab 1022 BF, zwölf Kombinationen für Leibmagier und vier für
Seekriegsmagier, der Austausch mit Mirham, die Bindung der Kugel und
der Besondere Besitz je Zweig.

Alpha.109 gibt das [Kampfseminar Andergast](docs/plans/andergast.md)
für die reguläre Ausbildung frei. Sechs Figuren belegen die drei
üblichen Kulturen, beide Ersatzrabatte bei doppeltem Waldkundig,
die Meisterparade und die neuen Punktvorteile. Alle 65 zusätzlichen
Formeln wurden aktiviert und gesteigert.

Alpha.110 gibt die [Akademie der Geistreisen zu Belhanka](docs/plans/belhanka.md)
frei. Acht Figuren decken beide Kulturen, die Sprachrollen und den
Tausch der Merkmalskenntnis ab. Der Assistent schließt auch frei
benannte Vorurteile aus und bietet Wohlklang an. Geprüft sind
die 21 Startzauber und 57 weitere Formeln für beide Kenntnisse.

Alpha.111 gibt die [Halle des vollendeten Kampfes zu Bethana](docs/plans/bethana.md)
frei. Acht Figuren decken beide Kulturen, beide Startzauber, vier Waffen,
die zwei Kampfstile und den Wechsel von Weiß über die gildenlose Zeit
zu Grau ab. Die Prüfung umfasst 21 Startzauber und je 58 weitere Formeln.

Alpha.112 gibt die [Dunkle Halle der Geister zu Brabak](docs/plans/brabak.md)
frei. Acht Figuren decken die acht Spruchkombinationen ab. Die Prüfung
umfasst beide Bannkreise, die Grundkenntnisse der Wahren Namen,
Invocatio Integra, die Konstruktionsthesen und den Besonderen Besitz.

55 von 725 Bestandsprofilen sind freigegeben, darunter 50 von 63 Magierprofilen.
670 Bestandsprofile und zwölf Ergänzungen bleiben offen.

**Als Nächstes** beide Ausbildungszweige in Donnerbach ab WdH3 S. 177 fachlich
prüfen und den Abschluss an vollständigen Figuren belegen.

Offen bleiben weitere Sprach- und
Schriftbindungen, die wohnortabhängige Zweitsprache, freiwillige Merkmale,
Kulturkunde und vollständige Referenzhelden. Zum Bestand von 725 Profilen
kommen zwölf Ergänzungen. Die fünf Einzelfreigaben aus Alpha.61 bleiben erhalten.
`CORE-005` ist weiterhin in Bearbeitung.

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

### Fernhändler: Fremdsprachen und Schriften (2026-11-17)

Der begrenzte Teilauftrag `fh-rest-02` ist einschließlich Kauffahrer umgesetzt.
Schema 17 ergänzt den neutralen Vertrag `sprach-schriftwahl`; private Regeldaten
alpha.16 ersetzen genau die vier bisherigen Sprach-/Schriftklauseln.
[ADR 0041](docs/adr/0041-sprach-und-schriftgebundene-paketwahl.md) dokumentiert
Regeldatenvertrag, Rust-Auswertung, Wizard und Speicherung. Die private Quellen-
und Fallmatrix steht unter `qa/fernhaendler-sprachen*`.

Vier verschiedene Fremdsprachen erhalten zweimal +6 und zweimal +2. Die
kulturgebundene Muttersprache ist ausgeschlossen; ihre Schrift +6 wird auch
bei eindeutiger Bindung ausdrücklich gewählt. Die passende Schrift +4 stammt
aus einer belegten Einzelsprachzuordnung zu bekannten bzw. gültig gewählten
Sprachen. Diese Auslegung von „passend“ ist in der Quellenmatrix begründet.
Dieselbe Schrift kann beide Boni erhalten. Kulturwerte und eigene Steigerungen
bleiben erhalten; die konkrete Komplexitätsgrenze wird geprüft. Unvollständige
oder ungültige Wahlen vergeben keine Teilboni. Schriftlose, ungeklärte oder
mehrdeutige Muttersprachen bleiben konkrete offene Fälle ohne Ersatzbonus.

Der Wizard zeigt die vier Wahlgruppen ohne Vorauswahl. Änderungen an Kultur
oder Sprachen berechnen die zulässigen Schriften neu; entfallene Entscheidungen
werden vor der Übernahme gemeldet. Kauffahrer erbt den Basisblock genau einmal.
Die bestehende Heldendatei bewahrt sämtliche Entscheidungen ohne Formatmigration.
Neun neutrale Engine-Tests und ein zusätzlicher UI-Test sichern den öffentlichen
Vertrag; die private Matrix registriert 31 Rust-Fälle und einen Windows-Fall.

Vier vollständige Originalseiten sind visuell geprüft und mit PDF-/Beleghashes
gebunden. Der historische Schema- und Auditbestand bleibt erhalten. Importabgleich
und Drucknachweise berücksichtigen alpha.16. Die vier Druckprofile ändern nur
Paketversion, Prüfsumme und Schema; 50 von 57 privaten PDF-Seiten sind pixelgleich,
die sieben geänderten Dokumentstand-Seiten sind visuell geprüft. Alle 149
PDF-Feldzuordnungen bestehen.

Das erzeugte Paket umfasst 40.268.925 Byte; seine Manifest-Prüfsumme lautet
`463ba6f92aeac113d8fdef2a4bb8e14128717dd87c5ce467ba947dccb8c7784c`.
`RKP-Sprachen und Schriften starten.bat` öffnet den separaten Arbeitsstand.
Beide vollständigen `pnpm check`-Läufe bestehen, einschließlich 321 privater
Node-Tests, 69 UI-Tests und der öffentlichen Rust-Prüfungen. Auch die gezielten
31 neuen Rust-Fälle bestehen. Die historische Schema-12-Hirtenprüfung klammert
den späteren Sprachblock aus; die Nachteilswahl-Regression berücksichtigt die
vier jetzt geschlossenen Sprachklauseln. Beide betroffenen Testgruppen bestehen.
Der globale WDIO-Wrapper verwendet für den ausführlichen Sprach-/Schriftfall
nun dieselben fünf Minuten wie dessen individuelles Mocha-Limit. Die Dialogtests
für Sprach- und Nachteilswahl synchronisieren den Mock während der Wartebedingung
ausdrücklich: Der Dialog entsteht erst nach der asynchronen Rust-Vorschau.
Vollständige private Rust-Abnahme: 403 Tests ohne Fehler oder übersprungene Fälle,
einschließlich aller 31 neuen Fachfälle und aller 539 technischen Professionspfade.
Die Windows-Abnahme umfasst alle 16 Szenarien: 15 bestehen im Gesamtlauf; nach
Korrektur des Dialog-Timeouts bestehen beide betroffenen Dialogtests zusammen
in einer frischen Sitzung. Damit ist auch der neue Sprach-/Schriftfall samt
Kauffahrer, Verlustabbruch, Bestätigung und Dateiroundtrip vollständig geprüft.
Der frühere Handwerker-Hänger trat weder im isolierten Referenzfall noch in den
vier vollständigen Erstellungen des anschließenden Gesamtlaufs erneut auf.
Die normale Desktop-EXE ist anschließend neu gebaut; E2E-Grenze, App-Versionen
und die Trennung vom privaten Regelpaket sind erneut geprüft.

Nach alpha.16 waren noch 27 Fernhändler-/Kauffahrer-Pfade offen.
Allgemeine Sprachlernregeln, Dialekt-/Zeitalterkatalog, SE-Ersatzwahl,
weitere Hirten-/Novadikontexte und vollständige RKP-Freigabe bleiben separat.

### Fernhändler: Grundausrüstung (2026-11-18)

Der begrenzte Teilauftrag `fh-rest-03` ersetzt zwölf offene Gegenstandsreferenzen
und drei Ausrüstungsklauseln durch einen Quellenblock in Schema 18 / alpha.17.
Er enthält 13 feste Positionen, darunter 20 Blatt Papier, und zwei ausdrückliche
Wahlen. Beide Wahlen zusammen ergeben 15 Positionen mit 34 Stück.
Kauffahrer erbt den Basisbestand einmal.

Mantel und Umhang sind wählbar. Die Nahkampfwaffe folgt dem gewählten
Kampftalent: Keule bei Hiebwaffen, Säbel bei Säbel oder Kampfstab bei Stäben.
Die begrenzte Ableitung aus dem Entdeckerprofil und die Waffenwerte sind in
`qa/fernhaendler-ausruestung.md` des privaten Regelwerks belegt. Der Wizard
meldet beim Talentwechsel eine entfallene Waffe vor der Übernahme.
Grundausrüstung und eigene Käufe werden getrennt geführt. Der Bestand ist
in Wizard, Heldendatei und Druckprojektion verfügbar. Den neutralen Vertrag
beschreibt [ADR 0042](docs/adr/0042-grundausruestung-mit-mengen-und-wahlen.md).

Beide `pnpm check` sind bestanden, einschließlich 69 Oberflächenprüfungen und
324 privaten Node-Tests. Die vollständige private Abnahme besteht mit 418
Rust-Tests und allen 17 Windows-Szenarien. Darunter sind die 15 neuen
Rust-Fälle und der Windows-Dateirundlauf aus der Fallmatrix. Der Ausrüstungsfall
besteht auch im gezielten Wiederholungslauf mit der Bestandsliste über die
volle Formularbreite.

Das gebaute und geprüfte Arbeitsregelpaket umfasst 40.282.906 Byte.
Seine Manifest-Prüfsumme lautet
`992b5c13c561c4e43247b584d0113304aac9b351be9de0972a5d69319bdba72a`.
Die Datenabdeckung bestätigt 2.445 Katalogeinträge und 3.560 freigegebene
ausstehende Referenzen. Das RKP-Vollständigkeitsgate meldet 0 fehlende und
724 noch nicht vollständig freigegebene Einträge. Der Druckvergleich umfasst
57 private Seiten. 50 sind pixelgleich zu alpha.16, sieben zeigen den neuen
Paketstand. Alle 149 Feldzuordnungen bestehen.

Auf die Grundausrüstung folgte der Teilauftrag zum Besonderen Besitz.

### Fernhändler: Besonderer Besitz (2026-11-18)

`fh-rest-04` schließt die Besitzklausel der Basis und die als Sonderfertigkeit
erfasste Beteiligung des Kauffahrers. Schema 19 / alpha.18 verwendet eine
Einzelwahl mit drei Grundoptionen und einer zusätzlichen Kauffahrer-Option.
Der Vorteil schaltet die Wahl frei. Rust berechnet die GP der Stufen 1 bis 5
aus den Regeldaten und prüft ab Stufe 2 die Freigabe des konkreten Besitzes.
Variantenwechsel und Vorteilsentfernung melden entfallene Entscheidungen.

Die 15 Rust-Fälle und der Windows-Fall stehen mit dem Quellenabgleich in der
privaten `qa/fernhaendler-besitz.md`. Der Vertrag steht in
[ADR 0043](docs/adr/0043-besitzwahl-mit-vorteil.md).

Beide `pnpm check` sind bestanden, einschließlich 69 Oberflächenprüfungen
und 327 privaten Node-Tests. Über Hauptlauf und gezielte Fortsetzung bestehen
alle 433 privaten Rust-Fälle. Die Windows-Abnahme besteht mit allen
18 Szenarien. Der Besitzfall prüft Freigabe, Dateirundlauf und bestätigten
Verlust der Beteiligung beim Variantenwechsel.

Das reproduzierbar gebaute Arbeitsregelpaket umfasst 40.289.652 Byte. Seine
Manifest-Prüfsumme lautet
`d40c64b956b91a1a5d7cb0e414db99898aec24b2c79a31d1657d04d984b3be7b`.
Die Datenabdeckung zählt 2.449 Katalogeinträge und 3.559 dokumentierte
ausstehende Referenzen. Das RKP-Vollständigkeitsgate meldet 0 fehlende und
724 noch nicht vollständig freigegebene Einträge. Der Druckvergleich
umfasst 57 private Seiten. 50 sind pixelgleich zu alpha.17, sieben zeigen
den neuen Paketstand. Alle 149 Feldzuordnungen bestehen.

Darauf folgte `fh-rest-05` mit den Merkmalshinweisen und der Sprachbegabung.

### Fernhändler und Kauffahrer – Merkmalshinweise und Sprachbegabung (2026-11-18)

`fh-rest-05` ordnet sechs Empfehlungen und vier Hinweise auf ungeeignete
Merkmale in Schema 20 / alpha.19 zu. Kauffahrer erbt die Hinweise der Basis
und ergänzt Meeresangst. Neun Kaufdefinitionen bleiben offen und werden als
solche angezeigt. Der freiwillige Gruppenvorteil kostet 10 GP. In Rust
wirkt die günstigere Spalte auf Aktivierung und Steigerung von Sprachen und
Schriften. Die Talentgrenze berücksichtigt die beteiligten Eigenschaften
und die Komplexität. Die private Quellen- und Fallmatrix steht unter
`qa/fernhaendler-merkmale.md`. Die Wechselwirkung mit Gedächtnisvorteilen
gehört zur Wirkungsabnahme dieser Vorteile.

Beide `pnpm check` sind bestanden, einschließlich 69 Oberflächen- und 330
privater Node-Tests. Im Haupt- und gezielten Nachlauf bestehen alle 450
privaten Rust-Fälle, davon 17 zum Teilauftrag. Alle 19 Windows-Szenarien
sind bestanden. Der neue Wizard-Fall prüft die Hinweisanzeige, Kauf und
Entfernung der Begabung sowie ihren Erhalt beim Wechsel zu Kauffahrer.

Zwei bytegleiche Paketbuilds ergeben 40.291.073 Byte.
Die Manifest-Prüfsumme lautet
`a2c2472fdba375b1bb908bb0616f6823035fd06bced2a206d4e8ea629a8cbbee`.
Der Datencheck zählt 2.450 Einträge und 3.560 dokumentierte ausstehende
Referenzen. Die 149 Druckfeldnachweise sind geprüft. 50 von 57 privaten
Druckseiten sind pixelgleich zu alpha.18. Auf sieben Seiten ändert sich
die angezeigte Paketversion.

### Referenzabnahme Fernhändler und Kauffahrer (2026-11-18)

Beide Pfade sind mit Schema 20 / alpha.19 durchgängig geprüft. Sie beginnen
mit Mittelländer und Mittelländischer Landbevölkerung ohne Kulturvariante.
Die kombinierten Professionswahlen, die Kampfaufteilung und der besondere
Besitz des Kauffahrers funktionieren im Zusammenhang. Beide Entwürfe
erreichen den Abschluss mit 0 GP Restsaldo und 460 unverbrauchten Start-AP.
Die Heldendatei in Format 6 lässt sich speichern und mit allen Eingaben und
Prüfergebnissen wieder öffnen. Die Druckprojektion trägt den Entwurfstatus.

Der Abschluss lautet bei beiden Figuren `pruefbar`. Alle 21 blockierenden
Meldungen entstehen in der Kultur. Sechs betreffen den Berufszugang,
vierzehn die beiden Handwerkswahlen samt fragmentierter Optionsliste und
eine die Kulturkunde. Die Meldungen werden derzeit der Profession
zugeordnet. Acht beziehungsweise neun offene Professionsreferenzen
betreffen allein Merkmalshinweise. Auch der Erwerb des verbilligten
SF-Angebots und die freie Ausgabe der Start-AP sind im Wizard offen.
Die Einzelfunde samt Quellseiten und Datenpfaden stehen in
`regelwerk/qa/fernhaendler-referenz.md`. Je zwei gezielte Rust-, Windows-
und Datenabgleichsfälle sind bestanden. Der Gesamtcheck im Regelwerk
besteht mit 332 Node-Tests. Der normale Desktop-Build ist geprüft.

Das RKP-Vollständigkeitsgate zählt 0 fehlende und 724 noch nicht
vollständig freigegebene Einträge.

### Mittelländische Landbevölkerung – zwei Handwerkswahlen (2026-11-18)

Alpha.20 bildet die gemeinsame Liste der 13 Handwerke aus WdH3
Buchseite 42 / PDF-Seite 43 in zwei Pflichtwahlen ab. Der Wizard zeigt
`Handwerk (+2)` und `Handwerk (+1)` und sperrt jeweils das in der
anderen Gruppe gewählte Talent. Die Rust-Auswertung weist die Zuschläge
der Kultur zu, prüft beide Gruppen und addiert die Werte aus Profession
und Variante. Die Quellen- und Fallmatrix steht in
`regelwerk/qa/landbevoelkerung-handwerkswahlen.md`.

Acht Rust- und zwei Windows-Abnahmefälle bestehen. Beide `pnpm check`
sind bestanden, einschließlich 70 Oberflächentests im Heldenprogramm und
332 Node-Tests im Regelwerk. Der Datencheck zählt 2.450 Einträge und 3.560
dokumentierte ausstehende Referenzen. Zwei bytegleiche Paketbuilds ergeben
40.289.340 Byte und die Manifest-Prüfsumme
`8d28b3091eeeb459fd174ebedf79563842b590704ff8ee3d8f5b137086a730a0`.
Die 149 Druckfeldnachweise sind geprüft. 50 von 57 privaten Druckseiten
sind pixelgleich zu alpha.19. Sieben Seiten zeigen die neue Paketversion.

Die 14 Handwerksfragmente entfallen. Beide Referenzpfade enthalten die
neuen Wahlen und enden in alpha.20 mit sieben Kulturmeldungen.

### Mittelländische Landbevölkerung – Kulturkunde der Heimatregion (2026-11-19)

Schema 20 / alpha.21 vergibt eine automatische Kulturkunde für 0 GP und
0 AP. Weiden und Greifenfurt sowie Jilaskan ergeben Mittelreich. Die
borbaradianisch besetzten Gebiete ergeben Schwarze Lande. Lässt die
Kulturvariante die Heimat offen, fragt der Wizard nach Mittelreich,
Bornland oder Schwarze Lande. Die Vergabe bleibt beim Variantenwechsel
an den aktuellen Kulturkontext gebunden. Quellen- und Fallmatrix stehen
in `regelwerk/qa/landbevoelkerung-kulturkunde.md`.

Acht Rust- und zwei Windows-Abnahmefälle sind bestanden. Beide
`pnpm check` bestehen mit 71 Oberflächentests im Heldenprogramm und
332 Node-Tests im Regelwerk. Der Datencheck zählt 2.452 Katalogeinträge
und 3.560 dokumentierte ausstehende Referenzen. Zwei bytegleiche
Paketbuilds ergeben 40.304.234 Byte und die Manifest-Prüfsumme
`73dcba7415ba50899b89b4d125e1877f07eb09947c65729470ac1f95bc21688c`.
Geprüft sind auch 149 Druckfeldnachweise und 57 private Druckseiten.
Das erweiterte Druckmuster umfasst beide neuen Heimatkunde-Profile.

Die sechs verbleibenden Kulturmeldungen der beiden Referenzpfade
betreffen den Berufszugang. CORE-005 bleibt `in-progress`. Der nächste
begrenzte Auftrag ist der typisierte **Zugang zu reisenden Professionen**
aus WdH3 Buchseite 41, einschließlich Fernhändler und des Profils
Kauffahrer. Die übrigen fünf Berufsgruppen folgen gesondert.

### Mittelländische Landbevölkerung – reisende Professionen (2026-11-19)

Schema 20 / alpha.22 bindet den Kulturzugang aus WdH3 Buchseite 41 an
18 Grundprofessionen. Alle 41 Varianten und Pflichtprofile erben ihn über
ihre Basis, darunter Kauffahrer über Fernhändler. Der Wizard zeigt den
bestätigten Zugang aus der Rust-Auswertung. Offene Zugänge anderer
Professionsgruppen werden an der jeweiligen Berufswahl geprüft.
Berufsvoraussetzungen und Pflichtprofile bleiben wirksam. Quellen- und
Fallmatrix stehen in `regelwerk/qa/landbevoelkerung-reisende.md`.

Fernhändler und Kauffahrer erreichen nach allen Pflichtwahlen den Status
`regelkonform`. Die Dateien im Format 6 behalten ihre Kulturwahlen,
Professionseffekte, 0 GP Restsaldo und 460 unverbrauchte Start-AP beim
Wiederöffnen.

Neun Rust- und zwei native Windows-Abnahmefälle bestehen. Kauffahrer
bestand im Einzellauf mit einem Zehn-Minuten-Limit für den Testtreiber,
nachdem der gemeinsame Lauf das Standardlimit erreicht hatte. Der
Schema-12-Hirtenfall besteht mit alpha.21 und alpha.22 nach Bereinigung
des Testpakets um spätere Heimatkunde-Kontexte. Insgesamt bestehen
471 private Rust-Konformitätstests. Darunter ist die Auswertung
aller 539 Professionspfade.

Beide `pnpm check` sind bestanden, einschließlich 71 Oberflächentests
im Heldenprogramm und 332 Node-Tests im Regelwerk. Zwei bytegleiche
Paketbuilds ergeben 40.311.750 Byte und die Manifest-Prüfsumme
`e57a742ab30abb8d5f667d0aa7a85dba55a18e9b1173bd1111f20d8d4e6c1c97`.
Die Datenprüfung zählt 2.452 Katalogeinträge und 3.565 dokumentierte
ausstehende Referenzen. Die Druckabnahme prüft 149 Feldnachweise.
50 von 57 privaten Druckseiten sind pixelgleich zu alpha.21. Auf sieben
Seiten ändert sich die Ziffer der Paketversion. Das RKP-Vollständigkeitsgate
meldet 0 fehlende und 724 noch nicht vollständig freigegebene Pakete.

In alpha.22 blieb der Zugang zu fünf weiteren Professionsgruppen offen.

### Mittelländische Landbevölkerung – kriegerische Professionen (2026-11-19)

Schema 20 / alpha.23 erfasst 16 bestätigte Grundprofessionen und
55 Varianten und Pflichtprofile. Die Ausnahmen für Gladiator,
Schwertgeselle und Stammeskrieger sperren zwölf Grundprofessionen und
17 abgeleitete Pfade. Die Ausnahme greift auch beim Schaukämpfer,
Ferkina-Krieger und Novadischen Wüstenkrieger. Jahrmarktskämpfer und
Aranischer Sippenkrieger erhalten kulturellen Zugang.

Der Wizard zeigt die ausdrückliche Sperre aus derselben Rust-Auswertung
wie für Haupt- und Zusatzprofessionen. Andere offene Professionsgruppen
führen weiterhin ihre jeweiligen Quellklauseln. Berufsvoraussetzungen
und Pflichtprofile werden zusätzlich geprüft. Quellen- und Fallmatrix
stehen in `regelwerk/qa/landbevoelkerung-kriegerisch.md`.

Neun Rust-Abnahmefälle und der native Windows-Fall bestehen. Windows
zeigt alle drei Ausnahmen, sperrt das Schaukämpfer-Profil und lehnt
die Übernahme des Gladiators ab. Dorfbüttel lässt sich übernehmen.
Die älteren Reise- und Fernhändler-Referenzfälle bestehen ebenfalls.
Die 149 Druckfeldnachweise sind geprüft. 50 von 57 privaten Druckseiten
sind pixelgleich zu alpha.22. Sieben Seiten zeigen die neue Versionsziffer.

Beide `pnpm check` sind bestanden, einschließlich 71 Oberflächentests
im Heldenprogramm und 332 Node-Tests im Regelwerk. Zwei bytegleiche
Paketbuilds ergeben 40.322.478 Byte und die Manifest-Prüfsumme
`f9198fe0e3f11821eb30d81ea18653ce2a1ce590346936091ff1389493334be3`.
Die Datenprüfung zählt 2.452 Katalogeinträge und 3.564 dokumentierte
ausstehende Referenzen. Das RKP-Vollständigkeitsgate meldet
0 fehlende und 724 noch nicht vollständig freigegebene Pakete.

In alpha.23 blieb der Zugang zu vier weiteren Professionsgruppen offen.

### Mittelländische Landbevölkerung – gesellschaftliche Professionen (2026-11-19)

Schema 20 / alpha.24 bildet 18 gesellschaftliche Grundprofessionen
und 34 Varianten und Pflichtprofile nach WdH3 ab. Zehn Grundprofessionen
und 21 abgeleitete Pfade erhalten kulturellen Zugang. Bettler, Einbrecher,
Spitzel und Taugenichts sind mit ihren sechs abgeleiteten Pfaden
ausgeschlossen.

Hofkünstler, Höfling, Schriftsteller, Privatlehrer und sieben abgeleitete
Pfade setzen die gewählte Kulturangabe **Adelshof (Berufsumfeld)** voraus.
Sie kostet 0 GP und wird in der Heldendatei gespeichert. Der Wizard
benennt die erforderliche Angabe bei fehlendem Zugang. Die Rust-Auswertung
prüft Haupt- und Zusatzprofessionen und erkennt die Abwahl des Adelshofs.
Beim Kulturwechsel entfällt die zugehörige Angabe. Landadel hat eigene
Voraussetzungen. Quellen- und Fallmatrix stehen in
`regelwerk/qa/landbevoelkerung-gesellschaftlich.md`.

Neun Rust-Abnahmefälle und der native Windows-Fall bestehen. Der Wizard
lehnt Höfling ohne Adelshof ab. Mit gewählter Hofangabe übernimmt er
Höfling und zeigt Bettler weiterhin als gesperrt. Die bisherigen
Reise-, Kämpfer- und Fernhändler-Referenzfälle bestehen ebenfalls.

Beide `pnpm check` sind bestanden, einschließlich 71 Oberflächentests
im Heldenprogramm und 332 Node-Tests im Regelwerk. Zwei bytegleiche
Paketbuilds ergeben 40.330.573 Byte und die Manifest-Prüfsumme
`a4fa58d008f430351eef953de8f7c0be053290186701f30673ce40c8e33df62f`.
Die Datenprüfung zählt 2.453 Katalogeinträge und 3.563 dokumentierte
ausstehende Referenzen. `pnpm docs:pdf:check` bestätigt 149 Feldnachweise.
50 von 57 privaten Druckseiten sind pixelgleich zu alpha.23. Sieben
Seiten zeigen die neue Versionsziffer. Das RKP-Vollständigkeitsgate
meldet 0 fehlende und 724 noch nicht vollständig freigegebene Pakete.

In alpha.24 blieb der Zugang zu drei weiteren Professionsgruppen offen.

### Mittelländische Landbevölkerung – handwerkliche Professionen (2026-11-19)

Schema 20 / alpha.25 erfasst 12 Grundprofessionen und 61 vorhandene
Varianten und Pflichtprofile. Neun Grundprofessionen und 37 abgeleitete
Pfade erhalten Zugang. Gelehrte und Edelhandwerker sind einschließlich
ihrer 18 abgeleiteten Profile gesperrt. Domestik und seine sechs
Pflichtprofile setzen die gewählte Kulturangabe **Adelshof (Berufsumfeld)**
voraus. Dieselbe Rust-Prüfung gilt für Haupt- und Zusatzprofessionen.
Der Wizard nennt die fehlende Hofangabe und prüft Pflichtprofil und
Berufswahlen. Quellen- und Fallmatrix stehen in
`regelwerk/qa/landbevoelkerung-handwerklich.md`.

Acht Rust-Abnahmefälle und der native Windows-Fall bestehen. Die
Reise-, Kämpfer-, Gesellschafts- und Fernhändler-Referenzfälle sind
ebenfalls bestanden. Der native Wizard weist Domestik ohne Hofangabe
ab und übernimmt mit Adelshof das Profil Hausdiener nach den beiden
Talentwahlen. Beide Ausschlüsse werden auch am Hof angezeigt.

Beide `pnpm check` sind bestanden, einschließlich 332 Node-Tests im
Regelwerk. Zwei bytegleiche Paketbuilds ergeben 40.334.284 Byte und
die Manifest-Prüfsumme
`c5809a289aa3d3d1795a4be95123bc7708224d00da10ba82651bc81393862677`.
Die Datenprüfung zählt 2.453 Katalogeinträge und 3.562 dokumentierte
ausstehende Referenzen. Die separate RKP-Vollständigkeitsprüfung meldet
0 fehlende und 724 noch nicht vollständig freigegebene Pakete.

`pnpm docs:pdf:check` bestätigt 149 Feldnachweise. 50 von 57 privaten
PDF-Seiten sind pixelgleich zu alpha.24. Auf den sieben übrigen Seiten
wurde die neue Paketversionsziffer visuell geprüft.

Der eigene Mawdli-Pfad ist im Gelehrtenkatalog nachzutragen. Seine
Quellangaben stehen derzeit unter Mathematikus. Für Schreiner/Tischler
und die Domestikprofile sind weitere Berufsregeln offen, etwa die
Berufs- und Ortsentscheidungen für den Schreiner der Landbevölkerung
und Haushaltsschriften beim Hausdiener. Für den Erzieher der Achaz
sind KL 12, IN 14 und die Rasse Achaz als eigene Profilvoraussetzungen
nachzutragen.

In alpha.25 blieben zwei Professionsgruppen offen.

### Mittelländische Landbevölkerung – magische Professionen (2026-11-19)

Schema 20 / alpha.26 formalisiert die in WdH3 S. 41 genannten
magischen Zugänge. Sieben Grundprofessionen und 104 abgeleitete Pfade
erhalten kulturellen Zugang. Der Konzilsdruide ist im Laufzeitkatalog
ein eigener Basispfad aus der Druidenfamilie. Magierakademien,
Lehrmeister und ihre Profile folgen dem Standardmagier.

Die Sperre für Sumupriester greift am Pflichtprofil des Druiden,
einschließlich der Wahl über Breitgefächerte Bildung oder Veteran.
Zwölf weitere Grundprofessionen des Magiekapitels mit 31 abgeleiteten
Pfaden sind ausdrücklich ausgeschlossen. Der Gaukler-Tänzer folgt
der Tänzerbasis. Geweihte und Bannstrahler gehören zur gesonderten
priesterlichen Prüfung. Quellen- und Fallmatrix stehen in
`regelwerk/qa/landbevoelkerung-magisch.md`.

Sieben neue Rust-Abnahmefälle, die bisherigen Kulturzugangstests
und beide Fernhändler-Referenzpfade sind bestanden. Der native
Windows-Fall weist Geode ab, sperrt das Sumupriester-Profil und
übernimmt Druide mit Mehrer der Macht.

Beide `pnpm check` sind bestanden, einschließlich 71 Oberflächentests
im Heldenprogramm und 332 Node-Tests im Regelwerk. Zwei bytegleiche
Paketbuilds ergeben 40.341.731 Byte und die Manifest-Prüfsumme
`a9aaca62f83ad8d217a3ff1954f3c676c8a2750f6dd88ea6f3a6a4e008c85654`. Die Datenprüfung
zählt 2.453 Katalogeinträge und 3.561 dokumentierte ausstehende Referenzen.
Die separate RKP-Vollständigkeitsprüfung meldet 0 fehlende und 724 noch
nicht vollständig freigegebene Pakete.

`pnpm docs:pdf:check` bestätigt 149 Feldnachweise. 50 von 57 privaten
PDF-Seiten sind pixelgleich zu alpha.25. Auf den übrigen sieben Seiten
wurde die neue Paketversionsziffer visuell geprüft.

Die Katalogstruktur und Herkunftsvoraussetzungen einzelner
Alchimistenprofile bleiben auszuarbeiten. Für den Sumupriester
ist CH 11 als eigene Berufsvoraussetzung zu formalisieren.

In alpha.26 blieb der priesterliche Zugang noch offen.

### Mittelländische Landbevölkerung – priesterliche Professionen (2026-11-20)

Schema 20 / alpha.27 bildet den Zugang zum Zwölfgötterkult nach
WdH3 S. 41 ab. 15 Grundprofessionen und 31 abgeleitete Profile
sind kulturell zugänglich. Bannstrahler und Golgariten benötigen
das jeweilige geweihte Pflichtprofil. 25 Grundprofessionen und 29
Profile sind ausgeschlossen. Damit sind alle 135 Grundprofessionen
für die Mittelländische Landbevölkerung zugeordnet.

Rust prüft erfasste Bedingungen und Ausschlüsse bei Breitgefächerter
Bildung und Veteran auch mit geschlossener Liste. Erfüllte Zugänge
werden weiterhin im Wizard angezeigt. Für unzugeordnete Zusatzpfade
älterer Pakete mit lückenhaften Listen gilt deren bisherige Behandlung.
Quellen- und Fallmatrix stehen in
`regelwerk/qa/landbevoelkerung-priesterlich.md`.

Fünf private Rust-Abnahmefälle und zwei neue Regelkern-Regressionstests
sind bestanden. Die älteren Kultur-, Fernhändler- und Kauffahrerfälle
sowie der Release-Katalogtest für alle 539 Professionspfade bestehen.
Der native Windows-Test weist den Gravesh-Priester ab, sperrt das
Sumupriester-Profil und übernimmt Peraine mit ländlichem Noviziat.

Beide `pnpm check` sind bestanden, einschließlich 71 Oberflächentests
im Heldenprogramm und 332 Node-Tests im Regelwerk. Zwei bytegleiche
Paketbuilds ergeben 40.359.367 Byte und die Manifest-Prüfsumme
`459b37fc5afb7edc56c67ef6a8a869e872bd0316e253b5b8a2e8ebb55249a28c`. Die Datenprüfung
zählt 2.453 Katalogeinträge und 3.560 dokumentierte ausstehende Referenzen.
Die separate RKP-Vollständigkeitsprüfung meldet 0 fehlende und 724 noch
nicht vollständig freigegebene Pakete.

`pnpm docs:pdf:check` bestätigt 149 Feldnachweise. 50 von 57 privaten
PDF-Seiten sind pixelgleich zu alpha.26. Auf den übrigen sieben Seiten
wurde die neue Paketversionsziffer visuell geprüft.

Offen sind die Katalogbindungen der Rahja-Laienprofile und der
Bruderschaft des Lodernden Feuers sowie drei Phex-Varianten aus
WdH3 S. 220–221.

### Referenzabnahme – Peraine mit ländlichem Noviziat (2026-11-21)

Mit alpha.27 führt der Wizard von Mittelländer und Mittelländischer
Landbevölkerung über Peraine, ländliches Noviziat und Viehzucht bis
zur Abschlussprüfung. Der native Windows-Test speichert über
**Speichern unter** eine Heldendatei im Format 6 und öffnet sie in
einer neuen Sitzung. Die vollständigen Wahlen, Werte und
Prüfmeldungen stimmen überein. Der Rust-Fall prüft zusätzlich die
erneute Auswertung und Druckprojektion.

Bei 0 GP und 520 AP hat der Entwurf den Status `pruefbar`.
63 blockierende Meldungen `REGEL_AUSSTEHEND` sind dem Berufsschritt
zugeordnet. Sie enthalten noch offene Pflichtregeln, blockierend
übertragene Merkmalshinweise und fremde Quellfragmente. Dazu kommen
falsche Auswertungen wie 48 KaP und ein SO-Rahmen von 7–13. WdH3
S. 222 belegt 24 KaP und SO 7–11.

Rust-Referenzfall, nativer Windows-Fall und `pnpm check` im Regelwerk
sind bestanden. Die Quellen, Testeingaben und offenen Berufsregeln
stehen in `regelwerk/qa/peraine-referenz.md`.

### Peraine-Basis und ländliches Noviziat bereinigt (2026-11-21)

Alpha.28 begrenzt Basis und Pflichtprofil auf WdH3 S. 222 / PDF 223.
CH 12 ist als Voraussetzung typisiert. Der Transfer hat die fremden
Therbûniten- und Ingerimm-Fragmente, ihre Voraussetzungen und Zuschläge
sowie den unbelegten Zeitaufwandsmarker entfernt. Die Basis gibt
MR +1 und 24 KaP bei SO 7–11. Das ländliche Noviziat kostet 11 GP und
vergibt seine elf Talentboni und die Wahl Viehzucht oder Winzer +2.

Bei 0 GP und 520 Start-AP ergibt sich Startalter 18. Der Entwurf bleibt
`pruefbar`. Die 31 Abschlussblocker aus dem Berufspfad sind S. 222
zugeordnet. Dazu gehören echte offene Berufsregeln und bisher als
offene Operationen übertragene Merkmalshinweise. Die Quellenprüfung,
Paketbindung und erneute Abnahme stehen in
`regelwerk/qa/peraine-referenz.md`.

Der Rust-Referenzfall, der Datenabgleich und der native Windows-Test
sind bestanden. Speichern und Wiederöffnen im Format 6 erhalten
Wahlen, Befunde, Werte und Paketbindung. Der Rust-Fall prüft zusätzlich
CH 11, CH 12, die erneute Auswertung und den Entwurfsdruck.

`pnpm check` im Regelwerk ist mit 333 Node-Tests bestanden. Zwei
bytegleiche Paketbuilds ergeben 40.331.688 Byte und die
Manifest-Prüfsumme
`141b73edbde40b557a2acf027fb4dc44c3adace6be718259ec15393cba3f1738`.
`pnpm docs:pdf:check` bestätigt 149 Feldnachweise. Im Seitenvergleich
zu alpha.27 betrifft die Änderung die Paketversionsziffer auf sieben
von 57 privaten Druckseiten.

### Peraine-Weihe und automatische Merkmale (2026-11-21)

Schema 21 / alpha.29 bindet die Peraine-Weihe an die Grundprofession.
Beide Noviziate erhalten Geweiht für die zwölfgöttliche Kirche,
Moralkodex 6 und Verpflichtungen gegenüber der Peraine-Kirche. Rust
vergibt die Merkmale einmalig als Berufsmerkmale ohne zusätzliche GP.
Der Wizard zeigt die Weihe und die Merkmale im Schritt für Vor- und
Nachteile mit Quellenangaben an. Die Weiheanzeige wird beim Öffnen
aus der gespeicherten Professionswahl neu abgeleitet.

Der ländliche Entwurf bleibt bei 0 GP, 24 KaP und 520 Start-AP
`pruefbar`. Drei Berufsklauseln sind aufgelöst, 28 Berufsmeldungen
stehen noch aus. Die Quellen- und Fallmatrix einschließlich des
Paketübergangs steht in `regelwerk/qa/peraine-weihe.md`.

Die gezielten Regelkern-Tests, beide privaten Rust-Fälle und der native
Windows-Referenzfall mit Wiederöffnen der Heldendatei sind bestanden.
Die PDF-Abnahme bestätigt 149 Feldnachweise. Der Regelwerk-Gesamtcheck
mit 334 Node-Tests und alle Stufen des Heldenprogramm-Gesamtchecks
einschließlich der 71 Oberflächentests und des Produktionsbuilds
sind bestanden.

### Peraine-Fremdsprache und Mutterschrift (2026-11-21)

Schema 22 / alpha.30 bindet die zwei Sprachklauseln von WdH3 S. 222
an die Peraine-Grundprofession. Beide Noviziate erben die unabhängigen
Wahlen für die regionale Fremdsprache +6 und die Mutterschrift +4.
Rust addiert die Boni zu vorhandenen Werten und meldet eine
überschrittene Komplexität. Der Wizard speichert beide Wahlen im
Heldendateiformat 6.

Für die Mittelländische Landbevölkerung mit Kulturkunde Mittelreich
stehen die vier Fremdsprachen der Grundkultur zur Wahl. Die
Mutterschrift verwendet die belegten Einzelsprachbindungen aus WdS2.
Weitere Regionen, Jilaskan und fehlende Schriftbindungen werden
als offene Auswahlgrundlagen angezeigt. Die Belege stehen
in der Quellen- und Fallmatrix `regelwerk/qa/peraine-sprachen.md`.

Der ländliche Referenzentwurf behält nach Profilwechsel, Rücksprung und
Wiederöffnen Tulamidya +6 und Kusliker Zeichen +4. Mit 26 offenen
Berufsmeldungen hat er den Status `pruefbar`. Die gezielten Regelkern-
und privaten Rust-Fälle, die native Abnahme und die PDF-Prüfung sind
bestanden. Beide lokalen `pnpm check` sind grün, einschließlich
335 Node-Tests, 71 Oberflächentests und des Windows-Produktionsbuilds.

### Peraine-Handwerkswahl (2026-11-22)

Alpha.31 verwendet in Schema 22 eine Pflichtwahl der Peraine-Basis.
Beide Noviziate vergeben genau einmal +2 für Fahrzeug Lenken,
Lederarbeiten, Schneidern oder Töpfern. Der Wizard zeigt `Handwerk (+2)`
und ordnet fehlende Berufswahlen dem Professionsschritt zu. Die
ländliche Wahl Viehzucht oder Winzer +2 hat einen eigenen Ursprung.

Die Quellen- und Fallmatrix `regelwerk/qa/peraine-handwerk.md` bindet
die Regeldaten und den Paketübergang an WdH3 S. 222. Der Referenzpfad
addiert für Töpfern +1 aus der Kultur und +2 aus dem Beruf.

Alle fünf privaten Peraine-Rust-Fälle und die native Abnahme sind
bestanden. Profilwechsel, Rücksprung und Wiederöffnen im Format 6
erhalten Töpfern 3. Mit 23 offenen Berufsmeldungen hat der Entwurf
den Status `pruefbar`. Beide lokalen `pnpm check` sind grün,
einschließlich 336 Node-Tests, 71 Oberflächentests und des
Windows-Produktionsbuilds. Die PDF-Abnahme bestätigt 149 Feldnachweise.

### Sprachzusätze des städtischen Peraine-Noviziats (2026-11-22)

Schema 23 / alpha.32 bindet die zweite Fremdsprache +3 an das
städtische Pflichtprofil und an die gültige erste Fremdsprache.
Die zweite Sprache muss sich von der Muttersprache und der ersten
Berufsfremdsprache unterscheiden. Der Schriftbonus +2 addiert sich
zur gleichen Mutterschrift wie der Basisbonus +4. Der Wizard zeigt
beide Zuschläge in der bestehenden Schriftwahl.

Beim Wechsel des Pflichtprofils fallen die zweite Sprachwahl und die
zusätzlichen Stadtboni weg. Die gültigen Basiswahlen bleiben erhalten.
Die Quellen- und Fallmatrix steht in `regelwerk/qa/peraine-stadtsprachen.md`.

Der gespeicherte und wieder geöffnete Stadtentwurf hat Tulamidya 6,
Rogolan 3 und Kusliker Zeichen 6 bei 0 GP und 24 KaP. Er bleibt mit
25 offenen Berufsmeldungen `pruefbar`. Die Regelkern-Tests, sechs
private Rust-Fälle, die native Windows-Abnahme und die PDF-Prüfung
sind bestanden. Beide lokalen `pnpm check` sind grün, einschließlich
337 Node-Tests, 71 Oberflächentests und des Windows-Produktionsbuilds.

### Empfohlene und ungeeignete Peraine-Merkmale (2026-11-22)

Alpha.33 erfasst die acht empfohlenen und zwölf ungeeigneten
Merkmale aus WdH3 S. 222 als Hinweise der Grundprofession. Der Wizard
zeigt beide Listen in beiden Noviziaten. Vier Hinweise sind mit
Katalogeinträgen verbunden, bei 16 zeigt er die fehlende Definition
und die Quelle an. Die Listen sind schreibgeschützt und enthalten
für ungeeignete Merkmale den Hinweis auf die Spielleiterzustimmung.

Die Quellen- und Fallmatrix mit der vollständigen Zuordnung steht in
`regelwerk/qa/peraine-merkmale.md`.

Alle sieben privaten Peraine-Rust-Fälle sind bestanden. Die Hinweise
haben keinen Einfluss auf Heldenwerte und GP. Die Referenzentwürfe
haben im Land-Noviziat sieben und im Stadt-Noviziat neun offene
Berufsmeldungen und bleiben `pruefbar`.

Beide nativen Windows-Dateirundläufe und die PDF-Abnahme sind bestanden.
Beide lokalen `pnpm check` sind grün, einschließlich 338 Node-Tests,
71 Oberflächentests und des Windows-Produktionsbuilds.

### Berufsregeln beider Peraine-Noviziate (2026-11-22)

Alpha.34 löst die **sieben Berufsmeldungen des Land-Noviziats** und die
**neun des Stadt-Noviziats** auf. Beide Profile erben Karmalqueste,
Liturgiekenntnis Peraine 7 (3 aus Geweiht und +4 aus der Profession),
16 Liturgien, drei Liturgieverbilligungen und die Grundausrüstung.
Bei gekauftem Vorteil Besonderer Besitz wählen sie Maultier, Pferd,
kleinen Karren oder Heilkunde-Buch.

Das Land-Noviziat erhält Kälbchen- und Dreifachen Saatsegen. Stadt
erhält Lohn der Unverzagten, Fürbitten des Heiligen Therbûn,
die Verbilligung des Segens der Heiligen Noiona und die feste
Talentspezialisierung Kochen (Tränke). Quellen und Abnahmefälle
stehen in `regelwerk/qa/peraine-berufsabschluss.md`.

Die zehn privaten Rust-Fälle und beide nativen Windows-Dateirundläufe
sind bestanden. Beide Referenzhelden sind beim Abschluss und nach
dem Wiederöffnen `regelkonform` mit 0 GP Rest und 0 Prüfmeldungen.
Die lokalen Gesamtchecks beider Repositories sind grün.
Die private Rust-Konformität deckt 519 Fälle ab. Der korrigierte
Schema-12-Hirtentest und die beiden geschärften Fernhändler-Grenzfälle
sind in der gezielten Wiederholung bestanden.

CORE-005 bleibt `in-progress`. Die übrigen RKP-Pfade und ihre
Vollständigkeitsprüfung stehen im [RKP-Plan](docs/plans/freie-rkp-auswahl.md).

### Hirten-Geländekunde mit Wasserbüffelhirte (2026-11-22)

Alpha.35 ergänzt für den tatsächlichen **Sumpfeinsatz mit Wasserbüffeln**
ein ausdrückliches Angebot für **Sumpfkundig**. Zoo-Botanica Aventurica
S. 157 belegt sumpfige Büffelweiden. Wege des Entdeckers S. 28 ordnet
dieses Gelände zu. Der Profilwechsel ersetzt genau den geerbten
Hirtenrabatt durch das Angebot für den Sumpfeinsatz. Wahl, Lernbeleg und
Erwerb bleiben getrennt.

Der Quellenabgleich bestätigt die bisherigen Angebote für Wald,
Gebirge und Steppe. Die Karenweide in der Tundra gehört zur vorhandenen
Steppenoption. Reisbau oder Herkunft allein lassen die Geländeart
offen. Quellen und Abnahmefälle stehen in
`regelwerk/qa/hirtenkontexte.md`.

Das Regelwerk besteht `pnpm check` mit 344 Node-Fällen. Die 19 Rust-Fälle
zur Hirten-Geländekunde und die 71 Web-Tests sind grün. Die native
Windows-Abnahme bestätigt beide Hirtenpfade bis zur wieder geöffneten
Heldendatei und beim Wasserbüffelhirten den Rückwechsel zum Grundprofil.

CORE-005 bleibt `in-progress`. Ortskenntnis und Ausrüstung des Hirten
sowie die vollständigen Novadi-Kulturprofile blieben nach Alpha.35 offen.

### Ortskenntnis für Hirten (2026-11-22)

Alpha.36 setzt die Berufsregel aus WdH3 S. 128 um. Der Grundberuf und alle
sechs Varianten gewähren genau eine enthaltene Ortskenntnis für einen
passenden, frei benannten Weidegrund. Die Geländekunde ist ein eigener
Paketplatz. Beim Kleintierzüchter entfällt nur deren Rabatt.

Im Wizard wird der Weidegrund ausdrücklich benannt. Für den Einsatz erfasst
der Regelkern mindestens sechs Monate am gewählten Ort oder einen anerkannten,
begründeten Reisebeleg. Der Ortsname und sein Beleg bleiben beim Wechsel
zwischen Hirtenvarianten erhalten. Eine neue Benennung verlangt einen neuen
Beleg. Für eine zweite Ortskenntnis muss eine andere Örtlichkeit gewählt
werden. Die Quellen und konkreten Abnahmefälle stehen in
`regelwerk/qa/hirten-ortskenntnis.md`.

Beide `pnpm check` sind grün, einschließlich 72 Web-Tests, 347 privaten
Node-Fällen und regulärem Windows-Build. Der private Konformitätslauf
besteht mit 528 Rust-Fällen, darunter alle 25 Hirten-Fälle.
Die drei nativen Hirten-Fälle sind grün. Der neue Test sichert Ortsname und
Reisebeleg über Profilwechsel, Speichern und Wiederöffnen hinweg.

CORE-005 bleibt `in-progress`. Die Hirten-Ausrüstung und die vollständigen
Novadi-Kulturprofile blieben nach Alpha.36 offen.

### Hirten-Ausrüstung einschließlich aller Varianten (2026-11-22)

Alpha.37 setzt die Grundausrüstung aus WdH3 S. 128 um. Alle sieben Profile
erhalten einen Satz Kleidung, Dolch, Messer, Strick sowie Feuerstein und
Zunder. Nivesenstämme und nivesische Karenhirten erhalten die Nivesentracht.
Der Wizard verlangt eine Wahl aus Hirtenstab, Speer und Keule. Die
Fellweste kann zusätzlich gewählt werden.

Für Besonderen Besitz bietet der Grundberuf wie der Schäfer entweder ein
Schäferkarren-Gespann oder einen abgerichteten Hütehund an. Rinderhirten
haben das erfahrene Pferd mit Sattel und Zaumzeug, Viehdiebe Pferd oder
Hütehund und Karenhirten den Hütehund zur Wahl. Bei Kleintier- und
Wasserbüffelhirten bleibt ein individueller Besitzvorschlag der
Spielleitung vorbehalten. Quellen, Abgrenzungen und Abnahmefälle stehen in
`regelwerk/qa/hirten-ausruestung.md`.

Beide `pnpm check` sind grün, einschließlich 350 Node-Fällen im Regelwerk,
72 Web-Tests und regulärem Windows-Build im Heldenprogramm. Der private
Konformitätslauf besteht mit 537 Rust-Fällen, darunter neun neue
Ausrüstungsfälle. Alle fünf nativen Hirten-Fälle sind bestanden. Die
Heldendatei behält die Besitzwahl des Rinderhirten nach dem Wiederöffnen.

Nach Alpha.37 standen die Novadi-Kulturprofile zur Prüfung an.

### Novadi-Kulturprofile einschließlich Wüstenoasen (2026-11-22)

Alpha.38 setzt die Werteprofile aus WdH3 S. 54–55 und den Sonderfall
Achmad’Sunni aus S. 120 um. Die Zuordnung erfolgt im Kulturschritt.
Der Wizard zeigt die kulturspezifischen Talente, Tulamidya als Muttersprache,
die Wahl zwischen Arroganz und Rachsucht, die Merkmalshinweise und die
Berufszugänge für das gewählte Profil. Die Kulturgabe Kulturkunde (Novadi)
und das Angebot Unauer Schule sind erfasst. Der Wüstenkunde-Lernbeleg
bleibt beim Oasenwechsel erhalten. Quellen und Abnahmefälle stehen in
`regelwerk/qa/novadi-kulturprofile.md`.

Beide `pnpm check` und die zwei nativen Windows-Fälle bestehen. Der
Oasenentwurf behält den Wüstenkunde-Beleg beim Wiederöffnen. Beim
Achmad’Sunni-Entwurf bleiben Profil, Oase und Rachsucht gespeichert.
Der private Konformitätslauf und die gezielten Wiederholungen der Hirten-
und Peraine-Suiten belegen 545 bestandene Rust-Fälle, darunter acht neue
Novadi-Fälle.

Nach Alpha.38 standen die Professionsreferenz der Beni Dervez und die
Zuordnung der zusätzlichen Sharisad-Ausbildung an.

### Stammeskrieger der Beni Dervez (2026-11-22)

Alpha.39 ergänzt die eigenständige Profession aus WdH3 S. 233. Das Paket
kostet 20 GP, ist zeitaufwendig und setzt SO 6–10 als Berufsrahmen.
Die Auswahl prüft die belegten Mindestwerte, das männliche Geschlecht,
eine der drei zugelassenen Kulturen und das im Kulturschritt ausdrücklich
gewählte Rastullah-Bekenntnis. Der Wizard führt den Beruf unter seinem
eigenen Namen. Quellen und Abnahmefälle stehen in `regelwerk/qa/beni-dervez.md`.

Beide `pnpm check` sind grün. Die native Windows-Abnahme prüft den gesperrten Zugang ohne Bekenntnis,
die Wissens- und Geländewahl und das Wiederöffnen des Beni-Dervez-Entwurfs.
Beide nativen Novadi-Rücktests sind ebenfalls bestanden.
Der private Konformitätslauf und die gezielte Wiederholung der
Priester-Suite belegen 553 bestandene Rust-Fälle, darunter acht neue
Beni-Dervez-Fälle.

Nach Alpha.39 stand die zusätzliche Sharisad-Ausbildung an. Für den
Abschluss eines Entwurfs mit der Rasse Tulamiden fehlt die Altersgrundgruppe
nach WdH3 S. 19–20.

### Zusätzliche Ausbildung der Novadischen Sharisad (2026-11-22)

Alpha.40 bindet die Zaubertänzerin an das novadische Pflichtprofil
aus WdH3 S. 205. Die Ausbildung kostet zusätzlich 4 GP und verlangt
IN 13, CH 14 und KO 13. Sie verleiht Halbzauberer, +6 AsP und +1 MR,
erhöht den Mindest-SO von 6 auf 7 und enthält Ritualkenntnis
(Zaubertänze) +4. Der Wizard zeigt die fünf enthaltenen Tänze aus
dem gewählten Berufsprofil. Quellen, Auslegung des SO-Rahmens und
Abnahmefälle stehen in `regelwerk/qa/novadische-sharisad-zaubertaenzerin.md`.
Grundausrüstung und Besonderer Besitz des Tänzer-Pakets sind als offene
Basisklauseln dokumentiert.

Beide `pnpm check` sind grün. Der native Windows-Fall prüft die
Ausbildungswahl und die fünf Starttänze bis zum Wiederöffnen des
Entwurfs. Die drei nativen Rücktests für Novadi und Beni Dervez
bestehen ebenfalls.
Der private Konformitätslauf besteht mit 560 Rust-Fällen, darunter
sieben neue Sharisad-Fälle.

Nach Alpha.40 stand die automatische Nachteilswahl des Novadischen
Wüstenkriegers an.

### Automatische Nachteilswahl des Novadischen Wüstenkriegers (2026-11-22)

Alpha.41 setzt die Berufswahl aus WdH3 S. 120 um. Der Wüstenkrieger
und Achmad’Sunni erhalten je nach Wahl Arroganz 5 oder Rachsucht 5.
Die eigene Kulturwahl gilt daneben. Bei gleicher Wahl ergeben beide
Paketanteile zusammen zehn Punkte. Bei verschiedenen Wahlen stehen
jeweils fünf Punkte. Beide enthaltenen Vergaben kosten keine
zusätzlichen GP. Der Wizard speichert die Kultur- und Berufswahl
mit eigener Herkunft. Quellen und Fälle stehen in
`regelwerk/qa/wuestenkrieger-nachteilswahl.md`.

Beide `pnpm check` sind grün. Der native Windows-Test bestätigt die
Addition gleicher Wahlen, den Wechsel der Berufswahl und die Zuordnung
beider Wahlen zu Kultur bzw. Beruf nach dem Wiederöffnen der Heldendatei.
Der private Konformitätslauf besteht mit 568 Rust-Tests, darunter acht
neue Fälle zur Nachteilswahl.

Die fakultative Ersatzwahl einer anderen gleichwertigen schlechten
Eigenschaft nach WdH3 S. 12 bleibt ein eigener RKP-Regelpunkt. Die
Übernahme der automatischen Merkmale einer zweiten Profession bei
Breitgefächerter Bildung bleibt profilübergreifend offen.
CORE-005 bleibt `in-progress`. Als Nächstes steht der Sonderfertigkeitsblock
des Wüstenkriegers einschließlich Unauer Schule an.

### Sonderfertigkeiten des Novadischen Wüstenkriegers (2026-11-22)

Alpha.42 vergibt Reiterkampf und Unauer Schule im Berufspaket und in
der Variante Achmad’Sunni. Die Vergaben sind im Berufspreis enthalten.
Berittener Schütze, Kampfreflexe und Kriegsreiterei stehen verbilligt
zur Verfügung. Der Wizard zeigt Vergaben und Angebote im jeweiligen
Paket. Die Unauer Schule wird in der WdH3-Generierung ab Ringen 7
einsetzbar. Der abweichende WdS2-Wert und die Fälle stehen in
`regelwerk/qa/wuestenkrieger-sonderfertigkeiten.md`.

Bei Novadi-Männerwerten einschließlich früher Achmad’Sunni-Ausbildung
bleibt die Kulturverbilligung neben dem automatischen Erwerb der
Unauer Schule als offene Ersatzverbilligung nach WdH3 S. 15 erhalten.
Die Auswahl einer passenden gleichwertigen Ersatz-Sonderfertigkeit
braucht einen eigenen Eingabepfad. Die gesonderten Streitwagenformen
von Reiterkampf und Kriegsreiterei bleiben offen.

Beide `pnpm check` sind grün. Sieben neue Rust-Fachfälle, der native
Windows-Rundlauf und vier native Rücktests sind bestanden. Die Abnahme
prüft die Preise, die Anwendungsschwellen und die Herkunft nach dem
Speichern und Wiederöffnen.
Die private Konformitätsabnahme umfasst 575 Rust-Tests. Die
Fachfallgruppe und die erste Sonderfertigkeitsgruppe wurden nach
Korrektur der Kauftests und Absicherung bezahlter Kenntnisse erneut
erfolgreich ausgeführt.

CORE-005 bleibt `in-progress`. Als Nächstes steht die Grundausrüstung
des Wüstenkriegers einschließlich der Waffenwahl und leichten Rüstung an.

### Grundausrüstung des Novadischen Wüstenkriegers (2026-11-23)

Alpha.43 vergibt die sechs festen Positionen aus WdH3 S. 120 an
Wüstenkrieger und Achmad’Sunni. Dazu gehört eine leichte Rüstung
mit RS höchstens 3. Die Quelle legt kein konkretes Rüstungsmodell
fest. Der Wizard verlangt im Berufsschritt genau eine Wahl zwischen
Khunchomer und Säbel. Die Wahl von Bogen oder Wurfspeere +3 bleibt
eine eigenständige Talententscheidung. Das Paket belastet das
Startkapital nicht. Quellen und Fälle stehen in
`regelwerk/qa/wuestenkrieger-grundausruestung.md`.

Beide `pnpm check`, sieben neue Rust-Fachfälle und der native
Windows-Rundlauf sind grün. Der Wizard zeigt nach dem Waffenwechsel
und Wiederöffnen die sechs festen Positionen und genau die gewählte
Waffe. Der private Konformitätslauf besteht mit 582 Rust-Tests.

CORE-005 bleibt `in-progress`. Als Nächstes steht der Besondere
Besitz des Wüstenkriegers einschließlich Shadif-Pferd, Sattel und
Zaumzeug an.

### Besonderer Besitz des Novadischen Wüstenkriegers (2026-11-23)

Alpha.44 bindet das erfahrene Shadif-Pferd mit Sattel und Zaumzeug
nach WdH3 S. 120 als eine Besitzposition an Wüstenkrieger und
Achmad’Sunni. Der Vorteil wird bei Vor-/Nachteilen gewählt und das
Pferd im Schritt Ausrüstung ausdrücklich ausgewählt. Ab Stufe 2 ist
die Spielleiterfreigabe für Gegenstand und Stufe erforderlich. Das
Pferd samt Zubehör erscheint als Besonderer Besitz. Individuelle
Tierwerte gehören zur Ausgestaltung des Reittiers. Quellen und
Fälle stehen in `regelwerk/qa/wuestenkrieger-besonderer-besitz.md`.

Beide `pnpm check` und sechs neue Rust-Fachfälle sind grün. Der native
Windows-Test prüft Achmad’Sunni mit Stufe 2 bis zur freigegebenen
Besitzwahl und zum Wiederöffnen der Heldendatei. Der native Rücktest
für Fernhändler und Kauffahrer besteht ebenfalls. Der private
Konformitätslauf besteht mit 588 Rust-Tests.

CORE-005 bleibt `in-progress`. Als Nächstes folgen die empfohlenen und
ungeeigneten Merkmale des Wüstenkriegers einschließlich der benannten
Vorurteile.

### Merkmalshinweise des Novadischen Wüstenkriegers (2026-11-23)

Alpha.45 zeigt im Wizard 16 Empfehlungen und fünf ungeeignete
Merkmale des Wüstenkriegers einschließlich Achmad’Sunni. Die
Vorurteile gegen Frauen und gegen Andersgläubige bleiben zwei
benannte Empfehlungen ohne vorgegebene Punkte. Sechs Hinweise
verweisen auf vorhandene Merkmalsdefinitionen. Bei den übrigen 15
zeigt der Wizard die ausstehenden Regeldaten. Übereinstimmende
Kultur- und Berufshinweise werden einmal angezeigt. Eine aufgelöste
Definition hat dabei Vorrang. Quellen und Fälle stehen in
`regelwerk/qa/wuestenkrieger-merkmalshinweise.md`.

Beide `pnpm check`, sechs neue Rust-Fachfälle und der native
Windows-Test sind grün. Der Wizard zeigt die beiden Vorurteile
auch nach dem Wiederöffnen der Heldendatei als getrennte
Empfehlungen. Der private Konformitätslauf besteht mit 594 Rust-Tests.

CORE-005 bleibt `in-progress`. Als Nächstes folgt der belegte
Berufsbonus +1 auf Fesseln/Entfesseln einschließlich Achmad’Sunni.

### Fesseln/Entfesseln des Novadischen Wüstenkriegers (2026-11-23)

Alpha.46 überträgt den Berufsbonus +1 auf das Naturtalent
Fesseln/Entfesseln aus WdH3 S. 120. Achmad’Sunni erbt den Beitrag
einmal. Die Novadi-Kulturprofile einschließlich ihrer Oasen liefern
für dieses Talent keinen eigenen Startpunkt. Rust verrechnet den
Berufsbeitrag mit dem übrigen Paketstartwert. Der Wizard zeigt die
tatsächliche Änderung im Professionsschritt unter Paketwirkungen.
Quellen und Fälle stehen in `regelwerk/qa/wuestenkrieger-fesseln-entfesseln.md`.

Ein positiver Paketbeitrag aktiviert auch einen vorhandenen
inaktiven Spezialtalenteintrag. Beim Berufswechsel entfällt der Bonus.
Ein gespeicherter Eintrag kann mit TaW 0 aktiv bleiben. Die
allgemeine Bereinigung dieser Einträge bleibt offen.

Beide `pnpm check`, sieben neue Rust-Fachfälle und der native
Windows-Test sind grün. Der Test prüft Achmad’Sunni bis zur Anzeige
des geerbten Bonus nach dem Wiederöffnen der Heldendatei. Der private
Konformitätslauf besteht mit 601 Rust-Tests.

CORE-005 bleibt `in-progress`. Als Nächstes folgt die durchgängige
Abnahme der Wüstenkrieger- und Achmad’Sunni-Pfade einschließlich
Oasenprofilen und verbleibenden Regellücken.

### Windows-Abnahme von Wüstenkrieger und Achmad’Sunni (2026-11-23)

Der Windows-Wizard hat auf Alpha.46 alle sechs Kombinationen geprüft.
Wüstenkrieger und frühe Achmad’Sunni verwenden die Novadi-Männerwerte
mit und ohne Männeroase. Die beiden übrigen Achmad’Sunni-Fälle
verwenden die Frauenwerte mit und ohne Frauenoase. Alle sechs Fälle
erreichen den Abschlussschritt mit ausgeglichenem GP-Konto und bleiben
nach „Speichern unter“ und erneutem Öffnen als Entwurf vollständig
erhalten. Die 49 gezielten Rust-Fachprüfungen und der Regelwerk-Gesamtcheck
sind erfolgreich.

Bei allen sechs Tulamiden-Figuren fehlt im Schritt für Start-AP und
Alter die Altersgruppe. In den vier Fällen mit Männerwerten fehlt
zusätzlich die Auswahl einer passenden Ersatzverbilligung für die
bereits im Beruf enthaltene Unauer Schule. Die Quellen, übrigen
Regellücken und Datei-Ergebnisse stehen in
`regelwerk/qa/wuestenkrieger-gesamtabnahme.md`.

CORE-005 bleibt `in-progress`. Als Nächstes folgt die Tulamiden-Altersgruppe
mit der belegten Zufallsformel 15 + W3 und frei wählbarem Startalter nach
WdH3 S. 19–20. Danach folgt die Ersatzverbilligung der Unauer Schule
nach WdH3 S. 15.

### Tulamiden-Startalter (2026-11-23)

Alpha.47 ergänzt die Altersgrundgruppe der Tulamiden nach WdH3 S. 19–20.
Der Wizard würfelt 15 + W3 oder übernimmt ein frei gewähltes Grundalter
ab 16. Die freie Wahl hat keine feste Obergrenze. Der bestehende
Aufschlag von drei Jahren für zeitaufwendige Berufe wird danach addiert.
Die Quellen- und Fallmatrix steht in `regelwerk/qa/tulamiden-startalter.md`.

Der Windows-Wizard hat die sechs Wüstenkrieger- und Achmad’Sunni-Pfade
mit gewürfeltem oder frei gewähltem Alter gespeichert und erneut geöffnet.
Beide Achmad’Sunni-Pfade mit Frauenwerten schließen jetzt regelkonform ab.
Die vier Pfade mit Männerwerten bleiben wegen der offenen Ersatzverbilligung
prüfbar. Die Gesamtchecks in beiden Repositories sind erfolgreich.
Alle 610 privaten Rust-Fälle einschließlich der neun neuen Fachfälle
bestanden. Der historische Schema-12-Fall wurde nach der
Fixture-Korrektur gezielt wiederholt.

CORE-005 bleibt `in-progress`. Als Nächstes folgt die Auswahl einer
passenden gleichwertigen Ersatzverbilligung für die bereits enthaltene
Unauer Schule bei Novadi-Männerwerten nach WdH3 S. 15.

### Ersatzverbilligung der Unauer Schule (2026-11-24)

Alpha.48 bindet die Novadi-Kulturverbilligung bei gleichzeitig enthaltener
Unauer Schule an eine ausdrückliche Ersatzwahl nach WdH3 S. 15.
Hammerfaust ist als gleichpreisige waffenlose Kampftechnik belegt.
Die Wahl ergibt ein Erwerbsangebot für 75 AP oder 2 GP. Schlangenmensch
kann den Preis zusätzlich auf 38 AP oder 1 GP senken. Ein eigener Kauf
wird erst beim Erwerb gebucht. Die Quellen, Restgrenzen und Fallmatrix
stehen in `regelwerk/qa/wuestenkrieger-ersatzverbilligung.md`.

Die vier Pfade mit Männerwerten schließen im Windows-Wizard nach der
Ersatzwahl regelkonform ab. Beide Frauenwerte-Pfade erreichen denselben
Abschluss ohne Ersatzwahl. In allen sechs Fällen lässt sich die
Heldendatei unverändert wieder öffnen. Beide Gesamtchecks und
618 private Rust-Konformitätsfälle sind grün.

CORE-005 bleibt `in-progress`. Die weitere gleichpreisige Kampftechnik
Gladiatorenstil erfordert eine eigene Wahl zwischen Raufen und Ringen.
Die offenen Merkmalsdefinitionen und weiteren Regellücken stehen in den
privaten Abnahmematrizen.

### Konsolidierung von Alpha.48 (2026-11-29)

Die vorhandenen Teilaufträge Alpha.35 bis Alpha.48 werden in beiden
Repositories gemeinsam versioniert: Hirten- und Novadi-Profile, Beni Dervez,
Sharisad-Zusatzausbildung und Wüstenkrieger/Achmad’Sunni einschließlich
Tulamiden-Startalter und Ersatzverbilligung. Dazu gehören die Schema-Snapshots
v24 bis v26, generierten Verträge sowie Fach- und Windows-Prüfungen.
Die Konsolidierung ergänzt keine Fachregel; das Alpha.48-Regelpaket bleibt
bytegleich zum Nachweis vom 2026-11-24.

README, Roadmap, Modulübersicht und RKP-Plan nennen jetzt Schema 26 / Alpha.48
als aktuellen Arbeitsstand. Historische Prüfstände bleiben datiert erhalten.
`RKP-Alpha48 starten.bat` öffnet diesen Stand ausdrücklich; der normale
Starter behält ohne vorgegebenen Paketpfad Alpha.4.

Der Code-Gesamtcheck `pnpm check` wurde am 2026-11-29 vollständig bestanden,
einschließlich 74 Oberflächentests, Rust-Tests, Clippy, PDF-Prüfungen und
Produktionsbuild. Die erneute private Fach- und Windows-Abnahme, Paketprüfsumme
und Codebindung werden im Regelwerk unter `qa/alpha48-konsolidierung.md`
festgehalten. Der dortige neutrale Auditübergang für die korrigierte
Dokumentations-Linkzahl erhält die bisherigen Fachpins unverändert.

Der Windows-Gesamtlauf zeigte außerdem eine widersprüchliche Zeitgrenze:
Der Peraine-Referenzheld erreichte den Abschlussschritt, wurde aber vom
globalen Fünf-Minuten-Limit abgebrochen. Der WDIO-Standard entspricht jetzt
den dokumentierten zehn Minuten für vollständige Referenzhelden und
Dateirundläufe. WDIO übernimmt das Limit vor Testbeginn; ein späteres
`this.timeout(...)` kann seinen gestarteten Timer nicht verlängern.
Vorab registrierte kürzere Grenzen, Prüfaussagen und Wiederholungen bleiben
unverändert. Der private Konsolidierungsnachweis hält den erneuten Lauf fest.

`CORE-005` bleibt `in-progress`: 724 Quellpakete sind vorhanden, aber noch
nicht vollständig freigegeben. Als nächster begrenzter Fachauftrag folgt
Gladiatorenstil mit ausdrücklicher Wahl Raufen/Ringen.

### Gladiatorenstil mit Talentfestlegung (2026-11-29)

Schema 27 / `0.2.0-alpha.49` ergänzt Gladiatorenstil als weiteres geprüftes
Ersatzverbilligungsziel. Der Wizard verlangt zuerst die Ersatzfertigkeit und
dann ausdrücklich Raufen oder Ringen. Fehlende Talentwahl bleibt offen und
erzeugt keine Vergünstigung. Beim Wechsel der Ersatzfertigkeit entfällt die
vorherige Ausprägung; gespeicherte gültige Entscheidungen werden wieder angezeigt.

Das optionale Datenmerkmal `exklusive_variantenwahl` bindet die beiden
Ausprägungen an eine einzelne Kenntnis. Ein zweiter Erwerb über die andere
Ausprägung ist nicht zulässig. Ein eigener Kauf ersetzt keine fehlende
Ersatzentscheidung. Quelle, Ziel und Variante bestimmen gemeinsam den Rabatt;
Rücknahme und Quellenwechsel erhalten eigene Käufe und berechnen deren
geltenden Preis neu. Wiederholte Auswertung und Dateirundlauf erzeugen keine
zusätzlichen Rabattinstanzen. Frühere Schema-26-Entscheidungen bleiben lesbar.

Die belegten Einsatzvoraussetzungen und Preise stehen in der privaten
Quellen- und Fallmatrix. Die Talentfestlegung und die beschreibende Stilregel
werden gespeichert. Die tatsächliche Berechnung der Stilboni auf AT/PA bleibt
ein gesonderter Fachauftrag.

[ADR 0044](docs/adr/0044-exklusive-sf-varianten-und-ersatzwahl.md) beschreibt
die generischen Verträge. Quellen, Fallmatrix und Prüfergebnisse stehen in
`regelwerk/qa/gladiatorenstil.md`. `RKP-Alpha49 starten.bat` öffnet das neue
Arbeitsregelpaket; Alpha.48 und frühere Starter bleiben historische Stände.
Die Abnahme umfasst 25 private Sonderfertigkeitsfälle, drei zusätzliche
Kompatibilitätsfälle gegen die unveränderte Alpha.48-Datei und acht
Windows-Szenarien: beide Talentfestlegungen sowie alle sechs bisherigen
Wüstenkrieger-/Achmad’Sunni-Abschlüsse einschließlich Dateirundlauf.
Beide Gesamtchecks sind bestanden, einschließlich 79 Oberflächentests und
normalem Windows-Produktionsbuild. Die private Abnahme dokumentiert den
genauen Prüfumfang und die Paketprüfsummen.
CORE-005 bleibt `in-progress`.

### Gladiatorenstil: berechnete AT-/PA-Stilboni (2026-11-30)

Schema 28 / `0.2.0-alpha.50` ergänzt typisierte Wirkungen der gewählten
SF-Variante. Der Gladiatorenstil erhöht die AT-/PA-Endwerte ausschließlich
seiner erworbenen und aktuell einsetzbaren Ausprägung. Fehlende Talentwahl,
ein ungekauftes Rabattangebot und nicht erfüllte Einsatzvoraussetzungen
liefern keine Wirkung. Eine Änderung nur der Ersatzwahl verschiebt den
Bonus einer vorhandenen eigenen Kenntnis nicht.
Entfällt mit der passenden Paketberechtigung die Generierungsverfügbarkeit,
bleibt der Kauf erhalten, ist jedoch nicht einsetzbar und gewährt keinen Bonus.

Talentwert, Basiswerte und Verteilungsanteile bleiben erhalten. Unvollständige
oder ungültige AT-/PA-Aufteilungen bleiben beanstandet. Die gemeinsame
Rust-Berechnung versorgt sowohl den Wizard als auch die erneute Auswertung
für Speicherung und Druck. Die Kampftabelle erläutert den bereits enthaltenen
Stilbonus. Wiederholte Auswertung addiert ihn nicht erneut.

[ADR 0045](docs/adr/0045-waffenlose-stilboni-und-variantenwirkungen.md)
beschreibt Variantenwirkungen, getrennte Talentziele und den gemeinsamen
Deckel für waffenlose Stilboni. Die belegten Werte und die Abnahme stehen in
`regelwerk/qa/gladiatorenstil.md`. Die alten Schema-27-Pakete erhalten keine
neuen Wirkungen; Heldendatei 6, Paketformat 2 und Druckvertrag 1 bleiben bestehen.

`RKP-Alpha50 starten.bat` öffnet den neuen Arbeitsstand. Die Wirkungen anderer
waffenloser Stile und ihre weiteren Kampfoptionen bleiben eigene Fachaufträge.
Beide Gesamtchecks sind bestanden, einschließlich 80 Oberflächen- und
363 Rust-Tests sowie normalem Windows-Produktionsbuild. Die private Abnahme
umfasst sieben neue Stilbonusfälle, 25 bestehende Sonderfertigkeitsfälle und
einen Kompatibilitätsfall gegen die unveränderte Alpha.49-Datei. Beide
Windows-Fälle prüfen Anzeige, Dateirundlauf und echten PDF-Export; Oberfläche
und exportierte Seiten wurden zusätzlich visuell geprüft.
CORE-005 bleibt `in-progress`.

### Unauer Schule und Hammerfaust: berechnete Stilboni (2026-11-30)

`0.2.0-alpha.51` ergänzt im unveränderten Schema 28 die festen Stilboni beider
Kenntnisse. Unauer Schule erhöht Ringen-AT und -PA um jeweils 1, Hammerfaust
entsprechend Raufen-AT und -PA. Automatische Vergabe und eigener Erwerb verwenden
dieselbe vorhandene Prüfung auf erworbene und einsetzbare Sonderfertigkeiten.

Die Voraussetzungen bleiben an das bestehende WdH3-Regelprofil gebunden:
Ringen 7 für Unauer Schule und Raufen 7 für Hammerfaust. Die abweichende
Unauer-Schwelle 10 in WdS2 wird ausdrücklich dokumentiert. Die neue Datenbindung
ändert weder Erwerbspreise noch Voraussetzungen und führt keine zweite
Berechnung in Oberfläche oder Druck ein.

Gladiatorenstil und die festen Stile addieren sich je Talent bis zum vorhandenen
Maximum von +2 AT und +2 PA. Talentwerte, Verteilungsanteile und Basiswerte
bleiben erhalten; historische Alpha.50-Pakete bekommen keine neuen Wirkungen.
Der generische Fachkern aus Alpha.50 und die Verträge bleiben unverändert.
`RKP-Alpha51 starten.bat` öffnet den neuen Arbeitsstand.

Quellen, Fallmatrix und Prüfergebnisse stehen in
`regelwerk/qa/gladiatorenstil.md`. Der Regelwerk-Gesamtcheck mit 395 Node-Tests,
37 aktuelle und zwei historische private Fachfälle sowie vier Windows-Abläufe
mit Speicherung und echtem PDF-Export sind bestanden. Die vier PDFs und
Kampftabellen wurden zusätzlich visuell geprüft. Auf Code-Seite sind nur Doku
und Starter geändert; Formatprüfung, normaler Windows-Build und Prüfung der
Produktionsgrenze sind bestanden. Andere Stile, Entwinden-Erleichterungen und
zusätzliche Kampfoptionen bleiben gesonderte Fachaufträge.
CORE-005 bleibt `in-progress`.

### Übrige waffenlose Stile: Bornländisch, Hruruzat und Mercenario (2026-11-30)

`0.2.0-alpha.52` ergänzt drei eigene Regeldateneinträge im unveränderten
Schema 28. Damit sind die AT-/PA-Boni aller sechs waffenlosen Kampfstile des
WdH3-Profils erfasst:

| Stil         | Talentbonus         | Voraussetzungen        |
| ------------ | ------------------- | ---------------------- |
| Bornländisch | Ringen AT +1, PA +1 | Raufen 5 und Ringen 5  |
| Hruruzat     | Raufen AT +1, PA +1 | Raufen 10 und Ringen 7 |
| Mercenario   | Raufen AT +1, PA +1 | Raufen 10 und Ringen 7 |

Erwerb und aktuelle Einsetzbarkeit bleiben Voraussetzung für jede Wirkung;
der vorhandene Deckel begrenzt die Summe je Talent auf +2 AT und +2 PA.
Fachkern, Oberfläche, Druckberechnung und Verträge bleiben unverändert.
Die Quellen und die private Abnahme stehen in `regelwerk/qa/gladiatorenstil.md`.

Hruruzat hat Verbreitung 3 und benötigt bei der Generierung einen passenden
Paketbezug. Die Kultur Dschungelstämme gewährt dafür nun die belegte
Verbilligung. Der bisher fälschlich als automatische Vergabe geführte offene
Platzhalter wird ersetzt; das Angebot verleiht den Stil nicht von selbst.
Weitere automatische und verbilligte Stilvergaben in RKP-Paketen sowie
zusätzliche Kampfoptionen bleiben gesonderte Fachaufträge. Die Kultur ist
damit noch nicht vollständig freigegeben.

Die historische Alpha.52-Hruruzat-Prüffigur berechnete die Kampfwerte in
Engine und Wizard. Im damaligen Druck blieben die Werte wegen der offenen
Kulturregeln ausdrücklich unbekannt; auch diese Ausgabegrenze wurde geprüft.
Die 45 damaligen privaten Fachfälle
und drei direkten Kompatibilitätsprüfungen gegen Alpha.49/50/51 sind bestanden.
Der vollständige Regelwerk-Check besteht mit 400 Node-Tests, 2.520
YAML-Dokumenten und zwei bytegleichen Paketbauten.
Alle acht Windows-Fälle bestehen einschließlich Speicherung/Wiederöffnung
und echtem PDF-Export. Alle acht Kampf-UIs und 16 PDF-Seiten sind zusätzlich
visuell geprüft; die früheren Paketdateien und PDF-Nachweise sind unverändert.
Auf Code-Seite sind nur Doku und Starter geändert. Formatprüfung, normaler
Windows-Produktionsbuild und E2E-Grenzprüfung sind bestanden; der vollständige
Code-Gesamtcheck aus Alpha.50 wurde für diese Datenfortsetzung nicht wiederholt.

`RKP-Alpha52 starten.bat` öffnet diesen historischen Stand; die früheren Paketdateien
und Starter bleiben erhalten. CORE-005 bleibt `in-progress`.

### Dschungelstämme und merkmalgebundene Gaben (2026-12-01)

`0.2.0-alpha.53` vervollständigt die Pflichtgrundlagen der Dschungelstämme
im bestehenden Schema 28. Automatische Merkmale und feste Nachteilsstufen,
Gefahreninstinkt als echte Gabe, Kulturkunde, die zehn belegten
Professionszugänge sowie die drei Varianten sind strukturiert. Eingeschränkte
Professionswege bleiben an ihre passenden Profile gebunden. Empfehlungen
und ungeeignete Merkmale bleiben beratende Referenzen; andere offene
Professionspakete werden nicht als vollständig freigegeben.

Die Varianten übernehmen die nicht geänderten Grundkulturwerte. Entfallene
Merkmale werden nur in ihrem Kulturbeitrag entfernt; die rasseneigene
Hitzeresistenz der Utulus bleibt beispielsweise bei Tschopukikuha erhalten.
Pflichtwahlen und SF-Lernbelege bleiben ausdrückliche Eingaben. Mit
vollständigen RKP-Grundlagen liefert der Hruruzat-Referenzheld auch bestimmte
Druckwerte. Fehlende Entscheidungen und unvollständige andere Pakete müssen
weiterhin zu unbekannten Druckwerten führen.

Der Fachkern ergänzt einen generischen Lebenszyklus für Gaben, deren
Startwert aus einer Merkmalswirkung stammt:

- Die aktuelle Merkmalsbindung bestimmt Kenntnis und Startwert bei jeder
  Neuberechnung. Derselbe Gabenstart wird durch mehrere Quellen nicht addiert.
- Entfällt der Vorteil, bleiben eigene Steigerungen als inaktive Eingaben
  erhalten. Sie erzeugen weder einen wirksamen Wert noch eine AP-Buchung.
  Kehrt die Bindung zurück, werden diese Eingaben erneut ausgewertet.
- Eine freie Aktivierungsbuchung ist unzulässig. Das Gabenmaximum beträgt
  höchste beteiligte Probeeigenschaft plus 3; ein festes Standardmaximum
  ersetzt diese Regel bei vollständigen Eigenschaften nicht.
- Historische Gaben ohne solche Merkmalsbindung behalten ihren bisherigen
  Lebenszyklus. Aktive Gaben werden im Dokument mit Probe und Spalte angezeigt.
  Der Wizard hat weiterhin keinen eigenen Editor für Gabensteigerungen.

Regeldatenschema 28, Heldendatei 6, Paketformat 2 und Druckvertrag 1 bleiben
unverändert. `RKP-Alpha53 starten.bat` startet das neue Arbeitsregelpaket;
der normale Starter bleibt bei alpha.4. Der neue historische Übergang erhält
die Alpha.52-Quellenbytes und die ältere Kette. Die unveränderte echte
Alpha.52-Paketdatei muss weiterhin ihre offenen Kulturgrundlagen und die
bisherige Hruruzat-Drucksperre zeigen.

Der Alpha.53-Fachnachweis ist bestätigt:

- Alle 49 aktuellen privaten Fälle bestehen: vier Dschungelstämme-, sieben
  Gladiatoren-, fünf Unauer-/Hammerfaust-, acht weitere Stil- und 25
  Wüstenkrieger-SF-Fälle.
- Vier gesonderte Gegentests gegen die unveränderten Originalpakete
  Alpha.49/50/51/52 bestehen. Der echte Alpha.52-Held behält seine unbekannten
  Druckwerte.
- `pnpm check` im Code-Repository ist vollständig mit Exitcode 0 bestanden,
  einschließlich 370 Rust- und 80 Oberflächentests, 550 Schemas mit 1.076
  gültigen und 1.653 ungültigen Prüfdokumenten sowie normalem Windows-
  Produktionsbuild. Die sieben neutralen Gabenfälle sind darin enthalten.
- `pnpm check` im Regelwerk ist vollständig mit Exitcode 0 bestanden:
  407 Node-Tests, 39 Dokumente und 629 Links, 2.525 YAML-Einträge und 172
  ursprüngliche Spezifikationsfälle. Zwei Paketbuilds sind bytegleich.
- Die drei gezielten Windows-Fälle `hruruzat`, `hruruzat-unvollstaendig` und
  `ringen-dreifach` bestehen einschließlich Speicherung/Wiederöffnung und
  PDF-Export. Die drei Kampfansichten und alle sechs Seiten der drei PDFs
  sind visuell geprüft; positive Werte, Unvollständigkeitskontrolle und
  Stilbonusdeckel stimmen. Dies ist keine erneute vollständige Windows-Matrix.

Der normale Produktionsbuild ist nach dem E2E-Lauf wiederhergestellt;
`pnpm e2e:boundary:check` bestätigt die EXE ohne WDIO-Instrumentierung.
Die zugehörige Codebindung steht im privaten Regelwerk in `qa/upstream-code.json`.
Quellenbefund, Fallumfang und Ergebnisse
stehen im privaten Nachweis `regelwerk/qa/gladiatorenstil.md`.
CORE-005 bleibt `in-progress`.

### Hammerfaust für Thorwal und Binnenland (2026-12-06)

`0.2.0-alpha.54` bindet die vorhandene Hammerfaust-Definition als verbilligtes
Angebot an Thorwal. Binnenland erbt dasselbe Angebot genau einmal; seine
Geländekunde-Ersetzung beeinflusst diesen Rabatt nicht. Die vorhandene
Preislogik berechnet 75 AP beziehungsweise 2 GP. Ein eigener Erwerb bleibt
nötig; der AT-/PA-Bonus auf Raufen wirkt erst ab TaW 7. Mit Schlangenmensch
kumuliert die Vergünstigung auf gerundet 38 AP beziehungsweise 1 GP.

Ein Wechsel nach Binnenland erhält den Rabatt. Beim Wechsel in eine andere
Kultur bleibt der eigene Kauf bestehen und wird mit dem dort gültigen Preis
neu berechnet. Wiederholte Auswertung und Dateirundlauf dürfen weder Rabatt,
Kenntnis noch Bonus vervielfachen. Historische Alpha.53-Dateien behalten mit
ihrem Originalpaket den bisherigen Preis; erst ein ausdrücklicher Paketwechsel
bindet die neuen Daten.

Die Umsetzung benötigt keine Änderung an Fachkern oder Oberfläche. Schema 28,
Heldendatei 6, Paketformat 2 und Druckvertrag 1 bleiben unverändert.
`RKP-Alpha54 starten.bat` startet das neue Paket mit der bestehenden Anwendung.
Thorwals automatische Merkmale, Kulturkunde, bedingte Professionszugänge und
die Binnenland-Handwerkswahl sind weitere Aufgaben. Die Druckprojektion weist
wegen dieser offenen Grundlagen weiterhin unbekannte Endwerte aus.

Der Alpha.54-Teilnachweis ist bestätigt:

- 33 gezielte private Rust-Fälle bestehen: sechs neue aktuelle Thorwal-Fälle,
  ein Gegentest mit dem Originalpaket Alpha.53, 21 bestehende Geländekunde-
  Ersetzungsfälle und fünf bestehende Unauer-/Hammerfaust-Stilfälle.
- `pnpm check` im Regelwerk besteht vollständig mit Exitcode 0: 412 Node-Tests,
  39 Dokumente und 631 Links, 2.525 YAML-Dokumente, 172 ursprüngliche
  Spezifikationsfälle und zwei bytegleiche Paketbuilds.
- Im Code-Repository sind nur Dokumentation und Starter geändert.
  Formatprüfung und `pnpm e2e:boundary:check` bestehen; die Zielpfade des
  Starters sind vorhanden. Ein erneuter Desktop-Build oder Windows-/PDF-
  Sichtnachweis gehört nicht zu diesem begrenzten Datenauftrag.
- Die Originalpakete Alpha.49 bis Alpha.53 und die Binnenland-Variantendatei
  sind bytegleich erhalten. Das strenge RKP-Vollständigkeitsgate meldet
  weiterhin 0 fehlende und 724 nicht vollständig freigegebene Quellpakete.

Der private Nachweis mit Quellen, Prüffällen, Paketprüfsummen und Protokollen
steht in `regelwerk/qa/thorwal-hammerfaust.md`; die gemeinsame Codebindung
in `regelwerk/qa/upstream-code.json`. CORE-005 bleibt `in-progress`.

### Thorwal-Pflichtgrundlagen und Binnenland-Druck (2026-12-06)

`0.2.0-alpha.55` ergänzt Aberglaube 5, kostenlose Kulturkunde (Thorwal),
die sechs belegten Professionskategorien mit Ork-Bedingungen, Seltenheit und
Ausschlüssen sowie Binnenlands ausdrückliche Wahl von zwei verschiedenen
Handwerken aus neun Optionen mit jeweils +1. Die Rasse Thorwaler erhält den
enthaltenen Jähzorn 6. Die Punktmerkmale erzeugen keine zusätzliche GP-Gutschrift.
Bestehende Variantenwerte, Geländekunde-Ersetzung und der einmalige
Hammerfaust-Rabatt bleiben erhalten. Erwerb und Einsetzbarkeit bleiben getrennt.

Schema 29 ergänzt Talentwahlgruppen an Kulturvarianten mit eigenem Ursprung.
Nur gültige aktive Varianten liefern Angebote und vollständige gültige Wahlen
ihre Boni. Variantenverlust entfernt die Folgeentscheidung; eigener Erwerb
bleibt erhalten. Wizard und Druck verwenden dieselben Endwerte. Fehlende,
doppelte, überzählige oder fremde Handwerkswahlen liefern keine Teilboni und
bleiben auch im Druck sichtbar. [ADR 0046](docs/adr/0046-kulturvarianten-talentwahlen.md)
beschreibt den Vertrag. Reader lesen Schema 7–29; Heldendatei 6, Paketformat 2
und Druckvertrag 1 bleiben unverändert.

Die Quellen WdH3 S.26, 39, 58–59 und 276 sind vollständig gesichtet.
Der private Nachweis `regelwerk/qa/thorwal-grundlagen.md` bindet die Daten,
Prüffälle und Artefakte. Originalpakete bleiben unverändert; eine Alpha.54-Datei
erhält erst nach ausdrücklichem Paketwechsel die neuen Regeln. Binnenland
benötigt dann die neue Handwerkswahl. `RKP-Alpha55 starten.bat` öffnet den
aktuellen Arbeitsstand.

Weitere freiwillige Merkmalsdefinitionen und vollständige Thorwal-Referenzhelden
über alle zwölf Schritte bleiben offen. Die begrenzten Fach- und Druckfälle
sind keine vollständige RKP-Abnahme. Als nächste Stilzuordnungen stehen
Hruruzat bei Darna, Miniwatu, Tocamuyac und Verlorenen Stämmen an.

Der Alpha.55-Teilnachweis bestätigt:

- 45 gezielte private Rust-Fälle: acht Thorwal-Grundlagenfälle einschließlich
  Original Alpha.54, sieben bisherige Thorwal-Rabattfälle einschließlich
  Original Alpha.53 und 30 bestehende Dschungelstämme-, Geländekunde- und
  Unauer-/Hammerfaust-Fälle. Vier neutrale Tests sichern den neuen Vertrag.
- `pnpm check` im Regelwerk besteht vollständig: 417 Node-Tests, 39 Dokumente,
  632 Links, 2.526 YAML-Dokumente, 172 ursprüngliche Spezifikationsfälle und
  zwei bytegleiche Paketbuilds.
- `pnpm check` im Code-Repository besteht vollständig einschließlich des
  normalen Desktop-Builds: 374 Rust-Tests, 80 Web-Tests und 571 Schemas mit
  1.132 gültigen und 1.739 ungültigen Fixtures. Die Produktions- und
  Release-Grenzen sind geprüft; der Build enthält keine WDIO-Instrumentierung.
- Drei Windows-Fälle bestehen mit tatsächlicher Binnenland-Handwerkswahl,
  Speicherung, Wiederöffnung und PDF-Export. Drei Kampfansichten, die
  Handwerksauswahl und alle sechs PDF-Seiten wurden visuell geprüft.
  Raufen zeigt in beiden positiven Fällen AT 13 / PA 12, Ringen AT 10 / PA 9;
  ohne Handwerkswahl bleiben die Druckwerte unbekannt.
- Die Originalpakete Alpha.49–54 sind bytegleich erhalten. Das gesonderte
  strenge RKP-Gate bleibt mit 0 fehlenden und 724 nicht vollständig
  freigegebenen Quellpaketen offen. CORE-005 bleibt `in-progress`.

### Hruruzat für vier weitere Kulturen (2026-12-06)

`0.2.0-alpha.56` ergänzt Darna, Miniwatu, Tocamuyac und die Verlorenen Stämme
mit jeweils einem verbilligten Hruruzat-Angebot. Chirakah und Shokubunga
übernehmen das Angebot einmal aus der Basis. Ihre Dateien bleiben unverändert.
Die drei falsch als automatisch importierten offenen Plätze werden berichtigt.
Andere offene Referenzen und Pflichtregeln bleiben sichtbar.

Die vorhandene Preislogik berechnet 100 AP / 2 GP, mit Schlangenmensch
50 AP / 1 GP. Ein eigener Erwerb bleibt erforderlich; +1 AT und +1 PA auf
Raufen wirken erst ab Raufen 10 und Ringen 7. Kulturwechsel erhalten den
Kauf und berechnen den gültigen Preis neu. Historische Alpha.55-Dateien
behalten ihren Stand bis zum ausdrücklichen Paketwechsel.

Fachkern und Oberfläche bleiben unverändert, ebenso Schema 29, Heldendatei 6,
Paketformat 2 und Druckvertrag 1. `RKP-Alpha56 starten.bat` öffnet das Paket.
Der private Nachweis `regelwerk/qa/hruruzat-kulturen.md` dokumentiert Quellen,
Fälle und Artefakte. Die noch offenen Pflichtregeln dieser Kulturen sperren
weiterhin bestimmte Druckwerte; ihre vollständigen Referenzhelden sind offen.
CORE-005 bleibt `in-progress`.

Der Alpha.56-Teilnachweis bestätigt:

- Sieben neue private Rust-Fälle bestehen für alle sechs Kulturpfade,
  einschließlich 44 Kauf-/Voraussetzungskombinationen und des Gegentests mit
  dem unveränderten Originalpaket Alpha.55. Wizard, Dateirundlauf, Kulturwechsel
  und die weiterhin offenen Druckgrundlagen sind geprüft.
- `pnpm check` im Regelwerk besteht vollständig: 422 Node-Tests, 39 Dokumente,
  633 Links, 2.526 YAML-Dokumente, 172 ursprüngliche Spezifikationsfälle und
  zwei bytegleiche Paketbuilds.
- Im Code-Repository sind nur Dokumentation und Starter geändert.
  Formatprüfung und Produktionsgrenze bestehen; beide Starterziele sind
  vorhanden. Schema 29 und der bestehende Produktionsbuild bleiben erhalten.
- Originalpakete Alpha.50–55, die Hruruzat-Definition und beide Stammesvarianten
  sind bytegleich erhalten. Das strenge RKP-Vollständigkeitsgate bleibt mit
  0 fehlenden und 724 nicht vollständig freigegebenen Quellpaketen offen.

### Miniwatu-Pflichtgrundlagen und Hruruzat-Druck (2026-12-07)

`0.2.0-alpha.57` ergänzt Entfernungssinn, Hitzeresistenz, Aberglaube 5,
Eitelkeit 5, Neugier 5, Kulturkunde (Waldmenschen), elf belegte Professionszugänge
und genau eine ausdrücklich gewählte Sprache: Garethi (südlicher Dialekt)
oder Tulamidya +4. Die bisherige Waffenwahl und alle vorhandenen Talentwerte
bleiben erhalten. Empfohlene und ungeeignete Merkmale sind quellengetreu getrennt.
Freiwillige Definitionslücken bleiben offen.

Hruruzat bleibt ein gesonderter verbilligter Kauf. Bei vollständigen
Pflichtangaben erscheinen seine Kampfendwerte auch im Druck; eine fehlende
Sprach- oder Waffenwahl bleibt dort unbekannt. Die Probenhilfe Entfernungssinn
ist beschrieben; ihre automatische situative Auswertung ist ein eigener Auftrag.

Schema 29, Reader 7–29, Heldendatei 6, Paketformat 2 und Druckvertrag 1 bleiben
unverändert. `RKP-Alpha57 starten.bat` öffnet den neuen Stand. Der private
Nachweis `regelwerk/qa/miniwatu-grundlagen.md` enthält Quellen, Prüfungen und
Artefakte. CORE-005 bleibt `in-progress`; als nächster begrenzter Kulturpfad
folgen die Tocamuyac-Pflichtgrundlagen.

- Alle sechs neuen privaten Rust-Fälle einschließlich des Originalpakets
  Alpha.56 bestehen. Geprüft sind Vergaben, Sprachen und Waffenalternativen,
  ungültige Wahlen, Berufsunterpfade, Kulturwechsel, Wizard, Datei und Druck.
- Mit den Hruruzat-, Dschungelstämme-, Stil- und historischen Vertragsprüfungen
  bestehen insgesamt 27 private Rust-Fälle. Zwei zusätzliche historische
  Stilfälle für Alpha.51/52 wurden in diesem Lauf nicht erneut ausgeführt.
- Alle 426 Node-Tests bestehen mit begrenzter Parallelität. Nach der Korrektur
  des historischen Rassentransfers bestehen 16 gezielte Nachprüfungen und alle
  verbleibenden Schritte des privaten Gesamtchecks. Geprüft sind 2527 YAML-
  Dokumente, 172 Spezifikationsfälle und zwei bytegleiche Paketbauten.
- Drei Windows-Fälle bestehen mit tatsächlicher Sprachwahl, Speicherung,
  Wiederöffnung und PDF-Export. Drei Kampfansichten, die Sprachwahl und alle
  sechs PDF-Seiten wurden visuell geprüft. Die positiven Fälle zeigen Raufen
  AT 14 / PA 14 und Ringen AT 12 / PA 11; ohne Sprache bleiben die Druckwerte
  unbekannt und die fehlende Entscheidung wird benannt.
- Die endgültige Prüffigur besitzt GP-Saldo 0 und AP-Saldo 259. Der normale
  Desktop-Build und die Produktionsgrenze ohne WDIO-Instrumentierung bestehen.
- Originalpakete Alpha.50–56 bleiben unverändert. Die vollständige RKP-Abnahme
  und vollständige Referenzhelden aller Kulturen bleiben weiterhin offen.
  Das strenge RKP-Gate meldet weiterhin 0 fehlende und 724 nicht vollständig
  freigegebene Quellpakete.

## CORE-005: Tocamuyac-Grundlagen und Fischer-Druckpfad (2026-12-07)

`0.2.0-alpha.58` ergänzt die Kultur Tocamuyac, ihre Rassenvariante und die
nötigen Fischergrundlagen. Begabung (Schwimmen) wirkt mit einem Startpunkt,
einer günstigeren Lernspalte und dem erhöhten Eigenschaftsmaximum. Die
Rassenvariante ersetzt ihre Kulturzugänge und vergibt Kleinwüchsig. Enthaltene
Kulturmerkmale, Kulturkunde, Seefischerei und sechs Professionszugänge sind
gebunden. Die ausdrückliche Sprachwahl Garethi oder Tulamidya +5 bleibt erhalten.

Der Fischer verlangt zwei verschiedene Nahkampftalente (+2/+1), die vorhandene
Fernkampfwahl, zwei Ausrüstungswahlen und einen benannten Fischgrund mit Lernbeleg.
Kampf im Wasser und sieben feste Gegenstände sind enthalten; ein Boot gehört
weiterhin zum eigenen Besonderen Besitz. Ein erworbener und einsetzbarer Hruruzat
liefert beim Referenzhelden Raufen AT 14 / PA 14; Ringen bleibt AT 12 / PA 11.
Ohne Sprachwahl bleiben die Druckwerte unbekannt. Schwimmen beträgt 13 mit
Lernspalte C; GS beträgt 7. Die Prüffigur besitzt GP-Saldo 3 und AP-Saldo 114.

Schema 30 / Reader 7–30 ergänzt Einzelbegabung, ersetzende Kulturzugänge und
binäre automatische Merkmalsersetzungen an Rassenvarianten. Heldendatei 6,
Paketformat 2 und Druckvertrag 1 bleiben erhalten. ADR 0047 beschreibt die
Verträge; `regelwerk/qa/tocamuyac-grundlagen.md` enthält Quellen und Fachnachweise.
`RKP-Alpha60 starten.bat` öffnet den Stand. Alte Pakete behalten ihre Bindungen.

Alle sechs neuen privaten Rust-Fälle einschließlich Original Alpha.57 und alle
431 Node-Tests bestehen. Der private Gesamtcheck bestätigt 2546 YAML-Dokumente,
172 Spezifikationsfälle und zwei bytegleiche Paketbauten. Der Paketvergleich
enthält genau drei geänderte Einträge und 19 neue Definitionen. Vollständige
RKP-Freigabe, Vallusa-Nachweis, Fischer-Untervarianten und situative Kampfmechaniken
bleiben offen. Nächster begrenzter Kulturpfad ist Darna.

Drei Windows-Fälle bestehen mit tatsächlicher Sprachwahl, Speicherung,
Wiederöffnung und PDF-Export. Alle sechs PDF-Seiten und sechs UI-Ansichten sind
visuell geprüft. Die positiven Druckfälle zeigen Raufen AT 14 / PA 14 und Ringen
AT 12 / PA 11; die offene Sprachwahl lässt die Druckwerte unbekannt und wird in
den Hinweisen benannt. Der Referenzheld bleibt ein Entwurf, keine vollständige
Abnahme aller zwölf Erstellungsschritte.

Der Code-Gesamtprüfumfang aus `pnpm check` besteht nach Korrektur der neuen
Schema- und Rassenvarianten-Fixtures über die protokollierten Fortsetzungen.
Darunter bestehen 168 Fachkern-, 27 Wizard- und 80 Webtests sowie Formatierung,
Clippy, Vertrags-/Schemaexport und Release-Grenzen. Der normale Desktop-Build
ist wiederhergestellt; die Produktionsgrenze ohne WDIO-Instrumentierung besteht.
Originalpakete Alpha.49–57 bleiben bytegleich erhalten.

## CORE-005: Darna und Viertelzauberer-Grundlage (2026-12-07)

`0.2.0-alpha.59` ergänzt die Darna-Pflichtgrundlagen mit Viertelzauberer,
Aberglaube 5, Eitelkeit 5, Neugier 5, Kulturkunde und zehn Berufszuordnungen.
Die bestehende Sprachwahl bleibt Garethi oder Tulamidya +3; zusätzlich ist
Ackerbau oder Steinschneider/Juwelier +2 ausdrücklich zu wählen. Keine Wahl
wird vorbelegt. Vollständige Pflichtangaben ermöglichen bestimmte Druckwerte.

Die enthaltene Viertelzauberer-Grundlage berechnet AsP ohne weitere GP-Kosten.
Höhere magische Professionen ersetzen sie; ein Kulturwechsel entfernt sie.
45 mögliche Übernatürliche Begabungen bleiben Quelloptionen, ohne automatisch
Zauber oder Zusatzvorteile zu vergeben. Reguläre Zauberkenntnisse sind mit
dieser Grundlage unzulässig.

Schema 31 / Reader 7–31 bindet die neuen Verträge. Heldendatei 6, Paketformat 2
und Druckvertrag 1 bleiben unverändert. ADR 0048 beschreibt den Fachkern;
`regelwerk/qa/darna-grundlagen.md` enthält die private Fachabnahme.
`RKP-Alpha60 starten.bat` öffnet den Stand. Die Originalpakete Alpha.49–58
bleiben bytegleich; erst ein ausdrücklicher Paketwechsel ergänzt die Grundlage.

Der Darna-Hirte besitzt 13 AsP, GP-Saldo 5 und AP-Saldo 153. Mit erworbenem
Hruruzat liefert Raufen TaW 10 (5/5) AT 14 / PA 14; Ringen TaW 7 (4/3)
bleibt AT 12 / PA 11. Ohne Pflichtwahlen bleiben die Druckwerte unbekannt.
Vier neutrale Kernfälle, alle sechs neuen privaten Rust-Fälle einschließlich
Original Alpha.58 sowie alle 436 privaten Node-Tests bestehen.

Die freie bekannte/unentdeckte Viertelzauberer-Wahl, magische Zusatzvorteile,
vollständige Metallberufs-/Weiheprüfungen und schamanische Berufsgrundlagen
bleiben offen. Die Abnahme dieses Kulturpfads ersetzt keine vollständige
RKP-Freigabe. Als nächster begrenzter Kulturpfad folgen die Verlorenen Stämme
mit Chirakah und Shokubunga.

Alle drei Windows-Fälle bestehen: Garethi/Ackerbau, Tulamidya/Steinschneider
und beide Wahlen offen. Speicherung, Wiederöffnung und PDF-Export erhalten den
Zustand. Neun PDF-Seiten und acht UI-Ansichten sind visuell geprüft; vollständige
Wahlen liefern 13 AsP und die genannten Kampfwerte, offene Wahlen unbekannte
Druckwerte mit konkreten Hinweisen. Der Code-Gesamtprüfumfang besteht nach einer
Clippy-Korrektur über die protokollierte Fortsetzung, einschließlich 172 Fachkern-
und 27 Wizard-Tests. Der private Gesamtprüfumfang bestätigt 2547 YAML-Dokumente,
172 Spezifikationsfälle und zwei bytegleiche Paketbauten. Nachweise liegen unter
`../tmp/darna-grundlagen-20261207`.

## 2026-12-07 – Verlorene Stämme einschließlich Chirakah und Shokubunga

Alpha.60 ergänzt die Pflichtgrundlagen aller drei Kulturpfade. Gefahreninstinkt,
enthaltene Nachteile, Kulturkunde, Gelände- und Berufszuordnungen sind formalisiert.
Chirakah ersetzt die geerbte Waffenwahl, erhält eine ausdrückliche Handwerkswahl
und die belegten additiven Talent-/MR-Änderungen. Shokubunga nimmt die automatische
Kulturvergabe eines Vorteils aus; unabhängig erworbene Merkmale bleiben erhalten.

Schema 32 / Reader 7–32 ergänzt allgemeine Kulturwahl-Ersetzungen (ADR 0049).
Berechnung, Wizard und Auswahlabgleich verwenden dasselbe Angebot. Bestehende
Wahl-IDs und Ursprünge bleiben erhalten. Heldendatei 6 und Paketformat 2 bleiben
unverändert; Originalpakete und ältere Schema-Snapshots werden erhalten.

Die privaten Referenzentwürfe liefern bei vollständigen Pflichtangaben bestimmte
Hruruzat-Druckwerte. Fehlende oder ungültige Wahlen bleiben unbestimmt. Quellen,
Gegenprüfungen, Speicher- und Windows-/PDF-Abnahme dokumentiert das Schwesterrepo
in `qa/verlorene-staemme-grundlagen.md`. Die vollständige Freigabe sämtlicher
RKP-Pakete, freiwillige Merkmale und freie Kulturkunde-Erwerbsregeln bleiben offen.

Sieben private Fachfälle, 175 neutrale Fachkern- und 27 Wizard-Tests sowie alle
vier Windows-Fälle bestehen. Zwölf PDF-Seiten und vier Kampfansichten sind visuell
geprüft. Historische Verträge und die bisherigen Kulturpfade sind gegengeprüft;
der normale Desktop-Build ist wiederhergestellt. Beide Gesamtprüfumfänge bestehen
mit den im privaten Abnahmebericht dokumentierten Korrekturen und Fortsetzungen.

## Korrekturen am Erstellungsablauf und an der Dateiverwaltung (2026-12-13)

Eine Änderung des Alters erhält eigene Steigerungen und AP-Buchungen. Der
Biografieschritt erhält Antworten auf die 20 Fragen. Für beide Speicherwege
und das Lesen gilt dieselbe Obergrenze von 16 MiB. Das Öffnen prüft den
Dokumenttyp nach einem Lesevorgang. Eine bestätigte Wiederherstellung ist
ungebunden und ersetzt den bisherigen Modus erst bei Erfolg.

Die Paketauswahl zeigt den Gesamtpreis eigenständiger Varianten und den
Aufschlag bei Untervarianten. Der Zugang folgt der wirksamen Variante.
Eine Projektion verwendet für alle Schritte dieselben Berechnungsgrundlagen.
Ein abgeschlossener, freigegebener Entwurf kann auch in Schritt 12 gespeichert
werden. Der HLD-Bericht zeigt Archiv- und Eintragsprüfsumme.

Der Besitzbogen unterscheidet ein einzelnes Stück von einer unbekannten Menge.
Die Stammdaten enthalten eine beschriftete Zeichenfläche. Der private
Projektionsvergleich trennt feste Referenzfälle vom wachsenden Katalog.
Die vollständige fachliche RKP-Abnahme, die native Druckdialogabnahme und der
Papierprobedruck bleiben offen. Schema 32 und das Dateiformat bleiben unverändert.
