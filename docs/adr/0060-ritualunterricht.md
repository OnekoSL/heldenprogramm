# ADR 0060 – Ritualunterricht und freiwillige Merkmale am Konzil

Akzeptiert am 14. Dezember 2026 für CORE-005, Schema 43 und Alpha.74.

## Ausgangslage

[ADR 0059](0059-konzilslehre.md) führt die gemeinsamen Lehrbedingungen
des Konzils ein. Eine Ritualverbilligung allein sagt noch nichts über
Erwerb oder Verwendbarkeit aus. Bei den Merkmalen müssen Zustimmung,
Punkte und Lernfolgen einzeln nachvollziehbar sein.

## Entscheidung

- Das Elternprofil verknüpft Ritual, Fertigkeit, Leiteigenschaft und
  Sonderfertigkeit. Der Paketprüfer gleicht Voraussetzungen und AP-Preis
  mit dem Ritual ab. Der Zweig vergibt die Verbilligung über die vorhandene
  Kaufregel. Der Wizard berechnet keinen eigenen Preis.
- Ein erworbener Stabzauber ruht bis zur fachlichen Schwelle. Der Kauf
  erscheint als Sonderfertigkeit. Der Ausdruck zeigt das verbrauchte
  Angebot danach nicht erneut an. Es gibt keine automatische Bindung
  an ein Ritualobjekt.
- Die Steigerung verwendet den gespeicherten Ausgangswert und ein
  geprüftes Ziel. Der Fachkern rekonstruiert den Preis aus der Tabelle.
  Eine Rücknahme löscht ausschließlich die vom Assistenten angelegte
  Steigerung. Individuelle Verläufe bleiben geschützt.
- Das Schulprofil liefert Empfehlung und Ausnahmen. Eine Entscheidung
  bindet die Spielleitung an Wahl, Ausprägung und Ausbildungsweg.
  Punktnachteile nutzen ihre vorhandenen Felder. Für eine Spezialisierung
  bleiben die vom Spieler angegebenen Details erhalten.
- Der Effekt `spruchmerkmal` ergänzt die Lernspalte pro Kategorie
  und berücksichtigt die Merkmale der verwendeten Repräsentation.
  Die Hexalogieregel verwendet dieselbe Spalte wie die Buchung.
  Bestehende Paketwerte bleiben erhalten.

## Folgen und Prüfung

Schema 42 bleibt unverändert. Neuere Eingaben sind durch die Prüfung
des aktiven Pakets und seines Lehrplans begrenzt. Die vorhandenen
Heldendateien benötigen keine neue Dateiversion. Der Fachnachweis in
`qa/konzilslehre.md` prüft die sechs Zweige, Grenzwerte, Rücknahme,
Wechsel, Dateirundlauf und Ausgabe. Die [Anleitung](../plans/drakonia.md)
führt durch den kombinierten Fall.
