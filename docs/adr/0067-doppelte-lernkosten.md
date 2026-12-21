# ADR 0067 – Doppelte Lernkosten durch einen magischen Nachteil

Akzeptiert am 15. Dezember 2026

## Anlass

Ein freiwilliger magischer Nachteil verteuert das Erlernen bestimmter
Sonderfertigkeiten. Schulrabatte und persönliche Vergünstigungen gelten
weiter. Verdoppelt man den bereits gerundeten Endpreis, kann ein AP
zu viel berechnet werden.

## Entscheidung

Schema v50 ergänzt die Merkmalswirkung `doppelte-lernkosten`. Ein binärer
magischer Nachteil benennt die betroffenen magischen Sonderfertigkeiten.
Die Paketprüfung verlangt eindeutige, aufgelöste Ziele und eine Zuordnung
zu mindestens einem Magiestatus. Der Assistent bietet den Nachteil bei
passendem Status an. Eine vorhandene Wahl bleibt entfernbar.

Die Regelberechnung prüft den gültigen Nachteil und die Zielreferenz.
Sie verdoppelt den Preis vor der abschließenden Rundung. Der Listenpreis
bleibt sichtbar. Dieselbe Rechnung liefert die Preise für Vorschau,
AP- und GP-Kauf. Eine bereits enthaltene Fertigkeit bleibt kostenfrei.
Ein Ausschluss anderer Käufe wird über deren Voraussetzungen geprüft.

## Folgen

Das Dateiformat der Helden bleibt unverändert. Ältere Regelpakete ohne die
Wirkung behalten ihre Preisberechnung. Nach einer Abwahl berechnet die
Anwendung Kosten und Konten aus der aktuellen Auswahl erneut. Auswirkungen
auf Ruhephasen und Proben im Spiel stehen in der Regelbeschreibung.
Die [Einzelabnahme](../plans/historische-magierschulen.md#elementarer-zweig-nach-dem-umsturz)
prüft Erwerb, Ausschluss, Abwahl, Wiederöffnung und Ausgabe.
