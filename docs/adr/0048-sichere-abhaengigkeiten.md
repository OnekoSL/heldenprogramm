# ADR 0048: Sicherheitsupdates für Anwendung und Testwerkzeuge

- Status: akzeptiert
- Datum: 2026-12-06
- Ändert die Node-Version aus ADR 0004; Rust 1.93.1 und pnpm 11.19 bleiben erhalten.

## Kontext

Die aktivierten Abhängigkeitsprüfungen melden Schwachstellen in beiden
Lockfiles. Ein vollständiger npm-Audit findet weitere betroffene Versionen im
WebdriverIO-Testbaum. Das ungepflegte `extract-zip` besitzt keinen korrigierten
Release. Ältere Tauri- und Webdriver-Plugins binden den ebenfalls betroffenen
GLib-0.18-Zweig ein. Ein bloßes Aktualisieren der direkten Pakete reicht deshalb
nicht aus.

## Entscheidung

- Node 24.22.3 LTS wird in beiden Repositories und ihren Workflows festgeschrieben.
  Die gepflegte WebdriverIO-9-Linie setzt mindestens Node 24.22.1 voraus.
- Direkte Pakete und ihre Unterabhängigkeiten werden möglichst innerhalb
  kompatibler Versionsbereiche aktualisiert. Beide Lockfiles bleiben verbindlich.
- Vier begrenzte pnpm-Overrides schließen verbleibende Lücken: der von WDIO
  verwendete Browser-Downloader, neuere `glob`-/`minimatch`-Zweige und der
  von Mocha verwendete Serializer. Der Browser-Downloader 3.3.1 ersetzt den
  betroffenen `extract-zip`-Pfad. Es werden keine Sicherheitsmeldungen ignoriert.
- Die API-Verwendung durch die tatsächlichen Verbraucher und die Archivgrenzen
  erhalten synthetische Regressionstests. `pnpm test:security` gehört zum
  Gesamtcheck und prüft unter anderem Traversal, Symlinks, Browserinstallation,
  Dateiauswahl und parallele Mocha-Ausführung.
- Tauri 2.13 und der neue GTK-/GLib-Zweig ersetzen die betroffene GLib-Version.
  Der Dialog-Adapter 2.8.4 bleibt mit Rust 1.93 kompatibel und nutzt unter Linux
  das unterstützte Portal-Backend. Unter Windows bleiben die nativen Dialoge.
- Die zusammengehörenden Webdriver-Komponenten werden exakt auf
  `2.0.0-next.1` festgelegt. Diese offizielle Vorabversion wird ausschließlich
  für die E2E-Instrumentierung verwendet; der normale Build enthält weder die
  Plugins noch ihre Berechtigungen. Der vorhandene Grenzcheck bleibt verbindlich.
- ZIP 9.9 ersetzt den betroffenen Parser. Der HLD-Import prüft zusätzlich die
  Konsistenz lokaler und zentraler Archivmetadaten und behält seine eigenen
  Größen-, Pfad-, Eintrags- und XML-Grenzen.
- Die privaten Cargo-Abhängigkeiten werden gegen denselben aktualisierten
  Code-Stand aufgelöst. Die Abnahme verwendet dessen festgeschriebene Commit-ID.

## Prüfung und Folgen

Erforderlich sind npm- und RustSec-Audits, die gezielten Sicherheits- und
Importprüfungen, der Code-Gesamtcheck, der Regelwerk-Gesamtcheck sowie die
vollständige Fachkonformität und Windows-Abnahme. Geprüft werden ausschließlich
synthetische Dateien oder temporäre Kopien; private Quellen bleiben privat.

Wartungshinweise ohne bekannte Schwachstelle werden getrennt von tatsächlichen
Sicherheitsbefunden dokumentiert. Sie dürfen nicht durch pauschale Audit-Ausnahmen
verschwinden. Die Overrides und die Test-Plugin-Vorabversion sollen entfallen,
sobald kompatible Elternpakete beziehungsweise stabile Plugins die Fixes enthalten.

Ein Update des Quellstands verändert bereits veröffentlichte Binärdateien nicht.
Ein neuer öffentlicher Download benötigt einen eigenen Build und eine eigene
Release-Version; das unveränderliche `v0.1.0` wird nicht ausgetauscht.
