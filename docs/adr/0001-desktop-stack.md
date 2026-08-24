# ADR 0001: Desktop-Stack

- Status: akzeptiert
- Datum: 2026-08-24

## Kontext

Die Anwendung soll zuerst unter Windows laufen, offline nutzbar und später ohne
Neuentwurf des Fachkerns auf Linux und macOS übertragbar sein. Die vorhandenen
Java-Projekte dienen nur als historische Referenz.

## Entscheidung

- Tauri stellt Desktop-Lebenszyklus und Betriebssystemintegration bereit.
- React mit Vite und TypeScript bildet ausschließlich die Benutzeroberfläche.
- Rust ist alleinige Quelle für Domänenmodell, Regel-Engine, Persistenz,
  Migrationen und HLD-Import.
- Fachentscheidungen werden über typisierte Tauri-Schnittstellen übertragen; in
  TypeScript wird keine zweite Regelimplementierung gepflegt.
- `pnpm` verwaltet Frontend-Abhängigkeiten, Cargo den Rust-Workspace.

## Folgen

Der Domänenkern bleibt unabhängig von Tauri testbar. Zusätzlicher Aufwand
entsteht für die Generierung beziehungsweise Prüfung gemeinsamer Verträge.

