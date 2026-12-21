# ADR 0079 – Vorurteile gegen bestimmte Gruppen

Akzeptiert am 19. Dezember 2026.

## Anlass

Die [Halle des Lebens zu Norburg](../plans/norburg.md) stuft Vorurteile
gegen zwei Gruppen als ungeeignet ein. Die Grundprofession empfiehlt
Vorurteile allgemein. Würde der Hinweis der Schule pauschal Vorrang
erhalten, müssten auch andere Gruppen genehmigt werden.

## Entscheidung

Schema 61 ergänzt `RegulaereLehre` um die optionale Liste
`vorurteilsgruppen`. Jede Gruppe hat einen Namen und weitere zulässige
Bezeichnungen aus dem Regelpaket. Diese Wörter müssen eindeutig sein.
Der Eintrag setzt einen zugehörigen Merkmalshinweis der Schule voraus.

Der Fachkern prüft die Gruppen jeder Eingabezeile nach Punktzahl und
Häufigkeit. Er vergleicht ganze Wörter unabhängig von Großschreibung.
Eine passende Zeile erfordert eine Bestätigung für die konkrete Eingabe.
Die Prüfung des vollen GP-Werts bei besonderer Häufigkeit bleibt erhalten.
Für andere Gruppen gilt die Empfehlung der Grundprofession. Der Assistent
zeigt an, auf welche Gruppen sich der Hinweis bezieht. Freie Umschreibungen
sind ohne Auslegung durch die Spielleitung nicht zuverlässig zuzuordnen.

Ein fester Kodex kann mit einer abschließenden Lehrliste und Unterricht
in einer fremden Repräsentation zusammen bestehen, ohne dass die Schule
eine zusätzliche Verpflichtung oder eine Aufnahmeordnung vergeben muss.
Der Kodex bleibt an den tatsächlich vergebenen Nachteil gebunden.

## Folgen

Das Format der Heldendatei bleibt bei 6. Die bisherigen Regelpakete
behalten ihre Einordnung. Die neuen Angaben gehören in den privaten
Katalog. Die Oberfläche berechnet selbst keine Zulassungen oder GP.
