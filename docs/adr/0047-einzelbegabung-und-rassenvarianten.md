# ADR 0047: Einzelbegabung und ersetzende Rassenvarianten

Status: akzeptiert – 2026-12-07

Schema 30 ergänzt `Merkmalswirkung::Talentbegabung` mit genau einer expliziten
Fertigkeitsreferenz. Der Vertrag ist auf einen binären Vorteil mit positivem
GP-Wert und ein nichtsprachliches Talent mit Eigenschaftsprobe und
Eigenschaftsmaximum begrenzt. Paket und Ursprungseintrag benötigen Schema 30.
Anzeigenamen werden nicht als Regeln interpretiert.

Der Rust-Kern leitet den Begabungszustand bei jeder Auswertung neu aus den
gültigen Vorteilen ab. Er vergibt einmal einen Startpunkt, verwendet die
günstigere von bisheriger Lernspalte und Basisspalte minus eins und berechnet
das Maximum aus den aktuellen Eigenschaften und dem Talentvertrag. Mehrere
Paketvergaben desselben Vorteils vervielfachen die Wirkung nicht. Entfernen
des Vorteils oder ein Kulturwechsel setzt die abgeleiteten Wirkungen zurück.

`Rassenvariante.kulturzugaenge` enthält optional übliche und mögliche Kulturen.
Eine gewählte Variante ersetzt damit die Zugangsliste ihrer Rasse. Es braucht
mindestens eine übliche Kultur und eindeutige bekannte Kulturreferenzen;
Bedingungen gelten nur am jeweiligen Zugang. Mehrere gewählte Ersatzlisten
werden als Konflikt gemeldet. Ohne Ersatzliste bleibt der bisherige Zugang erhalten.

Ab Paket- und Ursprungsschema 30 führt außerdem `sammlung-ersetzen` für
Vorteile oder Nachteile einer Rassenvariante die binäre automatische Vergabe
aus. Dabei werden nur automatische Merkmale der Rasse in der betroffenen
Sammlung ersetzt. Eigene Käufe und Kulturvergaben bleiben erhalten. Falsche
Merkmalsarten und fehlende Ausprägungen erzeugen einen Fehler.

Die Oberfläche verwendet weiterhin die bestehenden Paket-, Merkmal- und
Talentformulare. Heldendatei 6, Paketformat 2 und Druckvertrag 1 bleiben
unverändert. Der Reader akzeptiert Schema 7–30; historische Snapshots bis v29
werden nicht überschrieben. Ältere Pakete erhalten die neue Wirkung erst nach
ausdrücklichem Paketwechsel auf entsprechend gebundene Daten.

Neutrale Kernprüfungen decken Startwert, Lernkosten, Maximum, Mehrfachvergabe,
Entfernung, Kulturzugang und Merkmalsersetzung ab. Die private Fachabnahme
prüft Quellen, echte Paketkombinationen, Wahlen, Dateirundlauf und Windows-PDF.
