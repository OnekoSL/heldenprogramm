# Arbeitsanleitung für das Heldenprogramm

## Einstieg und Arbeitsweise

- Mit dem Nutzer auf Deutsch kommunizieren; Änderungen, Prüfungen und verbleibende Einschränkungen knapp nennen.
- Vor Änderungen `git status --short` prüfen und vorhandene Nutzeränderungen erhalten.
- Zuerst `README.md` und die für den Auftrag relevanten Teile von `TODO.md`, `ROADMAP.md` und `docs/adr` lesen. Modulgrenzen stehen in `crates/README.md`.
- Mit `rg --files` und gezieltem `rg` suchen. Suchen auf betroffene Module begrenzen; `node_modules`, `target`, generierte Ausgaben und temporäre Verzeichnisse normalerweise ausschließen.
- Vorhandene Muster verwenden, Änderungen auf den Auftrag begrenzen und unabhängige Umbauten vermeiden.
- Aufgabenstatus in TODO/Roadmap pflegen. Diese Anleitung nur bei dauerhaft geänderten Arbeitsabläufen aktualisieren.

## Projekt und benachbarte Verzeichnisse

Dieses Repository enthält eine offline nutzbare DSA-4.1-Desktopanwendung: Rust als Fachkern, Tauri als Desktop-Shell sowie React, TypeScript und Vite für die Oberfläche.

- `../regelwerk`: private Fachspezifikation, YAML-Regeldaten, Regelpaketbau und private Abnahme. Vor Änderungen dort dessen eigene Anleitungen lesen.
- `../helden-software-loader`: Java/Maven-Erweiterung der alten Helden-Software.
- `../heldensoftwareplugin`: bestehendes Plugin, unter anderem für den MapTool-Export.
- Lokaler Entwicklungsstamm: `J:\Projekte\neues Heldenprogramm`.
- `C:\Program Files (x86)\Helden-Software` enthält die installierte `helden.jar`; dort liegt kein Quellcode des neuen Programms. Entwicklungsbefehle im passenden Repository ausführen.

## Architekturgrenzen

- `apps/desktop`: React-Oberfläche; `apps/desktop/src-tauri`: Desktop-Anbindung und IPC.
- `crates/domain`: plattformunabhängiger Heldenentwurf und Grundtypen.
- `crates/rule-engine`: reine, deterministische Fachberechnungen gegen ein unveränderliches Regelpaket. Keine zweite Regelimplementierung im Frontend anlegen.
- `crates/contracts`: öffentliche Rust-DTOs und TypeScript-Export. Das Frontend nutzt `@heldenprogramm/contracts` statt paralleler Fachtypen.
- `crates/rule-data`: Regeldatenverträge und JSON-Schemaexport.
- `crates/hero-file`: Heldendateiformat, Serialisierung und reine Migrationen; Dateizugriffe gehören in `crates/hero-storage`.
- `crates/hld-import`: ZIP/XML-Altimport; `crates/wizard`: Formularprojektion und schrittweise Bearbeitung.
- `packages/contracts/src/generated` und exportierte Regeldatenschemas über ihre Generatoren aktualisieren, nicht manuell bearbeiten.

## Befehle und Prüfung

Versionsdateien und `package.json` sind maßgeblich. Der geprüfte Stand verwendet Node 24.22.x und pnpm 11.19.x; Rust ist in `rust-toolchain.toml` festgelegt. Abhängigkeiten bei Bedarf mit `pnpm install --frozen-lockfile` installieren; Lockfiles nicht beiläufig erneuern.

Die folgenden Befehle laufen im Wurzelverzeichnis dieses Repositorys:

| Anlass                      | Befehl                                                         |
| --------------------------- | -------------------------------------------------------------- |
| Oberfläche entwickeln       | `pnpm dev`                                                     |
| TypeScript und UI prüfen    | `pnpm typecheck`, `pnpm lint`, `pnpm test:web`                 |
| Rust kompilieren / testen   | `pnpm cargo:check`, `pnpm test:rust`                           |
| Formatierung prüfen         | `pnpm format:check`, `pnpm rust:fmt`                           |
| Rust-DTOs geändert          | `pnpm contracts:generate`, danach `pnpm contracts:check`       |
| Regeldatenverträge geändert | `pnpm rules:schema:generate`, danach `pnpm rules:schema:check` |
| HLD-Import geändert         | `pnpm hld:fixtures:check`                                      |
| Verbindlicher Gesamtcheck   | `pnpm check`                                                   |
| Desktop-EXE bauen           | `pnpm build:desktop`                                           |

- Zuerst passende Einzelprüfungen für schnelle Rückmeldung ausführen. Vor Abschluss von Codeänderungen den dokumentierten Gesamtcheck ausführen; fehlende Voraussetzungen oder Fehlschläge ausdrücklich nennen.
- Bei reinen Dokumentationsänderungen passende Inhalts-, Link- und Formatprüfungen nutzen; keinen Desktop-Build allein wegen einer AGENTS.md-Änderung starten.
- Für die Heldenerstellung benötigt die App ein privates Regelpaket. `HELDENPROGRAMM_RULEPACK` muss einen absoluten Pfad enthalten; den aktuellen Paketnamen aus der README bzw. dem vorhandenen Build ermitteln.
- Im Schwester-Repository `regelwerk` prüft `pnpm check` Spezifikation und Regeldaten. `pnpm rules:package:build` baut das Paket. `pnpm qa:acceptance` führt die private Konformitäts- und Windows-Abnahme aus; Voraussetzungen in dessen README beachten.
- Für die Java-Altprojekte deren eigene README und Buildkonfiguration verwenden; diese pnpm-/Cargo-Befehle gelten dort nicht.

## Daten und Kompatibilität

- Fachliche DSA-4.1-Regeln aus der lokalen Spezifikation und belegten Quellen ableiten. Ungeklärte Regeln ausdrücklich kennzeichnen, keine Werte erfinden.
- Private Regeldaten und Quellen im dafür vorgesehenen Bereich belassen. Das Code-Repository und der normale Desktop-Build bleiben frei von privaten Regelpaketen; private Releases werden aus `regelwerk` gebaut.
- Für Import- und Speicherprüfungen synthetische Fixtures bzw. Kopien verwenden. Echte Heldendateien und Plugin-Konfigurationen nicht als Testausgaben überschreiben.
- Die installierte `helden.jar` nur ändern oder ersetzen, wenn dies zum konkreten Auftrag gehört; zuvor eine wiederherstellbare Sicherung erstellen.
- Änderungen an Dateiformaten, Migrationen, IDs und Importverhalten auf vorhandene Daten und Rückwärtskompatibilität prüfen.
