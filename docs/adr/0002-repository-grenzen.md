# ADR 0002: Repository-Grenzen

- Status: akzeptiert
- Datum: 2026-08-24

## Kontext

Die Regelwerks-PDFs umfassen mehrere Gigabyte, die formalisierte Spezifikation
enthält aus Publikationen abgeleitete Daten, und die historischen Java-Projekte
haben eigene Git-Historien. Eine spätere Veröffentlichung des Anwendungscodes
darf diese Inhalte nicht versehentlich einschließen.

## Entscheidung

- `heldenprogramm` enthält Anwendungscode, öffentliche Datenverträge,
  Architektur und Projektplanung.
- Das bestehende `regelwerk` wird als getrenntes privates Repository geführt und
  enthält Fachspezifikation sowie pflegbare YAML-Regeldaten.
- PDFs, persönliche Heldendateien und die historischen Java-Projekte bleiben
  außerhalb beider Repository-Wurzeln.
- Generierte JSON-Regelpakete werden nicht versioniert. Lokale Builds beziehen
  sie später über einen ignorierten Konfigurationspfad.
- `ROADMAP.md` und `TODO.md` im Code-Repository koordinieren beide Arbeitsströme.

## Folgen

Code und private Inhalte können getrennt gesichert und berechtigt werden. Der
Regelpaket-Vertrag muss deshalb versioniert und unabhängig validierbar sein.

