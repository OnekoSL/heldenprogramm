# ADR 0072 – Bordunterricht und erster Abschlussjahrgang

Akzeptiert am 16. Dezember 2026 für CORE-005

## Ausgangslage

Die [Sulman Al-Nassori](../plans/sulman.md) bildet Schüler der
[Drachenei-Akademie](../plans/khunchom.md) aus. Sie hat einen belegten ersten
Abschlussjahrgang, eine eigene Fremdsprachenwahl und fünf zusätzliche
Formeln. Der Unterricht an Land und der Unterricht an Bord haben
unterschiedliche Voraussetzungen und Kostenbestandteile. Bisher waren
Jahresangaben bei [regulärer Lehre](0069-regulaere-lehre.md) nicht vorgesehen.

## Entscheidung

Schema 54 erweitert `RegulaereLehre` um die optionale Angabe `bordunterricht`.
Das Regelpaket benennt eine Pflichtwahl für die Fremdsprache, Bedingungen
für einzelne Sprachen und die zusätzlichen Zauber. Der Reader prüft, dass
die Wahl zur Schule gehört und dass die Zusatzformeln eindeutig und vom
übrigen Angebot getrennt sind. Ein erster Abschlussjahrgang ist erforderlich.
Der Zeitraum bleibt nach oben offen.

Der Assistent verwendet das vorhandene Abschlussjahr und den Abenteuerbeginn.
Der Fachkern prüft die Untergrenze und berücksichtigt die verstrichenen Jahre
beim Alter. Der Bordweg enthält keine Abfrage zu einer Schließung.
Die Sprache wird über die bestehende Paketwahl gespeichert. Die Berechnung
und die Formularoptionen verwenden dieselbe Auswahl ohne Muttersprache.
Der Pfad einer Freigabe enthält die Sprache, damit sich die Entscheidung
der Spielleitung nicht auf eine andere Sprache übertragen lässt.

Die bisherige Liste regulärer Zusatzformeln und die Bordformeln bilden
zusammen das Lehrangebot. Eine zweite Bordformel löst einen Zeithinweis
aus. Die Zeitangabe im Regelwerk begründet keine feste Höchstzahl.
Die [Lernerschwernis](0071-lernerschwernis.md) der Landakademie bleibt
an deren Profil gebunden. Die Schule liefert die Nettoänderungen der
Energiewerte. Die Schale wird wie bei der Landakademie einmal vergeben.

## Folgen

Das Heldenformat bleibt bei Version 6. Der Reader versteht weiter Schema 7
bis 53. Die bisherigen regulären Ausbildungen benötigen keine Jahresangaben.
Der Desktop zeigt das erste Abschlussjahr, die Verpflichtungen und eine
eigene Gruppe für die Formeln des Schiffs. Die Prüfung umfasst beide
Sprachfolgen in Aranien, die Jahresgrenzen, ungültige Paketverweise und
die Wiederöffnung der sechs Beispiele. Der private Nachweis liegt in
`regelwerk/qa/sulman-freigabe.md`.
