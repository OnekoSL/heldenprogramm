# ADR 0029: Tierkatalog und Schema v7

- Datum: 2026-10-21
- Status: akzeptiert
- Umfang: DATA-006, Katalogverträge und Validierung

## Entscheidung

`rule-data` definiert fünf zusätzliche Katalogarten: `tier`, `tierausbildung`,
`tierfaehigkeit`, `vertrautenprofil` und `tierregel`. Sie werden in Paketmaps,
Referenzindex, Eintragszahlen, JSON-Schemas und TypeScript-Export aufgenommen.
Gemeinsame Regeln werden mit dem Laufzeitpaket ausgeliefert. Der öffentliche
Code und seine Fixtures bleiben regelneutral.

Schema v7 ist der aktive YAML-Vertrag. Die Snapshots v1–v6 bleiben unverändert.
Das private Paket erhält Version `0.2.0-alpha.4`; Paketformat v2, Heldendatei v4,
Druckvertrag v1, Layoutversion 1 und App-Version bleiben bestehen. Eine alte
Paketbindung wird weder migriert noch automatisch ersetzt.

## Fachliche Trennungen

Werte unterscheiden feste Zahlen, Intervalle, Würfel, beschriebene Formeln,
Meisterentscheidungen, fehlende Quellenangaben, nicht anwendbare Werte und
gemeinsam bestimmte Werte. Eine bekannte Null bleibt eine Zahl. Quellenlücken
besitzen einen JSON-Feldpfad und müssen im privaten Inventar einzeln zugelassen
sein. Es gibt keine Würfel- oder Formelausführung.

Angriffe und Paraden tragen ihren Kampfmodus; Bewegung ihren Typ und ihre
Gangart. Geteilte Magieresistenz, Zonenrüstung, Ausdauerpunkte und zeitbezogene
Ausdauer bleiben getrennt. Jeder Zahlenwert besitzt seine Einheit.

Ausbildungsänderungen benennen Ziel, Operation, Bezug und bereits enthaltene
Anteile. Eine ersetzte Ausbildung ist kein zusätzlicher Aufsatz. Zugang und
individuell erworbene Ausbildung werden nicht gleichgesetzt. Fähigkeiten
unterscheiden Befehle, Tricks, angeborene Merkmale und Kampfmanöver.

Gewöhnliche Tierprofile und Vertrautenprofile sind eigenständig. Startwerte
und Generierungsmaxima sind getrennte Datensätze. Bindungsart, Tradition und
Ausführender bleiben unterscheidbar; Kosten benennen Träger und Anlass.
Vorhandene Vertrautenrituale werden referenziert. Ein elfischer Tierbegleiter
erhält dadurch keine Vertrautenmagie.

## Quellen und Nachweis

Der private Quellenbestand wird aus Beschreibungen, Übersichten und Register
festgeschrieben. ZBA-Seiten werden zusätzlich aus gerenderten Bildern erneut
erkannt; dieselbe eingebettete OCR zweimal zu lesen genügt nicht. Aufgenommene
Wertetabellen und Fußnoten werden visuell kontrolliert. Quellenkonflikte und
einzeln zugelassene Lücken bleiben im Inventar erhalten.

`rules:animals:coverage` prüft Sollbestand, Varianten, Quellen, Referenzen,
Abhängigkeitszyklen, Ausbildungszugänge, Sichtnachweise, unabhängige Erwartungen,
benötigte Schnittstellen und Dokumentbedarf. Rust validiert das gebaute Paket
erneut. Öffentliche Negativfälle prüfen insbesondere Einheiten, unbekannte
Werte, Start-/Maximalwerte, Mehrfachangriffe und ersetzende Ausbildungen.

## Folgen und Grenzen

DATA-006 erzeugt keine individuellen Begleiter, Kontobuchungen oder Lernstände.
Die bisherigen Tierfelder und zusätzlicher Datenbedarf werden CORE-004 und
DOC-008 zugeordnet; Inventar und Konten verwenden später DOC-005/006.
Der Nutzer hat DATA-006 unabhängig von der offenen nativen DOC-004-Druckabnahme
freigegeben. Diese Abnahme sowie M7 und QA-004 bleiben offen.
