# ADR 0014: Wizard-Shell und externes Regelpaket zur Laufzeit

- Status: akzeptiert
- Datum: 2026-08-27

## Kontext

Die Oberfläche benötigt einen echten, von Rust ausgewerteten Entwurf, ohne
private Regeldaten in das Code-Repository oder in die Anwendung einzubetten.
UI-001 soll Navigation und Fehlerdarstellung erproben, aber noch keine
Fachentscheidungen bearbeiten oder Dateien speichern. Quellenhinweise sollen
auf erlaubte Produktseiten führen können, ohne allgemeine Browser- oder
Netzwerkrechte zu vergeben.

## Entscheidung

- `initialisiere_wizard` liest ausschließlich den absoluten Pfad aus
  `HELDENPROGRAMM_RULEPACK`. Die Datei ist auf 64 MiB begrenzt und wird vor der
  Auswertung typisiert, fachlich und über RFC-8785/SHA-256 geprüft.
- Eine erfolgreiche Initialisierung erzeugt genau einen kanonischen
  `Heldenentwurf` und hält den Snapshot für die laufende Tauri-Sitzung stabil.
  Fehler werden nicht gespeichert, damit „Erneut versuchen“ eine korrigierte
  Konfiguration laden kann.
- Rust projiziert Prüfergebnisse auf eine feste Registry der zwölf
  Erstellungsschritte. JSON-Pfade haben Vorrang vor Regel-ID-Gruppen;
  unbekannte Meldungen bleiben in der Abschlussprüfung sichtbar.
- React zeigt diesen Snapshot schreibgeschützt. Die Navigation verändert nur
  den dargestellten Schritt und enthält keine Fachlogik.
- `System`, `Hell` und `Dunkel` verwenden dieselbe semantische Struktur. Nur
  manuelle Auswahl wird in `heldenprogramm.theme` gespeichert; Systemmodus
  folgt `prefers-color-scheme`.
- Ein versionierter Präsentationskatalog kennt ausschließlich `wdh3` und
  `lc2`. Tauri Opener darf exakt deren zwei F-Shop-URLs öffnen. Unbekannte
  Quellen bleiben mit ID und Seiten sichtbar, erhalten jedoch keinen Link.
- Fluff-, Hintergrund-, Cover- und Beschreibungstexte werden weder geladen
  noch übernommen. Die Links sind Präsentationsmetadaten und verändern keinen
  Fachvertrag.

## Folgen

Das private Regelpaket muss vor dem Start separat gebaut werden. Die Anwendung
bleibt bei einem fehlenden oder beschädigten Paket bedienbar und erklärt die
Einrichtung. Regelpaketformat v2, Paketversion `0.1.0-alpha.1` und
Heldendateiformat v3 bleiben unverändert. Eingabeformulare folgen mit UI-002;
Dateisystemdialoge, Speichern und Backups folgen mit IO-002.
