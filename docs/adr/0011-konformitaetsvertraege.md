# ADR 0011: Erweiterte Konformitätsverträge

- Status: akzeptiert
- Datum: 2026-08-26

## Kontext

Die 172 fachlichen Prüffälle referenzieren Katalogfamilien und Wirkungen, die im
ersten Regeldatenvertrag noch ausdrücklich ausstehend waren. Eine vollständige
Konformitätsprüfung darf diese Werte weder aus Anzeigenamen noch aus bekannten
DSA-IDs ableiten.

## Entscheidung

- Schema v2 formalisiert 17 Katalogarten. Neu hinzu kommen Fertigkeiten, Zauber,
  Repräsentationen, Liturgien, Rituale, Traditionen, Weihen,
  Altersgrundgruppen und Ausrüstung.
- Geschlossene Effekttypen erweitern Merkmale und Sonderfertigkeiten. Fachlogik
  wird ausschließlich durch typisierte Felder, Bedingungen und Operationen
  beschrieben.
- Der fallbezogene DATA-004-Ausschnitt stabilisiert Schema v2 vor seiner ersten
  privaten Nutzung: Pflicht- und Variantenwahlen besitzen Kardinalitäten und
  optionale Punktebudgets, Kultur-/Professionskonflikte eine ausdrückliche
  Priorität und Würfeltabellen eine typisierte Auswertungsart. Ersetzungen von
  Aussehen, Größe, Gewicht und Modifikator-Maps sind eigene Operationsarme;
  freie Feldpfade oder Formelausdrücke bleiben ausgeschlossen.
- Paketformat v2 führt für jede formalisierte Katalogart eine verpflichtende
  Katalog-, Zähler- und Referenzindex-Map. Die Paketversion des privaten
  QA-Ausschnitts ist `0.1.0-alpha.1`.
- Die v1-Schemas bleiben unverändert erhalten. Generator, Builder und Anwendung
  erzeugen beziehungsweise lesen ausschließlich v2; eine automatische
  Regelpaketmigration wird nicht eingeführt.
- Öffentliche neutrale Fixtures prüfen die Verträge. Reale DSA-Daten und das
  Coverage-Manifest verbleiben im privaten Regel-Repository.

## Folgen

Die Regel-Engine kann alle Katalogidentitäten und Indexmetadaten vor einer
Auswertung strukturell prüfen. Alte Regelpakete werden nicht stillschweigend als
v2 behandelt. Historische Heldendateien bewahren weiterhin ihren ursprünglichen
Paketfingerabdruck.
