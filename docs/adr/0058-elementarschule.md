# ADR 0058 – Unterricht nach dem Umsturz und Selbststudium in Rashdul

Akzeptiert am 13. Dezember 2026 für CORE-005, Schema 41 und Alpha.72.

## Ausgangslage

Der in [ADR 0057](0057-gemeinsame-lehre.md) modellierte Unterricht endete
mit der Auflösung des dämonischen Zweigs. Die elementare Ausbildung
besteht fort. Ihr belegter Lehrplan enthält eine Formel, die erst nach
dem Umsturz gelehrt wurde. Ein späterer Spielbeginn allein belegt daher
keine Ausbildung nach diesem Ereignis.

## Entscheidung

Die optionale Regel `elementarschule` am Endprofil bezeichnet den Beginn
des belegten Unterrichts. Die Jahresgrenze nutzt die bestehende Zeitangabe.
Im Ereignisjahr muss der Abschluss ausdrücklich danach liegen. Ein früherer
Lehrplan bleibt unbelegt. Der Assistent fragt nach dem Umsturz. Ein Wechsel
zwischen den Zweigen erfordert eine neue Zuordnung der Ausbildungszeit.

Schulformeln ergänzen die allgemeinen Zugänge. Eine seltene Formel kann
zusätzlich die Zustimmung der Spielleitung erfordern. Der Regelkern prüft
getrennt, ob mindestens eines ihrer Merkmale Selbststudium auslöst.
Er addiert einmal eine Lernspalte zu den übrigen Modifikatoren und begrenzt
erst anschließend die effektive Spalte. Die Kosten einer Aktivierung und
jeder weiteren Steigerung folgen derselben Berechnung.

Für Pentagramma gilt die im privaten Quellenabgleich erläuterte Auslegung.
Die feste Vergabe bleibt unverändert. Bei weiteren Steigerungen gleichen
sich Hauszauberrabatt und Selbststudium aus.

## Folgen

Der Start-AP-Schritt akzeptiert je Formel den erwarteten und den gewählten
Wert. Aus dem gewählten Ziel erzeugt der Assistent einzelne, zuordenbare
Steigerungen. Die Berechnung ermittelt Preise und Höchstwerte. Die Rückkehr
zum Startwert nimmt diese Steigerungen zurück. Zum Entfernen einer
Aktivierung dient die Auswahl unter Profession. Fremde Buchungen bleiben
geschützt. Bei der Neuberechnung gelten die Lernspalten des aktiven Profils.

Die gespeicherten Heldendaten verwenden die bisherigen Felder. Der Bogen
zeigt Selbststudium und die beiden Adressaten des Nachteils in der
vorgesehenen Reihenfolge. Ältere Pakete behalten ihre eigenen Lehrpläne.
