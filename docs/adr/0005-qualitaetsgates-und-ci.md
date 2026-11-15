# ADR 0005: Qualitätsgates und Windows-CI

- Status: akzeptiert
- Datum: 2026-08-24

## Kontext

Der TypeScript-/Rust-Workspace benötigt einen einzigen reproduzierbaren
Qualitätsnachweis. Die späteren öffentlichen Datenverträge sollen dieselbe
Prüfinfrastruktur verwenden können, ohne private Regeldaten in das
Code-Repository oder dessen CI zu übernehmen.

## Entscheidung

- `pnpm check` ist der verbindliche lokale und automatisierte Gesamtcheck.
- ESLint prüft TypeScript und React-Regeln, Prettier die Formatierung und der
  TypeScript-Compiler die statischen Typen.
- Vitest mit jsdom und React Testing Library prüft die Oberfläche; Cargo prüft
  Formatierung, Clippy-Warnungen und Rust-Unit-Tests.
- JSON Schema Draft 2020-12 ist der Vertrag für öffentliche Datenschemas. Ein
  AJV-basiertes Werkzeug validiert Schemas sowie gültige und ungültige JSON- oder
  YAML-Fixtures.
- GitHub Actions führt denselben Gesamtcheck in einem privaten Windows-Job aus.
  Die CI liest weder das private Regel-Repository noch lokale Regeldaten.
- Der Tauri-Build erzeugt nur die optimierte EXE. Artefakt-Upload, Installer und
  Signierung bleiben späteren Release-Aufgaben vorbehalten.

## Folgen

Lokale und automatisierte Prüfung können nicht still auseinanderlaufen. Neue
Schemas müssen Positiv- und Negativbeispiele mitbringen. Der Windows-Gesamtjob
ist langsamer als getrennte Plattformjobs, bildet aber die einzige derzeit
unterstützte Zielplattform vollständig ab.

## Ergänzung vom 2026-11-15: Lokale Windows-Runner

Die Windows-Jobs beider Repositories verwenden jeweils einen eigenen
Self-hosted Runner in einer angemeldeten Windows-Sitzung. GitHub verwaltet
Auslösung, Commit-Zuordnung und Ergebnisse weiterhin. Die Linux-Prüfungen des
Regelwerks bleiben auf GitHub-gehosteten Ubuntu-Runnern.

Getrennte CI-Checkouts und Build-Caches erhalten die Repository-Grenzen.
Der Windows-Gesamtcheck erhält 90 Minuten, die private Windows-Abnahme
120 Minuten und die Linux-Fachkonformität 90 Minuten. Der Prüfumfang bleibt
unverändert. Betriebsdetails stehen im [Runner-Handbuch](../windows-runner.md).
