# 0050 – Sprachprofile und Lehrsprachen

Am 13. Dezember 2026 angenommen.

## Anlass

Bei der Erstellung bestimmen Kultur und Variante, welche Sprachen als Mutter-
und Zweitsprache gelten. Einige Kulturen lassen eine Wahl zu. Ausbildungsprofile
können feste oder wählbare Lehrsprachen vorgeben und der jeweils anderen
Sprache einen eigenen Bonus gewähren. Eine einfache Talentwahl speichert den
Wert, lässt aber die Rolle der gewählten Sprache offen.

## Entscheidung

Schema 33 ergänzt `sprachprofil` bei Kulturen und Kulturvarianten sowie
`lehrsprachen` bei Professionen und Professionsvarianten. Jede Angabe benötigt
mindestens Schema 33 sowohl im Paket als auch im Referenzindex ihres Ursprungs.

Ein Kultursprachprofil enthält die Muttersprache, gegebenenfalls eine Zweitsprache
und weitere Sprachwahlen mit positivem festem Wert. Für die ersten beiden Rollen
ist jeweils eine feste Sprache oder eine Einzelwahl möglich. Eine Grundkultur mit
Sprachprofil hat keine parallelen `sprachwerte`. Bei einer aktiven Variante
ersetzt deren Profil die gesamte Rollenvergabe der Grundkultur. Nur die Variante
kann zusätzlich über `entfallende_talentwahlen` eindeutige Sprachwahlgruppen
und über `entfallende_talentwerte` feste Sprachvergaben der Grundkultur streichen.
Die erste Liste nennt Gruppen-IDs, die zweite Sprachtalent-IDs. Derselbe
Wahlblock darf nicht zugleich entfallen und gemäß [ADR 0049](0049-kulturwahl-ersetzungen.md)
ersetzt werden.

Mehrere Rollen dürfen dieselbe Sprache anbieten. Für jede Rolle muss sich
eine andere Sprache finden lassen. Der Validator prüft die Machbarkeit
dieser Zuordnung, ohne eine Spielerentscheidung vorwegzunehmen. In einer
Gruppe darf jede Sprache nur einmal vorkommen.

Eine Profession oder Variante kann bis zu zwei Lehrsprachen angeben. Jede
ist entweder fest oder eine Wahl aus mindestens zwei Sprachen. Die Optionen
und festen Sprachen desselben Eintrags müssen disjunkt sein. Nur bei einer
Auswahl aus genau zwei Optionen darf `bonus_andere` der nicht gewählten
Sprache einen positiven ganzzahligen Bonus zuweisen.

Alle Referenzen müssen auf vorhandene Sprachtalente zeigen. Die Gruppen-ID
ist je Ursprung eindeutig. Jede Gruppe verlangt genau eine Entscheidung
ohne Punktbudget, zusätzliche Ausschlüsse oder vorherige Aktivierung.
Der Wert einer Mutter-, Zweit- oder Lehrsprachenwahl ist die Ganzzahl null.
Die Engine wertet die Rolle aus und entscheidet über den wirksamen Wert.

## Folgen und Prüfung

Die neuen Felder sind optional. Die Reader für Schema 7 bis 32 lesen
bestehende Pakete weiterhin. Leere Listen und fehlende Profile erzeugen beim
Serialisieren keine zusätzlichen Felder. Historische Schemaausgaben bleiben
erhalten. Wahlentscheidungen verwenden weiterhin Ursprung und Gruppen-ID.

Neutrale [Regeldatentests](../../crates/rule-data/src/sprachprofile_tests.rs)
prüfen unter anderem die Schemaversionen, fehlende und doppelte Ziele,
unzulässige Bonuskombinationen, Gruppen-ID-Konflikte, überlappende
Sprachangebote und die Grenzen von Ersetzungen.
