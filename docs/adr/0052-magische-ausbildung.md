# 0052 – Magische Ausbildung und Erwerbsbelege

Am 13. Dezember 2026 angenommen.

## Anlass

Ein Rabattangebot kann schon vor dem Erwerb vorliegen. Eine gekaufte
Sonderfertigkeit kann ruhen, bis eine Vorstufe oder ein Zauberwert reicht.
Für einzelne Ausbildungen muss darüber hinaus der Unterricht oder eine
bestimmte Lernzeit belegt sein. Ein gespeicherter Einsatzstatus genügt
als Nachweis für keinen dieser Fälle.

## Entscheidung

Schema 35 erweitert einen magischen SF-Eintrag um das optionale Feld
`magische_ausbildung`. Der Hinweis beschreibt die Voraussetzungen für den
Assistenten. Die Art steuert die zusätzliche Prüfung oder Wirkung. Ein
Elementpaar besteht aus zwei gegensätzlichen Einzelmerkmalen. Eine
zweite Repräsentation verweist auf einen konkreten Katalogeintrag.
Die Paketprüfung prüft Ursprung, Zuordnung und verschachtelte Zauberverweise.
Die neuen Angaben setzen Schema 35 für Paket und SF-Ursprung voraus.

Der Ausdruck `zauberwert` liest den Wert des aktiven Spruchs aus Startwert
und gültiger Steigerungsfolge. Fehlt der Spruch, trägt er null bei. So kann
eine alternative Bedingung über einen anderen Zauber erfüllt werden. Der
Fachkern ermittelt zuerst die Werte, dann den Einsatz der Sonderfertigkeiten
und zuletzt die Lernspalten und AP-Kosten. Das vermeidet doppelte Buchungen.
Die erste Prüfung der Kenntnisse erfolgt ohne Aura. Erst eine wirksam
belegte Aura erlaubt die Gegenkenntnis für das betroffene Paar.

## Folgen

Die Heldendatei bleibt bei Version 6, das Paketformat bei 2. Der Assistent
übermittelt die Lernbelege mit den Käufen. Ein erforderlicher Nachweis
nutzt den vorhandenen `Sonderfertigkeitslernbeleg`. Die Anerkennung und
die Begründung betreffen die im Hinweis genannten Umstände. Das Programm
kann den Inhalt der Begründung fachlich nicht verifizieren.

Eine ungültige Ausbildung mit zwingenden Erwerbsvoraussetzungen bleibt zur
Korrektur sichtbar. Sie verleiht keine Wirkung und belastet kein Konto.
Bei einem erlaubten ruhenden Kauf bleibt der Preis gebucht. Änderungen an
der Ausbildung, an Werten und Käufen lösen eine erneute Berechnung aus.
Der normale Starter und ältere Schemaexporte bleiben unverändert.
