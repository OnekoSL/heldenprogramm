# 0035: Quelllokale Änderungen an Paketsonderfertigkeiten

Datum: 2026-11-07. Status: akzeptiert.

## Entscheidung

Regeldatenschema 12 ergänzt `sonderfertigkeit-ersetzen` und
`sonderfertigkeit-entfernen`. Beide benennen ein exaktes Ziel aus Katalogart,
Ursprungs-ID und Vergabe-ID. Ein Ziel muss zu einem tatsächlich geerbten
Vorfahren desselben RKP-Stamms gehören. Weder gleichnamige Vergaben anderer
Pakete noch eigene Käufe sind Ziele dieser Operationen.

Ein Ersatz besitzt eine eigene dauerhafte Vergabe-ID im ersetzenden Profil,
SF-Referenz, Vergabeart, Parameterbindung und Quellenbeleg. Die Auflösung sammelt
zuerst alle wirksamen Operationen und entscheidet anschließend über die aktiven
Slots. Damit hängt eine Änderung nicht von der zufälligen Listenreihenfolge ab.
Mehrere gleichzeitig aktive Änderungen desselben Ziels sind ein Konflikt;
keine erhält einen stillschweigenden Vorrang. Ersetzungsfolgen benennen jeweils
den konkreten geerbten Ersatzslot.

Optionale Ersetzungen verwenden eine ausdrückliche Auswahl der bisherigen oder
neuen Ausprägung im Ersatzslot. Die Auswahl erhält keine Vorauswahl. Eine
Entfernung wirkt vor der Materialisierung des Zielslots. Eine ausdrücklich noch
ungeklärte passende Ausprägung kann deshalb als benannter, nicht ausführbarer
`ausstehend`-Slot erhalten und von einer klar belegten Kindvariante entfernt
werden. Eine beliebige Geländeart oder Freigabe wird daraus nicht abgeleitet.

## Entscheidungen und Bestandsschutz

Neue Slots übernehmen weder Lernbelege noch Erwerbsentscheidungen einer alten
Vergabestelle. Die normale Auswertung erhält echte alte Eingaben als unwirksamen
Konflikt. Nur beweisbar rein abgeleitete Festzustände ohne Beleg oder Kauf dürfen
für beteiligte alte Slots entfallen. Historische, nicht beteiligte Vergaben
behalten ihre bisherigen Regeln.

Der ausdrücklich angeforderte Rücksprungabgleich meldet entfallene unbezahlte
Variantenwahlen und Lernbelege mit dem bestehenden typisierten Verlustbericht.
Bezahlte Altinstanzen bleiben zur Klärung erhalten; es gibt keine automatische
Umwandlung in eine neue Vergabe und keine erfundene Rückzahlung. Herkunft,
Zahlungsweise und eigene Käufe werden nicht umgedeutet.

Der Wizard legitimiert lokale Eingaben anhand tatsächlich vorher oder nachher
aktiver Vergaben desselben Bereichs. Eingaben einer entfallenden Vergabe bleiben
ihrer alten Instanz zugeordnet und werden vor der Bestätigung im Verlustbericht
berücksichtigt. Unbekannte Slots, fremde Bereiche und freie Käufe sind darüber
nicht bearbeitbar. Die Oberfläche enthält keine zweite Ersetzungslogik.

## Kompatibilität und Umfang

Reader akzeptieren weiterhin Schema 7 bis 11; ihre Schemas und Regelpakete
bleiben unverändert. Neues Schema 12 und Arbeitsregelpaket alpha.10 werden
separat erzeugt. Paketformat 2, Heldendatei 6 und Druckvertrag 1 reichen aus.

Die private Quellenfortsetzung behandelt acht Basispakete und zehn Varianten.
Der Hirten-Grundrabatt behält seine ungeklärte Bedingung „passend“; die belegte
Entfernung beim Kleintierzüchter lässt sich davon unabhängig ausführen. Andere
offene Paketklauseln und die allgemeine CORE-005-Vollständigkeitsfreigabe bleiben
eigene Aufgaben.
