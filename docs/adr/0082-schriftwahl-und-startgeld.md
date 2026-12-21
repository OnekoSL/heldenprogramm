# 0082 · Passende Schrift und festes Startgeld

Angenommen am 19. Dezember 2026 für Regeldatenschema 64.

## Anlass

Das [Kolleg zu Riva](../plans/riva.md) koppelt die Wahl einer zusätzlichen
Sprache an eine passende Schrift. Außerdem enthält ein Gegenstand der
Grundausrüstung einen festen Geldbetrag. Bislang blieben die beiden
Ausbildungswahlen offen und das Geld erschien nur im Gegenstandsnamen.

## Entscheidung

Eine Fremdsprachenwahl kann mit `passende_schrift` eine zweite Wahlgruppe
und ihre belegten Schriftbindungen angeben. Der Reader prüft, dass die
Sprachen genau einmal abgedeckt sind und die angebotenen Schriften der
Vereinigung der belegten Schriften entsprechen. Die Oberfläche erhält
die Zuordnungen für den Wechsel im noch offenen Formular. Die Engine
wertet die Wahl mit dem Profil als Ursprung unabhängig aus. Damit gelten
dieselben Einschränkungen auch beim Neuberechnen gespeicherter Figuren.

Ein fester Gegenstand kann `paketgeld_silbertaler` tragen. Er hat keinen
Kaufpreis und scheidet als besonderer Besitz aus. Die Rechnung summiert
die Beiträge aus der vergebenen Grundausrüstung nach der Berechnung des
regulären Startgelds. Eine erneute Berechnung geht vom Paket aus und
addiert den Betrag nicht zum bereits berechneten Kontostand.

## Folgen

Beide Ergänzungen sind optional und setzen Schema 64 voraus. Die
Heldendatei bleibt bei Version 6. Sie enthält weiterhin die beiden
Wahlentscheidungen, die Ausrüstung und das berechnete Startgeld.
Die Paketdaten liefern die Zuordnung und den Betrag. Alte Pakete
bleiben ohne die Ergänzungen lesbar.
