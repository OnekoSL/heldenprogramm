# ADR 0061 – Gemeinsame Lehrregeln der Magierausbildung

Akzeptiert am 14. Dezember 2026 für CORE-005, Schema 44 und Alpha.75.

## Ausgangslage

Die Grundprofession verlangt eine konkrete Ausbildung. Die Schule nennt
den vollständigen Preis und die wirksamen Grundwerte. Ein zweiter Satz
von Boni aus der Grundprofession würde diese Werte doppelt zählen.
Mehrere private Lehrpläne führen den Ausbildungsvorteil als Ausnahme.
[ADR 0060](0060-ritualunterricht.md) ermöglichte die Steigerung der
Ritualkenntnis zunächst am Konzil.

## Entscheidung

Das optionale Feld `ProfessionsMagiepaket.akademielehre` verbindet die
Grundprofession mit dem Ausbildungsvorteil, den direkten Ausnahmen, den
Lerngruppen, den Grenzen je Zielwert und der Leiteigenschaft. Die
Paketprüfung weist unpassende Pflichtprofile, doppelte Ausnahmen,
unbekannte Verweise und widersprüchliche Vergaben zurück.

Die Regelengine wählt für Aktivierung und jeden einzelnen Lernschritt
die passende Spalte. Die Ausgangsspalte bleibt erhalten. Der Rabatt für
das Gedächtnis kann anschließend auf die einzelnen Stufen wirken. Die
Ritualkenntnis nutzt den tatsächlichen Startwert des vollständigen Pfads.
Schulspezifische Ritualangebote bleiben an ihren Lehrplan gebunden.

Bei gegenteiligen Hinweisen gilt die speziellste Aussage des gewählten
Professionspfads. Die Entscheidung der Spielleitung ist an die konkrete
Wahl und Ausbildung gebunden. Ein Regelverstoß kann über eine solche
Entscheidung nicht übergangen werden. Eigene Spezialisierungen verwenden
getrennte Einträge. Die Ausgabe berechnet die verbleibende Schuld aus der
Paketvergabe und der wirksamen Ablösung.

## Folgen und Prüfung

Die neue Lehrregel gilt ab Schema 44. Frühere Pakete und die Heldendatei
behalten ihr Format. Das private Regelpaket prüft die Unterprofile auf
ihre Schnittstelle zur Basis. Eine Freigabe der Grundprofession verändert
keinen Einzelstatus ihrer Nachfolger. Der private Nachweis steht in
`qa/standardmagier.md`. Der [Leitfaden](../plans/standardmagier.md)
beschreibt die Bedienung und die Grenzen der Prüfung.
