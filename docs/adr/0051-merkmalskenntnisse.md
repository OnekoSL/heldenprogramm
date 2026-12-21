# 0051 – Merkmalskenntnisse und gekoppelte Ausbildungswahlen

Am 13. Dezember 2026 angenommen.

## Anlass

Eine Ausbildung kann eine Merkmalskenntnis enthalten und eine weitere
verbilligt anbieten. Beide können aus derselben Liste stammen. Die Entscheidung
über den Rabatt und der mögliche Kauf müssen bei einer Neuberechnung getrennt
nachvollziehbar bleiben. Für die spätere Lernspalte muss zudem erkennbar sein,
welches Zaubermerkmal die Kenntnis betrifft.

## Entscheidung

Schema 34 ergänzt an einer magischen Sonderfertigkeit das optionale Feld
`merkmalskenntnis` mit einem `Zaubermerkmal`. Eine Sonderfertigkeit bezeichnet
genau ein Merkmal, gegebenenfalls eingeschränkt auf einen einzelnen elementaren
oder dämonischen Aspekt. Bei einem Gesamtmerkmal ist `aspekt` null. Jede
Kombination ist im Katalog eindeutig. Eine solche Sonderfertigkeit hat keine
eigenen Varianten, freie Ausprägung oder Staffel für wiederholten Erwerb.
Die Kosten und Voraussetzungen stehen an der jeweiligen Sonderfertigkeit.
Der Fachkern prüft zusätzlich die Reihenfolge der Erwerbe und die bereits
vorhandenen Kenntnisse.

Feste Vergaben nutzen weiterhin die Operation `referenz-hinzufuegen`.
Professionen und Professionsvarianten können über `merkmalskenntniswahlen`
einzelne Entscheidungen mit der Vergabeart `automatisch` oder `verbilligt`
verlangen. Jede Gruppe verlangt genau eine Entscheidung aus mindestens zwei
verschiedenen, aufgelösten Kenntnissen. Der Wert je Wahl beträgt null.
Die Gruppen-ID muss innerhalb des Eintrags eindeutig sein.

Über `ausschluss_wahlgruppen` können sich zwei Gruppen desselben Eintrags
wechselseitig ausschließen. In diesem Fall darf die zweite Wahl weder dieselbe
Kenntnis noch einen anderen Einzelaspekt derselben Merkmalart enthalten.
Die Paketprüfung prüft die Verweise und die Vereinbarkeit jedes gekoppelten
Paars. Der Fachkern gleicht die konkreten Entscheidungen ab.

## Folgen

Das Paket und der Ursprung eines Eintrags mit neuen Feldern benötigen
mindestens Schema 34. Fehlende Felder bedeuten keine Kenntniszuordnung und
keine zusätzlichen Entscheidungen. Pakete aus den Schemata 7 bis 33 bleiben
lesbar. Der Export liegt unter `schemas/regeldaten/v34`.

Der Assistent zeigt geeignete Rabattangebote der aktuellen Ausbildung mit dem
berechneten Preis in GP und Start-AP. Erst die ausdrückliche Wahl einer
Zahlungsart erzeugt einen separaten Kauf. Bei einem Kauf mit Start-AP wird
ein fehlendes Konto vor der Berechnung angelegt. Die Instanz-ID des Kaufs
verweist auf den Rabattposten. Entfällt dieser durch einen Wechsel
der Ausbildung oder der Paketwahl, entfernt der Assistent den zugehörigen
Kauf und meldet die verworfene Entscheidung. Sinken die Voraussetzungen bei
weiter vorhandenem Angebot, bleibt die Auswahl zur Korrektur erhalten. Bis
zur Korrektur ist der Kauf unwirksam und belastet keines der beiden Konten.
