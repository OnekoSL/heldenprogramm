# ADR 0007: Regeldatenverträge und Schema-Snapshot

- Status: akzeptiert
- Datum: 2026-08-25

## Kontext

Die Anwendung benötigt öffentliche, typisierte Verträge für private
maschinenlesbare Regeldaten. Beide Repositories müssen unabhängig prüfen können,
ohne private Daten in das Code-Repository oder eine Netzwerkabhängigkeit in die
Regeldatenprüfung einzuführen.

## Entscheidung

- `heldenprogramm-rule-data` ist die kanonische Rust-Quelle für Katalogtypen,
  Referenzen, Bedingungen, Wertausdrücke und Paketoperationen.
- `schemars` erzeugt sechs geschlossene JSON-Schemas nach Draft 2020-12. Ein
  bytegenauer Driftcheck schützt die versionierten Dateien.
- Das private Regel-Repository versioniert einen identischen Snapshot mit einem
  SHA-256-Manifest und validiert seine YAML-Dateien vollständig offline.
- Eine YAML-Datei enthält genau einen Eintrag. Varianten sind eigene Einträge;
  ihre Identität besteht aus Katalogart und ID.
- Nicht verlustfrei formalisierbare Angaben werden typisiert als `ausstehend`
  gespeichert. Freie JSON-Werte und undurchsichtige Formelstrings sind verboten.

## Folgen

Rust, TypeScript und JSON Schema können nicht unbemerkt auseinanderlaufen. Eine
Schemaänderung erfordert Regeneration und bewusste Snapshot-Synchronisierung.
Regelpaketmanifest, Paketversion und deterministischer YAML→JSON-Build folgen mit
`DATA-003`; echte DSA-Katalogeinträge folgen mit `DATA-004`.
