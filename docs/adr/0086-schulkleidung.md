# 0086 Schulkleidung unabhängig von Aufnahmebedingungen

Angenommen am 19. Dezember 2026 mit Regeldatenschema 68.

## Anlass

Das bisherige Modell koppelte den Austausch der Reisekleidung an
besondere Aufnahmebedingungen. Eine Schule kann ein festes Reisegewand
vorschreiben, ohne eine bestimmte Religion zu verlangen.

## Entscheidung

Die reguläre Lehre kann ab Schema 68 ein Feld `schulkleidung` mit
zwei Ausrüstungsreferenzen enthalten. Die erste bezeichnet die Kleidung
im Grundpaket, die zweite das Reisegewand. Beim Zusammenstellen der
Ausrüstung wird die vorhandene Position ersetzt. Die Prüfung verwirft
gleiche Referenzen, einen fehlenden Ausgangsgegenstand und die gemeinsame
Angabe mit `aufnahme`. Bestehende Regeln in `aufnahme` bleiben wirksam.

## Folgen

Das Heldenformat bleibt bei 6. Der Reader unterstützt die Regeldatenversionen
7 bis 68. Die bisherigen Versionen schließen das zusätzliche Feld aus.
Die [Einzelprüfung von Vinsalt](../plans/vinsalt.md) kontrolliert den
einmaligen Austausch, die Gegenproben mit ungültigen Referenzen und den
Rundlauf durch Speicherung und Druck.
