# IO-004: MCP-Steuerung

Prüfstand: 2026-11-09. Ausschließlich synthetische Helden und neutrale Regeldaten.

## Automatisierte Prüfungen

- `cargo test --locked -p heldenprogramm --lib mcp`: sechs Tests für reine
  Vorschau, exakt passende Übernahme, neue Revision und ungespeicherten Stand,
  veraltete und doppelte Übernahmen, parallele Aufrufe, strikte Eingaben,
  begrenzten Prüfungsspeicher, Tokenprüfung, Widerruf und Anfragengröße.
- `pnpm mcp:build` und `pnpm test:mcp`: zwei Tests mit dem offiziellen
  MCP-SDK-Client gegen den tatsächlich gebündelten stdio-Adapter und für
  fehlende Verbindungseinstellungen.
- `pnpm test:web`: 63 Tests, darunter unmittelbare MCP-Aktualisierung,
  Abweisung älterer Ereignisse, Erhalt offener Formularentwürfe, verspätete
  UI-Antworten sowie Aktivieren und Trennen der Verbindung.
- `pnpm check`: vollständiger Projektcheck einschließlich Adapterbau und
  Adaptertests **bestanden**, einschließlich aller Rust-Tests, Clippy,
  Schema-/Vertragsprüfungen, PDF-/Ausgabeprüfungen, Versions-/Release-Grenzen
  und abschließendem normalem Windows-Build.

Der Prüflauf verwendete Node 24.19.0, pnpm 11.19.0 und Rust 1.93.1. Für die
bestehenden PDF-Prüfungen wurden der vorhandene Python-3.12-Interpreter über
`HELDENPROGRAMM_PDF_PYTHON` und dessen PyMuPDF 2.0 über `PYTHONPATH` eingebunden.
Das voreingestellte Python 3.10 enthielt dieses Modul nicht. Diese Einstellungen
galten ausschließlich für den Prüflauf; globale Konfigurationen blieben erhalten.

## Windows-Abnahme

`apps/mcp/qa/desktop.spec.mjs` verbindet den offiziellen MCP-SDK-Client über die
im tatsächlichen Fenster angezeigte Konfiguration mit der laufenden
Windows-Anwendung. Es wird kein Desktop-Befehl nachgebildet oder gemockt.
Der Test prüft Lesen, unveränderten Stand nach Vorschau, Übernehmen und sichtbare
Aktualisierung, den Erhalt eines offenen lokalen Formularentwurfs nach einer
weiteren KI-Änderung, bewusstes Neuladen sowie den widerrufenen Zugang nach
„KI-Verbindung trennen“.

Mit den im Projekt festgelegten Node-/pnpm-Versionen in PowerShell ausführen:

```powershell
pnpm e2e:build
$env:HELDENPROGRAMM_RULEPACK = (Resolve-Path "crates/rule-engine/tests/fixtures/neutral.rulepack.json").Path
$env:HELDENPROGRAMM_E2E_SPEC = (Resolve-Path "apps/mcp/qa/desktop.spec.mjs").Path
New-Item -ItemType Directory -Force ".cache/mcp" | Out-Null
$env:HELDENPROGRAMM_E2E_TEMP = (Resolve-Path ".cache/mcp").Path
pnpm e2e:run
pnpm build:desktop
```

Der letzte Befehl stellt die normale EXE ohne Testinstrumentierung wieder her.
Einzelheiten der Laufumgebung stehen in `qa/e2e/wdio.conf.ts`.
Ergebnis: **bestanden**, ein vollständiges Windows-Szenario mit allen drei
MCP-Werkzeugen und sichtbarer Aktualisierung, geprüft am 2026-11-09.
Der verwendete eingebettete WebDriver funktioniert; der Dienst meldet daneben
eine unzutreffende Diagnose zum nicht benötigten externen `tauri-driver` und
eine Warnung beim Aufräumen seines Mock-Stores. Der Test verwendet keine Mocks
und endet mit Exitcode 0.

Der erste Windows-Lauf deckte einen nicht von Node.js lesbaren verbatim-Pfad
aus der Tauri-Ressourcenauflösung auf. Die ausgegebene Konfiguration verwendet
deshalb die mit `dunce::simplified` bereinigte Windows-Schreibweise. Leerzeichen
im Installationspfad bleiben Bestandteil eines einzelnen Arguments.

Protokoll und Bildschirmbilder liegen ausschließlich unter `.cache/mcp`:
`windows.log`, `mcp-formularkonflikt.png` und `mcp-abschluss.png`. Sie werden nicht
eingecheckt. Der Test trennt die gezeigte Verbindung vor seinem Abschluss.

## Funktionsgrenzen

Der erste Schnitt steuert einen geöffneten Wizard-Helden. Der separate
HLD-Altbestandseditor, Dateizugriff, Speichern, Import, PDF/Druck und
Regelpaketwechsel besitzen keine MCP-Werkzeuge. Neue KI-Modelle, ein eingebauter
Chat, Undo und dauerhafte Client-Einrichtung sind nicht Bestandteil von IO-004.
Die bisherige DSA-Regelabdeckung wird unverändert verwendet.
