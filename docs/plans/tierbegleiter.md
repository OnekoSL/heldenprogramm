# M7-Erweiterung: Tierbegleiter und Vertraute

Verbindlicher Folgeumfang zum angenommenen DOC-004-Plan vom 2026-10-21.
Der Nutzer hat DATA-006 am 2026-10-21 unabhängig von der technisch blockierten
nativen DOC-004-Druckabnahme freigegeben. Diese Abnahme bleibt offen.
M7 bleibt bis zur Begleiterverwaltung, den Begleiterdokumenten und QA-004 offen.

## Reihenfolge und Grenzen

| Aufgabe           | Ergebnis                                                   | Voraussetzungen                                                 |
| ----------------- | ---------------------------------------------------------- | --------------------------------------------------------------- |
| DATA-006          | Quelleninventar, Tier-, Ausbildungs- und Vertrautenkatalog | DOC-004; unabhängige Abnahme ausdrücklich freigegeben           |
| DOC-005 / DOC-006 | Gemeinsame Inventar-, Konten- und Fähigkeitszustände       | Bestehende Druckplanung; Begleiteranforderungen berücksichtigen |
| CORE-004          | Individuelle Begleiter und Rust-Auswertung                 | DATA-006, DOC-005/006                                           |
| UI-003            | Begleiter anlegen, bearbeiten und verwalten                | CORE-004                                                        |
| DOC-008           | Übersicht und eigenständige Begleiterbögen                 | UI-003, DOC-004                                                 |
| DOC-007 / QA-004  | Altbestandsabgleich und vollständige Dokumentabnahme       | Begleiterdaten und -bögen einschließen                          |

Gewöhnliche Reit-, Last-, Zug-, Jagd-, Haus- und Begleittiere sowie magische
Vertraute gehören zum Umfang. Allgemeine Monsterverwaltung, Zuchtsimulation
und automatische Kampf- oder Ritualausführung gehören nicht dazu.

## DATA-006: Quellen und Katalog

Primärquelle ist die vorhandene Zoo-Botanica Aventurica, dritte Auflage 2007.
Erfasst werden Abrichten, Loyalität, Ausbildung/Dressur, die beschriebenen
Begleittiere mit Rassen und Ausbildungsvarianten sowie die dafür benötigten
Bestiariums-, Tierkampf- und Regelverweise. Das übrige Bestiarium wird nicht
automatisch aufgenommen. WdZ2 ergänzt Vertrautenprofile, Generierung, Bindung
und Entwicklung. WdH3/WdS2 dienen ausdrücklich benötigten Schnittstellen.
Vertrautenrituale und Kenntnisse referenzieren den vorhandenen Ritualkatalog.
Andere Bindungsarten, insbesondere elfische Tierbegleiter, bleiben eigenständig.

Die inoffizielle Spielhilfe „Reitkunst und Rassepferde“, Regionalbände und
Abenteuer erweitern den verbindlichen Bestand nicht. Private Quellpfade und
Prüfsummen stehen im privaten Inventar; Regeltexte und Originale
gelangen nicht in das Code-Repository.

Das Inventar erfasst stabile IDs, Rassen, Varianten, Ausbildungsprofile,
Buch-/PDF-Seiten, Konflikte und begründete Ausschlüsse. Beschreibungen,
Tabellen und Register werden unabhängig verglichen. Die fehleranfällige
Zoo-Botanica-OCR benötigt einen zweiten Extraktionsweg und visuelle Tabellenprüfung.
Sollzahlen stammen aus diesem Abgleich. YAML bleibt Pflegeformat; nur belegte
offizielle Errata und einzeln genehmigte Quellenlücken sind zulässig.

Typisierte Profile unterscheiden feste Werte, Intervalle, Würfel, Formeln und
Meisterfestlegungen. Eigenschaften, Ressourcen, mehrere Angriffe, Schadenswürfel,
RS, Bewegungsarten, Loyalität, Trag-/Zugkraft, Fähigkeiten und Ausbildungsänderungen
erhalten getrennte Felder. Gangarten, Flug-/Bodenwerte, Ausdauerpunkte und
zeitbezogene Ausdauer werden nicht vermischt. Gewichtseinheiten werden aus der
Quelle belegt. Bereits eingerechnete Änderungen werden nicht erneut addiert;
optionale und Expertenregeln bleiben ausdrücklich markiert.

`pnpm rules:animals:coverage` prüft Inventar, Katalog, Varianten, Quellen,
Ausbildungszugänge, Referenzen und zugelassene Lücken. DATA-006 führt Schema v7
und Regelpaket `0.2.0-alpha.4` ein; historische Schemas bleiben eingefroren.

