# 0085 · Zwei Fremdsprachen und Gastunterricht

Angenommen am 19. Dezember 2026 für Regeldatenschema 67.

## Anlass

In [Thorwal](../plans/thorwal.md) verteilt die Ausbildung zwei verschiedene
Zuschläge auf zwei Sprachen aus derselben Liste. Der Kulturentscheid
bestimmt, welche Sprachen zulässig sind. Daneben treffen eine begrenzte
Lehrliste, einzelne Vorbehalte, Gäste und ein verbilligtes Ritual zusammen.

## Entscheidung

`Fremdsprachenwahl.zweite_fremdsprache` verweist optional auf eine zweite
Einzelwahl mit demselben Angebot. Beide Gruppen schließen sich für die
jeweils gewählte Sprache gegenseitig aus und behalten ihren eigenen Wert.
Der Paketleser prüft beide Verweise, dieselben Optionen und die Ausschlüsse.
Die Kombination mit einer gekoppelten Schrift oder sprachabhängigen
Sonderbedingungen bleibt ausgeschlossen.

Die Regelberechnung ermittelt Mutter- und Zweitsprache aus der aktuellen
Kulturwahl. Beide Gruppen verwenden diesen Filter. Der Assistent zeigt
die Zuschläge an und sperrt die schon gewählte Sprache direkt im anderen
Feld. Beim Einlesen und Neuberechnen prüft die Regelberechnung die
gespeicherten Auswahlen unabhängig vom Formular.

Eine geschlossene Lehrliste darf Einzelentscheidungen mit Gastunterricht
und Ritualunterricht verbinden. Bei Unterricht in fremder Repräsentation
braucht in dieser Kombination jede Gruppe eine Bedingung. Die Listen
bleiben getrennt und Selbststudium öffnet keine weiteren Formeln.
Der Erwerb des einzelnen Objektrituals
verwendet den bestehenden Kaufweg für Sonderfertigkeiten.

## Folgen

Das Heldenformat bleibt bei 6. Der Reader unterstützt Regeldaten von
Version 7 bis 67. Einfache Sprachwahlen und ihre bisherigen Schriftregeln
bleiben unverändert. Die Abnahme prüft die Kulturrollen, sämtliche
Sprachpaare in zwei Kulturen, beide Startformeln und die Rücknahme von
Entscheidungen für Gastunterricht.
