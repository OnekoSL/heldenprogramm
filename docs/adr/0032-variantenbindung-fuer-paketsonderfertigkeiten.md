# 0032: Variantenbindung für Paketsonderfertigkeiten

Datum: 2026-11-05. Status: akzeptiert.

Schema v10 ergänzt die Paketoperation `sonderfertigkeit-vergeben`. Jede Vergabe
hat eine innerhalb ihres Ursprungspakets eindeutige, dauerhafte ID, eine
SF-Referenz, die Vergabeart `automatisch` oder `verbilligt`, eine feste Variante
oder eine nichtleere Menge wählbarer Varianten sowie einen eigenen Quellenbeleg.
Optionale `ausschluss_slots` beziehen sich auf andere Vergabe-IDs derselben SF
im selben Ursprungspaket. Ausschlüsse sind gleichzeitig geprüfte Nebenbedingungen;
auch gegenseitige Ausschlüsse benötigen keine Auswertungsreihenfolge. Fehlende,
unbekannte oder widersprüchliche Auswahlen begründen keine Rabattberechtigung.
Ersetzungs- und Entfernungsregeln für geerbte Vergaben sind damit nicht umgesetzt.

Die berechnete Instanz-ID lautet
`paket-sf:<katalogart>:<ursprung-id>:<vergabe-id>`. Basisprofile und Varianten
besitzen getrennte Namensräume. Mehrere Vergaben derselben SF bleiben als
Herkunftsbelege sichtbar. Dieselbe Geländevariante zählt dabei nur als eine
Kenntnis; eigene doppelte Erwerbe bleiben Fehler und erzeugen keinen zweiten
Preis. Automatische Kenntnisse zählen vor eigenen Käufen für die Erwerbsstaffel.

Die Engine baut Berechtigungen bei jeder Auswertung aus den aktuellen Paketen
auf. Sie übernimmt aus passenden gespeicherten Instanzen ausschließlich die
Benutzereingaben: Variante, Lernbeleg, Erwerbsentscheidung und Zahlungsweise.
Gleiche Instanz, SF-Eltern-ID und Herkunft erlauben die Neubindung aktualisierter
Katalogmetadaten. Ein Wechsel der Variante oder Vergabeart deutet frühere
Eingaben nicht um: Widersprüche bleiben sichtbar und unwirksam. Ein automatischer
Zustand ist nur mit enthaltenem, erworbenem Besitz gültig; ein Rabattangebot
begründet keinen Gratiserwerb. Lernbelege werden niemals erfunden.

Die vorhandene Reihenfolge der Zustände bewahrt auch Käufe innerhalb eines
Rabattangebots. Rekonstruierte Instanzen werden an ihre bisherigen Positionen
zurückgesetzt; neue Instanzen folgen deterministisch. Deshalb verschiebt ein
späterer freier Kauf keinen früheren Angebotskauf auf eine andere Kostenstufe.
Mehrere belegte Rabattvergaben derselben Variante kumulieren; jede Quelle wird
mit ihrer Instanz ausgewiesen. Rabatte gelten ausschließlich für die ausgewählte
Variante und werden auch bei einem Kauf direkt im Angebotszustand ausgewertet.

Heldendatei v6 und Paketformat v2 bleiben erhalten: Alle benötigten Eingaben
werden bereits gespeichert. Historische Eltern-ID-Instanzen besitzen keinen
belegten konkreten Paketursprung. Vorhandene Varianten, Lernbelege oder Käufe
werden daher bei fehlender eindeutiger Bindung als Konflikt erhalten. Leere alte
Berechnungsergebnisse können neu aufgebaut werden. Auch ein entfallener neuer
Vergabeplatz löscht keine Eingaben. Der ausdrückliche Abgleich kann ungültige
Varianten eigener Käufe mit typisiertem Verlustbericht entfernen; dazu gehörige
Lernbelege werden ebenfalls ausgewiesen und gelten nicht für eine andere Variante.
Paketkonflikte erhalten Variante und Lernbeleg gemeinsam.

Schema-Snapshots v1 bis v9 bleiben unverändert; Reader akzeptieren Regeldaten
v7 bis v10. Der Referenzindex bewahrt die Herkunftsversion jedes Dokuments.
Ein neuer Container aktiviert keine historische Schema-7-Alterszuordnung für
neue oder heraufgestufte Einträge. Eine vorhandene explizite Altersreferenz hat
weiterhin Vorrang. Oberfläche und Druckprojektion erhalten keine zweite
Regelimplementierung.
