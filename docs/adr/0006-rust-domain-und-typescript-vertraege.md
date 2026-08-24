# ADR 0006: Rust-Domänenkern und TypeScript-Verträge

- Status: akzeptiert
- Datum: 2026-08-24

## Kontext

Der Heldenentwurf wird von Rust berechnet und von React dargestellt. Manuell
gedoppelte Typen könnten unbemerkt auseinanderlaufen. Gleichzeitig sind die
Regeldatenkataloge und das persistierte Heldendateiformat noch nicht festgelegt.

## Entscheidung

- `heldenprogramm-domain` ist die alleinige Quelle für den fachlichen
  Heldenentwurf und gemeinsame Referenz- und Quellentypen.
- `heldenprogramm-contracts` enthält Transport-DTOs und erzeugt mit `ts-rs` das
  private pnpm-Paket `@heldenprogramm/contracts`.
- Generierte TypeScript-Dateien werden versioniert. Ein bytegenauer Neuaufbau in
  einem temporären Verzeichnis verhindert Vertragsdrift.
- Helden-IDs sind UUID v7. Noch nicht erreichte Schritte erscheinen ausdrücklich
  als `null`; Sammlungen verwenden eine deterministische Reihenfolge.
- Ausstehende Katalogreferenzen bleiben als diskriminierter Zustand mit einem
  typisierten Grund sichtbar.

## Folgen

React importiert öffentliche Typen aus dem generierten Paket und implementiert
keine eigenen Fachverträge. Die generierten Dateien werden nicht manuell
formatiert oder gelintet, aber vom TypeScript-Compiler und dem Vertragscheck
geprüft. Katalogschemas, Regelberechnungen und das versionierte Heldendateiformat
bleiben ausdrücklich `DATA-002`, `CORE-002` und `IO-001` vorbehalten.
