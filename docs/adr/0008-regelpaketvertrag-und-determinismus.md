# ADR 0008: Regelpaketvertrag und deterministischer Build

- Status: akzeptiert
- Datum: 2026-08-25

## Kontext

Die Anwendung soll private YAML-Regeldaten laden können, ohne dass Daten oder
Builder Teil des öffentlichen Code-Repositorys werden. Zugleich benötigt die
spätere Regel-Engine einen stabilen, unabhängig prüfbaren Laufzeitvertrag.

## Entscheidung

- `heldenprogramm-rule-data` ist die kanonische Rust-Quelle für den öffentlichen
  Regelpaketvertrag und das daraus erzeugte JSON Schema.
- Das private Regel-Repository erzeugt eine einzelne `*.rulepack.json`-Datei mit
  Manifest, acht typisierten Katalogmaps und einem Referenzindex.
- Regel-, Paket-, Schema- und Formatversion sind getrennte Begriffe. Die
  eingecheckte Paketkonfiguration legt Regel- und Paketversion fest.
- Kompakte Quellreferenzen bleiben in Katalogeinträgen erhalten. Der generierte
  Referenzindex ergänzt Anzeigename, Quelle und Katalogversion zentral.
- Eine eingebettete SHA-256-Prüfsumme wird über die RFC-8785-kanonisierte Form
  des vollständigen Pakets ohne das Prüfsummenfeld berechnet.
- Zeitstempel, Pfade und Git-Zustände sind kein Bestandteil des Pakets. Leere
  Pakete sind bis zur Formalisierung echter Regeldaten zulässig.

## Folgen

Der Paketinhalt lässt sich offline, sprachübergreifend und reproduzierbar
verifizieren. Generierte Pakete selbst bleiben ignorierte private Artefakte.
CORE-002 kann den Rust-Vertrag direkt laden und kompakte Katalogreferenzen über
den Index in vollständige Laufzeitreferenzen auflösen.
