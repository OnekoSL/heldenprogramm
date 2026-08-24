# Neues Heldenprogramm

Lokale, offline nutzbare Desktop-Anwendung zur regelkonformen Erstellung von
DSA-4.1-Helden. Das Projekt startet Windows-first, hält den Fachkern aber
plattformunabhängig.

## Projektstatus

Das Projekt befindet sich im Meilenstein **M0 – Projektfundament**. Die stabile
Zielreihenfolge steht in [ROADMAP.md](ROADMAP.md), die operative Arbeitsliste in
[TODO.md](TODO.md).

Der erste nutzbare Schnitt soll einen nichtmagischen Helden über alle zwölf
Erstellungsschritte führen, validieren und als versionierte JSON-Datei speichern.
Der festgelegte Referenzpfad lautet:

`mittellaender` → `mittellaendische-staedte` → `handwerker-handwerkerin`

## Technischer Rahmen

- Tauri als Desktop-Shell
- React, Vite und TypeScript für die Oberfläche
- Rust als alleinige Quelle für Domänenmodell, Regeln, Speicherung und Import
- `pnpm` und ein Cargo-Workspace für Build und Tests
- YAML als Pflegeformat der privaten Regeldaten; deterministisch erzeugtes JSON
  als Laufzeitformat

Die Architekturentscheidungen sind unter [docs/adr](docs/adr) dokumentiert.

## Voraussetzungen

- Windows 10 oder neuer mit Microsoft Edge WebView2
- Microsoft C++ Build Tools mit „Desktopentwicklung mit C++“
- Node.js 24.19 LTS (siehe `.node-version`)
- pnpm 11.19
- Rust 1.93.1 für `x86_64-pc-windows-msvc`

Node-, pnpm- und Rust-Versionen sind im Repository festgeschrieben. Eine
Node-Version außerhalb von 24.19.x wird wegen `engine-strict` abgelehnt.

## Workspace

```text
apps/desktop/          React-/Vite-Oberfläche und Tauri-Anwendung
crates/                spätere, von Tauri unabhängige Rust-Fachmodule
Cargo.toml             gemeinsamer Cargo-Workspace
pnpm-workspace.yaml    gemeinsamer JavaScript-Workspace
```

Abhängigkeiten werden aus dem Wurzelverzeichnis installiert:

```powershell
pnpm install --frozen-lockfile
```

## Entwicklung und Build

```powershell
# Desktop-Anwendung im Entwicklungsmodus starten
pnpm dev

# Nur React/TypeScript bauen
pnpm build:web

# Gesamten Rust-Workspace prüfen
pnpm cargo:check

# Optimierte Windows-EXE ohne Installer erzeugen
pnpm build:desktop
```

Die Release-EXE entsteht unter `target/release/heldenprogramm.exe`. Installer,
Signierung und Veröffentlichung folgen erst mit `REL-001`.

## Repository-Grenzen

Dieses Repository enthält ausschließlich öffentlichkeitsfähigen Anwendungscode,
Verträge und Projektdokumentation. Die aus Publikationen abgeleiteten Regeldaten
liegen getrennt im privaten Schwester-Repository `..\regelwerk`. Regelwerks-PDFs,
historische Java-Projekte und persönliche Heldendateien gehören in keines der
beiden Repositories.

Es gibt derzeit bewusst keine öffentliche Lizenz oder Distribution. Eine
Community-Veröffentlichung bleibt bis zur Rechteprüfung gesperrt.

## Aktueller Funktionsumfang

Der Desktop-Workspace und eine minimale, typisierte Tauri-Schnittstelle sind
vorhanden. Die Startseite liest Anwendungsname und Version aus dem Rust-Kern. Die
Regel-Engine und der eigentliche Erstellungsablauf folgen in den nächsten TODOs.
