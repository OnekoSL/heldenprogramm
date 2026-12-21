# 0092 Besitz, Verpflichtung und Lernkosten in Pflichtprofilen

Angenommen am 20. Dezember 2026 mit Regeldatenschema 74.

## Anlass

In [Al’Anfa](../plans/alanfa.md) stehen der Nachteil und die Kosten der
Ausbildung fest, sobald der Zweig gewählt ist. Die Figur bestimmt bei der
Aufnahme, wem sie verpflichtet ist. Ein Zweig vergünstigt zusätzlich ein
Ritual. Beide Zweige ändern die Besitzliste der Grundprofession. Für einige
einzeln benannte Formeln fallen höhere Lernkosten an.

## Entscheidung

- Eine Variante mit der Rolle `pflichtprofil` darf die Besitzliste der
  Grundprofession ersetzen, wenn sie zu einer verpflichtenden Einzelwahl
  ihrer direkten Schule gehört. Der Elternknoten darf keine eigene
  Ersetzung vorgeben. Paketprüfung und Berechnung verwenden dieselbe
  Auflösung zur Grundprofession. Der Schlüssel der Besitzwahl bleibt gleich.
- Die `verpflichtungswahl` konkretisiert genau einen Nachteil der
  gemeinsamen Schule. Sie kann mit einem eigenen verbilligten Ritual des
  Zweigs zusammen verwendet werden. Die bereits gespeicherte Aufnahmewahl
  hält den Empfänger fest.
- `erschwerte_zauber` bezeichnet einzelne zusätzliche Formeln. Das Feld
  setzt einen belegten Lernweg voraus. Die Liste darf weder leer sein
  noch doppelte Einträge, Startzauber oder Startalternativen enthalten.
  Sie eröffnet keinen Unterricht und erteilt keine Zustimmung.
  Der Lernzuschlag gilt einmal bei Aktivierung und Steigerung. Zuschläge
  für fremde Repräsentationen bleiben davon unabhängig.
- Der Assistent zeigt die betroffenen Namen über den Katalog an. Vorschau
  und tatsächliche AP-Buchung nutzen dieselbe Berechnung.

## Kompatibilität

Bestehende Pakete verwenden weiterhin die bisherigen Regeln. Der Leser
akzeptiert die Schemaversionen 7 bis 74. Die Heldendatei bleibt bei
Version 6. Die bisherigen Starter behalten ihre Paketversion.
