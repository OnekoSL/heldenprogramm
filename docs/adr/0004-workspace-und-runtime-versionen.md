# ADR 0004: Workspace und Runtime-Versionen

- Status: akzeptiert
- Datum: 2026-08-24

## Kontext

Der Tauri-Anwendungskern und die späteren Rust-Fachmodule sollen unabhängig
voneinander wachsen können. Gleichzeitig muss der lokale Build reproduzierbar
sein. Die global installierte Node-25-Linie ist nicht mehr unterstützt und darf
nicht stillschweigend für den Build verwendet werden.

## Entscheidung

- React und Tauri liegen gemeinsam unter `apps/desktop`.
- Von Tauri unabhängige Fachmodule werden später als eigene Crates unter
  `crates` ergänzt.
- Das Repository besitzt je einen gemeinsamen pnpm- und Cargo-Workspace sowie
  genau ein Lockfile pro Ökosystem.
- Node 24.19 LTS, pnpm 11.19 und Rust 1.93.1 werden festgeschrieben. Eine
  Node-Version außerhalb von 24.19.x wird durch `engine-strict` abgelehnt.
- Die Anwendung trägt die technische Kennung `de.heldenprogramm.desktop` und
  beginnt bei `0.1.0-alpha.0`.
- FND-003 erzeugt nur die optimierte Windows-EXE. Installer und Signierung
  bleiben Bestandteil von `REL-001`.

## Folgen

Frontend und Fachkern erhalten klare Grenzen, ohne bereits leere Fach-Crates zu
erfinden. Entwickler benötigen die festgelegten Laufzeiten. Der Build bleibt bis
zur Release-Phase frei von Installer- und Signierungsanforderungen.
