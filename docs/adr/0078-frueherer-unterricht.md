# ADR 0078 – Früherer Unterricht und weitere Fremdsprache

Akzeptiert am 18. Dezember 2026.

## Anlass

An der [Schule zu Neersand](../plans/neersand.md) hat ein Lehrer früher
zusätzliche Formeln und teils andere Repräsentationen vermittelt. Die
Schule besteht fort. Die [Erweiterung ab einem Stichtag](0077-lehrplan.md)
bildet den Wegfall und den Wechsel der Repräsentation nicht ab.

## Entscheidung

Regeldatenschema 60 ergänzt in `RegulaereLehre` zwei optionale Angaben.

- `frueherer_unterricht` enthält den ersten zulässigen Jahrgang, den
  letzten Jahrgang des früheren Angebots, eine Repräsentation und eine
  eindeutige Liste von Formeln. Beide Grenzen sind eingeschlossen. Ohne
  Abschlussjahr oder nach dem letzten Jahr gilt der heutige Unterricht.
  Die Repräsentation eines festen Startzaubers darf sich ändern. Der
  Wert bleibt erhalten und der Zauber erscheint nur einmal.
- `fremdsprachenwahl` verweist auf eine vorhandene Pflichtwahl mit
  genau einer Sprache und enthält die erforderlichen Nachweise für
  einzelne Sprachen. Eine Zustimmung ist an die konkrete Sprache
  gebunden. Die bisherige Prüfung der Muttersprache an Bord
  gilt auch hier. Im Schulprofil stehen nur die zusätzlich erlaubten
  Sprachen. Die Schulsprachen und Quellen bleiben im privaten Regelpaket.

## Folgen

Das bestehende Abschlussjahr in Heldendatei 6 reicht aus. Die Auswahl
setzt weder Spielbeginn noch Alter. Vorschau, Berechnung und Ausgabe
verwenden dieselbe Wahl. Das frühere Angebot darf keine Freigabe, Sperre
oder Pflicht zum Selbststudium umgehen. Ein Wechsel darf keine bezahlten
Steigerungen auf eine andere Repräsentation übertragen. Ältere
Regelpakete und die bisherige Lehrplanerweiterung bleiben lesbar.
