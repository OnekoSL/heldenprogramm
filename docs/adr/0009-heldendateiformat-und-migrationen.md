# ADR 0009: Heldendateiformat und Migrationen

- Status: akzeptiert, durch QA-001 auf Format v3 fortgeschrieben
- Datum: 2026-08-25

## Kontext

Persönliche Helden sollen langfristig lesbar bleiben und stets erkennen lassen,
mit welchem unveränderlichen Regelpaket sie erstellt wurden. Änderungen am
Dateivertrag dürfen keine Fachwerte stillschweigend ergänzen oder verwerfen.
Konkrete Dateisystemoperationen und Sicherungsstrategien sind noch nicht Teil
dieser Entscheidung.

## Entscheidung

- `heldenprogramm-hero-file` ist die plattformunabhängige Rust-Quelle für den
  öffentlichen Heldendateivertrag `*.held.json`.
- Die aktuelle v3-Hülle enthält eine explizite Formatversion, den vollständigen
  Regelpaketfingerabdruck und den typisierten `Heldenentwurf`.
- Persistierte Domänenstrukturen lehnen unbekannte Felder ab. Optionale
  schrittgebundene Zustände müssen als vorhandene Felder mit `null` gespeichert
  werden, damit fehlende Daten nicht unbemerkt als bewusste Leere gelten.
- Der Loader liest zunächst nur den numerischen Versionskopf und deserialisiert
  anschließend den vollständig typisierten Vertrag dieser Version.
- Die flache interne v0-Hülle wird zunächst verlustfrei umgehüllt. CORE-002
  ergänzt in v2 `geschlecht` und die optionale AP-Zweckbindung. QA-001 ergänzt
  in v3 Aussehenswürfe, Paketwahlen, Mehrfachprofessionen, eine eindeutige
  Alterswahl und typisierten Besonderen Besitz. Migrationen laufen ausschließlich
  sequenziell bis v3; fehlende Entscheidungen werden als `null` beziehungsweise
  leere Sammlung ergänzt und ein v2-Alterswert wird als freie Alterswahl
  übernommen.
- Die Serialisierung ist deterministisch und erzeugt UTF-8-JSON mit zwei
  Leerzeichen, LF und genau einem abschließenden Zeilenumbruch.
- Für die Dateihülle wird kein separates JSON Schema erzeugt. Rust und die daraus
  generierten TypeScript-Verträge bilden die öffentliche Schnittstelle.

## Folgen

In-Memory-Laden, Migration und Serialisierung lassen sich ohne Tauri und ohne
Dateisystem testen. Ein Held kann vor fachlicher Neuberechnung exakt einem
Regelpaket zugeordnet werden. Dateidialoge, atomare Schreibvorgänge, Backups und
Wiederherstellung bleiben klar abgegrenzt und folgen mit `IO-002`; die fachliche
Prüfung gegen das Paket folgt mit `CORE-002`.
