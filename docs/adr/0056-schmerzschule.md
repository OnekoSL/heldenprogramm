# ADR 0056 – Abschluss nach der Flucht und Unterricht einer gildenlosen Schule

Akzeptiert am 13. Dezember 2026 für CORE-005, Schema 39 und Alpha.70.

## Ausgangslage

[ADR 0054](0054-historische-ausbildung.md) setzt eine zeitliche Obergrenze
für den Abschluss einer früheren Akademie. In Elburum konnten fortgeschrittene
Schüler ihren Abschluss nach Auflösung der Schule bei einem geflohenen
Lehrmeister machen. Außerdem bestimmen Lehrkanon und Gildenstatus, welche
Zauber der Unterricht zusätzlich zum Startpaket umfasst.

## Entscheidung

Das optionale Profil `historische_ausbildung.schmerzschule` unterscheidet
den Schulabschluss nach privatem Vorunterricht und den späteren Abschluss
beim Lehrmeister. Es beschreibt die Eröffnung, den Geltungsbereich eines
bereits vergebenen Nachteils, weitere Formeln, die Repräsentation des
Lehrkanons und Formeln mit Gildenpflicht. Das Regelpaket prüft die
Verweise. Die Wandelschule und dieses Profil schließen einander aus.

Die Figur speichert unter `ausbildungszeit.schmerzschule` den Abschlussweg,
gegebenenfalls den Lehrmeister und die Antworten zu Eröffnung, Haltung und
Gruppeneignung. Fehlende Antworten bleiben offen. In beiden Grenzjahren
zählt die Lage zum Ereignis. Ein späterer Spielbeginn ist für beide Wege
möglich. Für den Abschluss nach der Flucht gibt es kein belegtes letztes
Jahr. Die Person bestätigt mit der Wahl, dass die Ausbildung damals
bereits fast abgeschlossen war. Der Name dokumentiert den Lehrmeister.

Die Schule verlangt keine eigene Liste üblicher Kulturen. Die Kultur
muss den konkreten Zugang erlauben. Eine bedingte Kulturwahl mit Umfang
null entfällt für den jeweiligen Entwurf auch bei der Kostenprüfung.
Die ältere Auswertung bleibt für frühere Datenstände bestehen.

Angebot, Aktivierung und Prüfung gespeicherter Formeln verwenden dieselben
Kriterien. Eine verfügbare eigene Fassung hat Vorrang. Für eine nur im
fremden Kanon verfügbare Formel gelten die normalen Fremdkosten. Der
Ausschluss elementarer Herbeirufungen berücksichtigt beide Merkmale der
gewählten Fassung. Gildenpflichtige Formeln bleiben gesperrt.

## Folgen

Das Dateiformat bleibt bei Version 6. Alte Figuren erhalten keine
vorausgefüllten Antworten. Der Ausdruck zeigt Abschlussweg, Lehrmeister
und Gebiet nur für das passende Profil. Private Belege und Prüffälle
stehen in `qa/elburum.md`. [Anleitung und Grenzen](../plans/historische-magierschulen.md)
beschreiben den geprüften Umfang.
