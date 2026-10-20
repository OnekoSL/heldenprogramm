# ADR 0024: Vollständiger Ritualkatalog

- Status: akzeptiert
- Datum: 2026-10-20

## Entscheidung

DATA-005D erfasst die Ritualzauberei aus Wege der Zauberei, zweite überarbeitete
Auflage 2011, und die Zeichenmagie aus Wege der Alchimie, zweite überarbeitete
Auflage 2012. Dazu gehören Traditions- und Objektrituale, Flüche, Vertrautenmagie,
Elfenlieder, Tänze, magische Schamanenrituale, Arkanoglyphen, Zusatzzeichen,
Bann- und Schutzkreise und Runen. Erwerbs- und Startregeln werden gezielt durch
WdH3 ergänzt; karmale Hochschamanen verwenden die bestehende Liturgieschnittstelle.
Regionale Erweiterungen, Rezepturen und allgemeine Artefaktherstellung liegen
außerhalb dieser Vollständigkeitsgrenze.

Anwendbare offizielle Errata haben Vorrang. Bereits eingearbeitete Korrekturen
werden nicht doppelt angewandt. WdA2 konkretisiert die Zeichenmagie. Unterschiede
zwischen Beschreibungen, Register und Übersichten bleiben im Quelleninventar
dokumentiert; vollständige Beschreibungen sind maßgeblich.

Schema v6 erweitert den Ritualvertrag und die Ritualkenntnisse. Historische
Schemas v1 bis v5 bleiben eingefroren. Rust erzeugt JSON-Schemas und
TypeScript-Verträge; der private Snapshot wird bytegleich übernommen und durch
Prüfsummen abgesichert. Das Regelpaket erhält `0.2.0-alpha.3`; Paketformat v2,
Heldendateiformat v4 und App-Version bleiben unverändert.

## Fachliche Trennungen

Erwerb, Erschaffung, Bindung, Anwendung, Aktivierung und Reaktivierung besitzen
eigene Werte. Permanente Kostenanteile sind in den Gesamtkosten enthalten.
Ritualkenntnis, Talent- und Eigenschaftsproben sowie kombinierte und alternative
Proben bleiben unterscheidbar. Feste Werte, Intervalle und Einheiten sind
typisiert; komplexe Formeln und Sonderfälle sind quellenbelegte Kurzregeln ohne
Ausführungslogik. Nicht anwendbare, durch gemeinsame Regeln bestimmte und
ungeklärte Angaben sind unterschiedliche Zustände.

Tradition, Repräsentation, Kenntnis und ausführendes Wesen bleiben getrennt.
Mehrere Traditionen können Zugang zu demselben Ritual haben. Ritualkenntnisse
erhalten eine feste oder ausdrücklich ritualabhängige Probe. Schamanische
Kenntnisse werden als vier getrennte Fertigkeiten je Tradition geführt;
karmale Nutzung erzeugt keine zweite Kopie derselben Kenntnis.

Startpakete unterstützen mehrere Kenntnisse sowie feste, wählbare, bedingte
und verbilligte Ritualvergaben. Ihre Prüfung ist von den Voraussetzungen des
späteren Lernens getrennt. Bestehende Kenntnisvergaben werden ohne doppelte
Anrechnung des Grundwerts übernommen. Eine individuelle Ritual- oder
Ritualgegenstandsverwaltung wird damit nicht eingeführt.

Zusatzzeichen besitzen eigenständige Identitäten. Varianten erhalten stabile
IDs, Erwerbsart und benannte Änderungen. Objektkapazität, Belegung,
Voraussetzungen, Ausschlüsse und Kombinationsregeln sind Katalogdaten.
Vertrautengenerierung, automatisches Wirken und Druck bleiben eigene Aufgaben.

Ein Ritualinstrument ohne belegbaren allgemeinen Kaufpreis besitzt ausdrücklich
`preis_silbertaler: null`. Vorhandene Preise bleiben erhalten; `null` bedeutet
keinen kostenlosen Gegenstand. Eine nur qualitativ belegte Verbreitung von
Zugangssonderfertigkeiten wird als Sonderregel geführt. Benötigt eine spätere
Berechnung dafür einen Zahlenwert, meldet sie die fehlende numerische Grundlage.

## Datenqualität und Kompatibilität

Das Quelleninventar wird unabhängig von der YAML-Erzeugung erfasst und mit
Registern und Übersichtstabellen verglichen. Ein weiterer Extraktionspfad und
visuelle Stichproben ergänzen die Prüfung. Sollzahlen stammen aus diesem
Quellenabgleich. Kataloginterne Referenzen müssen aufgelöst sein; offene Ziele
anderer Kataloge und Quellenlücken benötigen jeweils eine begründete Freigabe.

Die unbelegten bisherigen Ritual- und Kenntnisplatzhalter scheiden mit
dokumentierter Alt-ID aus. Gleichnamige Einträge anderer Katalogarten behalten
ihre Identität. Bestehende Heldendateien werden weder auf andere IDs noch auf
das neue Regelpaket umgebunden; die Paketabweichungsprüfung bleibt wirksam.

Das Ritual-Coverage-Gate ergänzt Schema-, Quellen-, Fach- und Laufzeitprüfungen.
Private Quellen und Texte bleiben im Regelwerk-Repository. Der spätere
Ritualbogen verwendet diese Datenbasis im Arbeitspaket DOC-006.
