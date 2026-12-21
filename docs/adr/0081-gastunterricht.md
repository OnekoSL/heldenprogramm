# 0081 – Gastunterricht und schulische Hinweise

Angenommen am 19. Dezember 2026 für Regeldatenschema 63.

## Anlass

Eine Schule kann einzelne Formeln in ihrer eigenen Repräsentation
über Gäste zugänglich machen. Dafür ist eine Entscheidung der
Spielleitung nötig. Die übrigen Sprüche des jeweiligen Lehrers
sollen dadurch nicht im Angebot erscheinen. Auch ein Vor- oder
Nachteil kann an einer Schule einen besonderen Hintergrund haben.

## Entscheidung

- `RegulaereLehre.gastunterricht` enthält konkrete Formeln und den
  Anlass der Entscheidung. Die Validierung prüft Ziel, Repräsentation,
  Dubletten und Überschneidungen mit der regulären Lehre. Der Assistent
  ordnet die Zustimmung der jeweiligen Formel zu. Bei einer fremden
  Repräsentation gilt die bestehende Bedingung des Fremdunterrichts.
- Sind zwei Repräsentationen eines Spruchs unabhängig erlernbar, hat
  jede einen eigenen Katalogschlüssel. So bleiben Aktivierung, Wert,
  Steigerungen und Kosten auch nach einem Dateirundlauf getrennt.
- `merkmalszusatz` ordnet einer Merkmals-ID den schulischen Hinweis
  zu. Der Assistent gibt die Hinweise bei den passenden Wahlen aus.
  Die automatische Randgruppe erscheint mit Begründung im Dokument.
  Hinweise erzeugen keine zusätzliche Buchung.
- Die Mindestwerte für Runenkunde stammen aus den Bedingungen der
  Sonderfertigkeit. Der Assistent verwendet das vorhandene Formular
  für Talentsteigerungen. Aktive Erschaffungsgrenzen haben Vorrang.

## Folgen und Prüfung

Die neuen Felder sind optional und ab Schema 63 gültig. Ältere
Schemastände und Heldendateiformat 6 bleiben unverändert. Die generierten
Verträge enthalten die neuen Angaben. Der private Nachweis zu
[Olport](../plans/olport.md) prüft beide Fassungen, die Bedingungen
für Gastunterricht und den Rückweg zur ursprünglichen AP-Bilanz.
