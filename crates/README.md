# Rust-Fachmodule

- `domain` enthält den plattformunabhängigen Heldenentwurf und seine fachlichen
  Grundtypen. Berechnungen und Regelpaketauflösung gehören nicht in dieses Crate.
- `contracts` bündelt öffentliche Transporttypen und erzeugt daraus die
  versionierten TypeScript-Verträge.

Der Tauri-Anwendungskern unter `apps/desktop/src-tauri` verwendet ausschließlich
die öffentlichen Verträge und enthält keine parallelen Fachtypen.
