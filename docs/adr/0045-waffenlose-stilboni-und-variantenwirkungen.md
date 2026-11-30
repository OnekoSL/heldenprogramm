# 0045: Waffenlose Stilboni und Variantenwirkungen

Datum: 2026-11-30. Status: akzeptiert.

## Entscheidung

Schema 28 ergänzt `waffenloser-stilbonus` als typisierte SF-Wirkung mit
explizitem Talentbezug sowie getrennten AT- und PA-Boni. Das Ziel muss ein
aufgelöstes waffenloses Kampftalent sein. Einzelboni liegen zwischen null und
zwei; mindestens einer muss positiv sein. Einträge mit fremder Katalogart,
fehlendem Ziel oder einem anderen Talenttyp werden abgewiesen.

Eine SF-Variante kann eine optionale Liste `wirkungen` besitzen. Historisch
fehlende Listen sind leer und werden leer nicht serialisiert. Die Engine
verbindet die Grundwirkungen einer SF mit den Wirkungen ausschließlich ihrer
ausdrücklich gewählten Variante. Aus Namen, übereinstimmenden IDs oder Kurztexten
wird keine Talentzuordnung abgeleitet. Die konkreten Einträge und Quellen liegen
im privaten Regelwerk.

## Gemeinsame Berechnung

Nur erworbene, aktuell einsetzbare Kenntnisse liefern Wirkungen. Die bestehende
rekursive Voraussetzungsauswertung und Einmaligkeitsprüfung bleiben maßgeblich.
Ein Ersatzrabatt ist keine Kenntnis und erzeugt keinen Kampfbonus. Die Variante
des tatsächlichen Erwerbs bestimmt die Wirkung; ein Wechsel nur der Rabattwahl
verschiebt keine vorhandene Kenntnis.
Entfällt dabei zugleich die notwendige Generierungsverfügbarkeit, bleibt die
Erwerbseingabe erhalten, liefert aber bis zur Korrektur keinen Bonus.

Die Engine summiert waffenlose Stilboni je Talent und begrenzt AT und PA
unabhängig voneinander auf jeweils zwei Punkte. Dies begrenzt die Wirkung,
nicht die Anzahl verschiedener erlernbarer Stile. Andere Wirkungstypen werden
von diesem Deckel nicht erfasst.

Stilboni erhöhen die berechneten AT-/PA-Endwerte. Talentwert, Basiswerte,
gespeicherte Verteilungsanteile, deren Summen-/Differenzprüfung und Lernkosten
bleiben unverändert. Fehlende oder ungültige Aufteilungen liefern weiterhin
unbekannte Endwerte. Bei jeder Auswertung werden die Endwerte neu aus den
kanonischen Grundlagen berechnet, einschließlich der Bereichsprüfung.

Wizard-Angebote und die endgültige Heldenauswertung nutzen denselben
Berechnungsweg. Das optionale `stilbonus` im Kampfangebot erläutert die bereits
enthaltene Wirkung. React zeigt diese Werte an und addiert nichts selbst.
Die Druckprojektion verwendet die erneut ausgewerteten Endwerte; eine zweite
Berechnung im Druckdienst oder Renderer wird nicht eingeführt.

## Kompatibilität und Abnahme

Nichtleere Variantenwirkungen und der neue Wirkungstyp benötigen Paket- und
SF-Ursprungsschema ab 28. Die Snapshots bis v27 bleiben unverändert; Reader
akzeptieren v7 bis v28. Ein historisches Paket
mit ausschließlich beschreibenden Kurzregeln erhält keine zusätzlichen Boni.
Heldendateiformat 6, Paketformat 2 und Druckvertrag 1 bleiben unverändert.

Neutrale Prüfungen decken Variantenbindung, Erwerb und Einsetzbarkeit,
Mehrfachkenntnisse, getrennte Talentzeilen, Deckel, ungültige Verteilungen,
Bereichsgrenzen und wiederholte Auswertung ab. Private Fälle vergleichen die
belegten Varianten in Engine, Wizard, Heldendatei und Druck. Die Windows-Abnahme
prüft die sichtbaren Werte, Speicherung und PDF-Ausgabe für beide Varianten.