DATA-006 ist abgenommen: 413 Einträge und 45 Varianten, beide Gesamtchecks,
172 bestehende Fachfälle, zusätzliche Katalog-/Quellenprüfungen und neun
Windows-Szenarien sind bestanden. Einzeln zugelassene Quellenlücken bleiben
sichtbar. Die Abnahmenachweise stehen im privaten Regelwerk unter
`qa/data-006-acceptance.json`; Details zum Vertrag in
[ADR 0029](../adr/0029-tierkatalog-und-schema-v7.md).

## CORE-004: Individueller Zustand

Ein Held kann mehrere Begleiter mit stabilen Instanz-IDs, Katalogbezug, Namen,
Beschreibung, Bindungsart und ausdrücklich festgelegten Ausgangswerten besitzen.
Ausgangswerte, Ausbildung, spätere Steigerungen und begründete Anpassungen bleiben
getrennt. Maxima bestätigen keinen aktuellen Ressourcenstand. Mögliche Ausbildung
und verfügbare Fähigkeiten ersetzen keinen tatsächlichen Erwerb.

Auswahl- und Würfelwerte werden beim Anlegen eingegeben und gespeichert.
Auswertung und Druck würfeln nichts neu. Aktuelle Ressourcen bleiben bis zur
Eingabe unbekannt. Ausbildung erfasst Voraussetzungen, Fortschritt, Kosten und
belegte Auswirkungen; eingegebene Proben/Meisterentscheidungen ersetzen keine
Simulation verstrichener Ausbildungszeit.

Machtvolle Vertraute und andere Sonderfälle erlauben begründete Änderungen mit
sichtbarem Grundwert, Beitrag und Herkunft. Meisterfreigabe wird dokumentiert.
AP-Konten von Held und Vertrautem bleiben getrennt; Bindungskosten und bestätigte
Übertragungen werden genau einmal gebucht. Eigene Ritualkenntnis und tatsächlich
erlernte Vertrautenrituale gehören dem Tier als Ausführendem.

Ausrüstung und Last verwenden das gemeinsame Inventar aus DOC-005. Zuordnung,
Kosten und Gegenstände werden nicht doppelt erfasst. Rust prüft und berechnet
alle regelabhängigen Werte; das Frontend führt keine zweite Regelberechnung ein.

## UI-003 und DOC-008

Der Bereich Begleiter bietet Liste, Werte, Ausbildung, Zustand, Ausrüstung und
gegebenenfalls Vertrautenmagie. Profilwahl, individuelle Festlegung und Übernehmen
zeigen die Änderungen vor dem Speichern; freie Anpassungen benötigen Gründe.

Zum Heldenbogen kommt eine kompakte Übersicht. Einzelne Begleiterbögen lassen sich
auch ohne Heldenkernseiten ausgeben. A4-Hochformat, Fortsetzungen, Wertzustände,
Schreibflächen und optionale Kurzregeln folgen dem vorhandenen Drucksystem.
Reit-/Lasttiere erhalten Bewegungs-, Ausbildungs- und Lastfelder; Vertraute zusätzlich
eigene AP, Astralenergie, Ritualkenntnis und tatsächlich erlernte Rituale.

Die bisherigen 15 Tierfelder werden unabhängig gegen die Quellen geprüft und
erweitert. Pauschale Trag-/Zugkraft-Einheiten werden korrigiert. Offizielle Bögen
und tatsächliche JAR-Ausgaben werden erneut abgeglichen; nicht vorhandene
Bogentypen werden dokumentiert und durch belegte eigene Entwürfe ersetzt.
Begleiteränderungen machen eine bestehende Vorschau veraltet.

## Abnahme und Versionierung

Pflichtprofile: Reitpferd, Packtier, ausgebildeter Hund, Jagdvogel, gewöhnliches
Haustier, fliegender Vertrauter und machtvoller Vertrauter mit begründeter Anpassung.
Negativfälle: doppelte Modifikatoren, fehlende Ausgangswerte, unzulässige Ausbildung,
ungenügende AP, unbekannte Ressourcen und doppelte Inventarzuordnung.

Erforderlich sind Speicher-/Ladetests, deterministische Auswertung, unveränderliche
Druckprojektion, generierte Verträge sowie private Feld-/PDF-Textprüfungen und
Sichtprüfung sämtlicher verbindlicher Musterseiten. Beide Gesamtchecks, 172 Fachfälle,
die sieben bestehenden Windows-Szenarien und die neuen Ausgabe-/Begleiterfälle
müssen bestehen. QA-004 umfasst auch den physischen Begleiterbogen-Probedruck.

Individuelle Begleiter und Druckfelder führen ausdrücklich versionierte Verträge
und getestete Migrationen ein. Alte Dateien erhalten keine erfundenen Begleiter;
Paketbindungen bleiben erhalten. Node 24.19.x, pnpm 11.19.x, Rust 1.93.1 und
Typst 0.15.1 bleiben festgeschrieben. Öffentliche Fixtures bleiben regelneutral.
Historische DOC-001–003-Nachweise werden erhalten.
