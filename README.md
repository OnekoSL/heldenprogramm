# Neues Heldenprogramm

Lokale, offline nutzbare Desktop-Anwendung zur regelkonformen Erstellung von
DSA-4.1-Helden. Das Projekt startet Windows-first, hält den Fachkern aber
plattformunabhängig.

## Projektstatus

Das Projekt befindet sich im Meilenstein **M0 – Projektfundament**. Die stabile
Zielreihenfolge steht in [ROADMAP.md](ROADMAP.md), die operative Arbeitsliste in
[TODO.md](TODO.md).

Der erste nutzbare Schnitt soll einen nichtmagischen Helden über alle zwölf
Erstellungsschritte führen, validieren und als versionierte JSON-Datei speichern.
Der festgelegte Referenzpfad lautet:

`mittellaender` → `mittellaendische-staedte` → `handwerker-handwerkerin`

## Technischer Rahmen

- Tauri als Desktop-Shell
- React, Vite und TypeScript für die Oberfläche
- Rust als alleinige Quelle für Domänenmodell, Regeln, Speicherung und Import
- `pnpm` und ein Cargo-Workspace für Build und Tests
- YAML als Pflegeformat der privaten Regeldaten; deterministisch erzeugtes JSON
  als Laufzeitformat

Die Architekturentscheidungen sind unter [docs/adr](docs/adr) dokumentiert.

## Repository-Grenzen

Dieses Repository enthält ausschließlich öffentlichkeitsfähigen Anwendungscode,
Verträge und Projektdokumentation. Die aus Publikationen abgeleiteten Regeldaten
liegen getrennt im privaten Schwester-Repository `..\regelwerk`. Regelwerks-PDFs,
historische Java-Projekte und persönliche Heldendateien gehören in keines der
beiden Repositories.

Es gibt derzeit bewusst keine öffentliche Lizenz oder Distribution. Eine
Community-Veröffentlichung bleibt bis zur Rechteprüfung gesperrt.

## Noch nicht vorhanden

Der Tauri-Workspace, die Regel-Engine und die Benutzeroberfläche werden erst in
den folgenden TODOs angelegt. Bis dahin ist dieses Repository das verbindliche
Planungs- und Architekturfundament.

