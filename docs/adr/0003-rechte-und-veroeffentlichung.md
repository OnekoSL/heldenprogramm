# ADR 0003: Rechte und Veröffentlichung

- Status: akzeptiert
- Datum: 2026-08-24

## Kontext

Die aktuelle Fachspezifikation und die geplanten Kataloge beruhen auf
DSA-4.1-Publikationen. Die Fanrichtlinie erlaubt keine pauschale freie
Weiterlizenzierung geschützter Texte und Materialien.

## Entscheidung

- Beide Repositories und alle Builds bleiben zunächst privat.
- Für Regeldaten wird keine Open-Source- oder Creative-Commons-Lizenz vergeben.
- Ein öffentliches Repository oder Release darf keine abgeleiteten Regeldaten,
  PDFs oder persönlichen Heldendateien enthalten.
- Vor einer Community-Veröffentlichung werden Code-Lizenz, Fanprojekt-Hinweise,
  Markenkennzeichnung und die ausdrückliche Erlaubnis für die Regeldaten separat
  geklärt und dokumentiert.
- Die Rechteprüfung ist ein Release-Gate und darf nicht durch einen technischen
  Buildschritt umgangen werden.

Offizielle Referenz: <https://ulisses-spiele.de/fan-richtlinie/>

## Folgen

Private Entwicklung und Eigennutzung können fortgesetzt werden. Öffentliche
Distribution bleibt bis zum Abschluss von `REL-002` blockiert.

