# 0088 Tiergestalt bei Zauberwahl und gemeinsamer Gastunterricht

Angenommen am 19. Dezember 2026 mit Regeldatenschema 70.

## Anlass

Wann eine Tierart benötigt wird, kann von der Wahl eines Startzaubers
abhängen. Zusätzlich können Lehrangebote verschiedener Repräsentationen
einer gemeinsamen Grenze unterliegen.

## Entscheidung

Die reguläre Lehre kann über `tiergestalt_wahlgruppe` genau die
Einfachwahl im Zauberpaket benennen, die die Tierform enthält.
Die bisherige Regel für einen festen Spruch oder einen zusätzlichen
Lehrzauber gilt weiter, wenn dieses Feld fehlt. Der Assistent verwirft
bei der Abwahl die zugehörige Tierart. Die Regelprüfung und der Druck
ermitteln die aktive Form aus den tatsächlich gewählten Sprüchen.

`fremdzauber_einzelwahl` enthält eine Teilmenge des Fremdunterrichts.
Sie muss mindestens zwei verschiedene, im Unterricht vorhandene
Formeln benennen. Höchstens eine davon darf zusätzlich aktiviert sein.
Der Assistent zeigt die verbleibenden Möglichkeiten. Die Regelprüfung
zählt die aktiven Zusatzformeln auch beim Laden eines Entwurfs.

## Folgen

Das Heldenformat bleibt bei 6. Der Reader unterstützt Version 7 bis 70.
Die [Abnahme des Kreises der Einfühlung](../plans/einfuehlung.md)
prüft beide Zauberalternativen, den Wechsel der Tiergestalt und den
gemeinsamen Grenzwert über zwei fremde Repräsentationen hinweg.
