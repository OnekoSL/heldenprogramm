# Rust-Fachmodule

- `domain` enthält den plattformunabhängigen Heldenentwurf und seine fachlichen
  Grundtypen. Berechnungen und Regelpaketauflösung gehören nicht in dieses Crate.
- `contracts` bündelt öffentliche Transporttypen und erzeugt daraus die
  versionierten TypeScript-Verträge.
- `rule-data` definiert Regeldaten- und Regelpaketverträge sowie die daraus
  erzeugten JSON-Schemas.
- `rule-engine` wertet einen Heldenentwurf rein und deterministisch gegen ein
  unveränderliches Regelpaket aus. Es erzeugt kanonische Berechnungen,
  Buchungen, Prüfergebnisse und den abgeleiteten Heldenstatus. Ein separater
  Abgleich bereinigt bei Rücksprüngen ausschließlich strukturell ungültige
  Folgeentscheidungen und liefert dazu einen typisierten Bericht.
- `hero-file` kapselt die strikte Heldendateihülle, deterministische
  JSON-Serialisierung und reine In-Memory-Migrationen. Dateisystemzugriffe
  gehören nicht in dieses Crate.

Der Tauri-Anwendungskern unter `apps/desktop/src-tauri` verwendet ausschließlich
die öffentlichen Verträge und enthält keine parallelen Fachtypen.
