# ADR 0042: Grundausrüstung mit Mengen und Wahlen

Status akzeptiert. Datum 2026-11-18.

Schema 18 ergänzt die Paketoperation `grundausruestung` einer Basisprofession.
Sie enthält feste Gegenstände mit Mengen und ausdrückliche Einzelwahlen aus
einem Gegenstandskatalog. Eine Wahl kann auf eine Einzelwahl aus den
bewaffneten Nahkampftalenten derselben Profession verweisen. Die
Gegenstandsoptionen decken deren Talente vollständig ab. Rust prüft die
Katalogarten, Mengen, eindeutige Wahl-IDs und das Ursprungsschema.

Das aktuelle Talentangebot bestimmt, welche Gegenstände zur Wahl stehen.
Die auswertende Engine prüft Herkunft, Anzahl und Zielart. Die festen
Gegenstände sind auch bei offenen Wahlen verfügbar. Änderungen melden
entfallene Gegenstandswahlen im bestehenden Verlustabgleich. Abgeleitete
Professionsvarianten erben die Basisvergabe einmal.

Der gezählte Bestand wird bei jeder Auswertung aus dem Paket erzeugt. Die
bestehende Heldendatei 6 enthält dafür eine Bestandsreferenz je Stück und
verwendet ihre üblichen `Paketwahl`-IDs. Wizard und Druck fassen zusammengehörige
Stücke zu einer Position zusammen. Die Ausrüstungsbestätigung erhält
vorhandene Käufe. Das Startkapital wird unabhängig vom Paketbestand berechnet.

Die private Quellen- und Fallmatrix dokumentiert die konkreten Gegenstände,
deren Mengen, die Auswahl und ihren fachlichen Umfang.
