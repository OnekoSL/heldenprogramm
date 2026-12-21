# 0094 Alternative Merkmalskenntnis

Angenommen am 20. Dezember 2026 mit Regeldatenschema 76.

## Anlass

[Belhanka](../plans/belhanka.md) hat einen gemeinsamen Lehrplan. Ein
genehmigter Tausch ändert genau eine enthaltene Merkmalskenntnis und
kostet einen festen Betrag an Start-AP. Die Wahl muss vor der Berechnung
der Steigerungsspalten wirksam sein.

## Entscheidung

- Eine automatische Merkmalskenntniswahl kann eine `alternative` mit
  Ziel, positivem Festpreis, Bedingung und Quellenbeleg enthalten.
  Der Reader verlangt genau zwei Optionen, eine eindeutige Zuordnung
  und eine ungekoppelte Wahl. Er weist doppelte feste Vergaben zurück.
- Der Assistent zeigt die Bedingung und den Aufpreis bei der Wahl.
  Die Regelprüfung verwendet nur die gewählte Kenntnis. Beim Tausch
  bucht sie den Festpreis einmal ohne Lernrabatt und fordert am
  Professionsschritt die Zustimmung der Spielleitung an.
- Die Auswahl, die Entscheidung und die AP-Buchung nutzen die vorhandenen
  Verträge. Die Heldendatei bleibt auf Version 6. Die Neuberechnung
  verwendet die aktuelle Auswahl.
- Ein geschlossenes Lehrangebot darf zusätzlich Formeln in explizit
  zugeordneten Fremdrepräsentationen führen. Die jeweilige Repräsentation
  gilt in der Vorschau, beim Aktivieren und beim Steigern. Seltene Formeln
  behalten ihre eigene Freigabe.
- Ab Schema 76 gilt ein allgemeiner Aufnahmeausschluss auch für frei
  benannte Ausprägungen desselben Merkmals. Die Optionsliste und die
  Regelprüfung verwenden dieselbe Zuordnung. Bereits gewählte Einträge
  bleiben zum Entfernen sichtbar.

## Nachweis

Die neutralen Vertragsfälle in `schemas/fixtures/regeldaten/v76` und die
Reader-Tests prüfen die Datenstruktur. Der private Nachweis
`regelwerk/qa/belhanka-freigabe.md` vergleicht beide Entscheidungen
für zwei Kulturen mit den erwarteten AP, Lernspalten und Druckdaten.
Schema 75 und ältere Arbeitspakete behalten die bisherigen Wahlregeln.
