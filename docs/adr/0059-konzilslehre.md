# ADR 0059 – Konzilslehre und optionale Lernkosten für Hexalogien

Akzeptiert am 13. Dezember 2026 für CORE-005, Schema 42 und Alpha.73.

## Ausgangslage

Die [bisherigen Schulprofile](0058-elementarschule.md) beziehen sich
auf einen Stichtag. Das Konzil unterrichtet fortlaufend. Seine sechs
Zweige teilen sich die Lehrbedingungen und haben unterschiedliche
Startwerte. Eine Formel kann je nach Element bereits in einer anderen
Repräsentation bekannt sein.

## Entscheidung

Die gemeinsame Ausbildung erhält `konzil` am Elternprofil. Dieser Fall
schließt einen Stichtag und die Sonderregeln der historischen Schulen aus.
Der alte Name `historische_ausbildung` bleibt aus Kompatibilitätsgründen
erhalten. Ohne Eingabe gilt die übliche zusätzliche Lehrzeit. Eine
abweichende Dauer muss die hinterlegte Mindestzeit erreichen. Der
Regelkern addiert die Lehrzeit einmal zum sonst errechneten Alter.

Zuerst werden die Pflichtvergaben von Basis und Element ausgewertet.
Ihre Repräsentationen bleiben erhalten. Im Unterricht gelten die Listen
für beide Repräsentationen, Verbote und Empfehlungen. Jede Formel
kann nur einmal aktiviert werden. Der Assistent gibt beim Wechsel die
Kosten einer entfallenden eigenen Unterrichtswahl zurück. Zuvor durch
Pakete aktivierte Spezialtalente werden aus der neuen Auswahl aufgebaut.
Bezahlte Aktivierungen und vorhandene Eingaben bleiben erhalten.

Die Unfähigkeit für eine Talentgruppe ist eine eigene Merkmalswirkung.
Sie lässt Paketwerte bestehen und sperrt freiwillige Steigerungen der
Gruppe in der Erschaffung. Der Wert einer automatischen Vergabe bringt
keine zusätzlichen GP.

## Expertenregel

WdZ2 S. 73 und 383–384 begründen die optionale Behandlung verwandter
Elementarformeln. Der Entwurf speichert `hexalogien_anwenden` bei der
Ausbildung. Ohne ausdrückliche Wahl bleiben die normalen Kosten gültig.
Das Paket liefert disjunkte Gruppen mit je zwei bis sechs belegten
Mitgliedern. Bei einem Gegenelement entfällt die Erleichterung.

Der Assistent erfasst Zielwerte ohne Lernreihenfolge. Für eine
reproduzierbare Abrechnung wird zuerst die Formel mit dem höchsten
Ziel gesteigert. Bei Gleichstand entscheiden der höhere Paketwert und
anschließend die Reihenfolge im Lehrplan. Bis zum bereits erreichten
Höchstwert gilt die erleichterte Spalte. Eine vergünstigte Aktivierung
setzt hier einen positiven Bezugswert voraus. Die Anzeige nennt jeweils
die Spalte für den nächsten Punkt. Bei Rücknahme wird alles aus den
verbleibenden Zielen neu berechnet.

## Folgen

Ältere Pakete behalten ihre bisherigen Kosten und Zeitregeln.
Die [Anleitung](../plans/drakonia.md) beschreibt den Weg zur fertigen
Figur. Quellenkonflikte, Ableitungen und die Grenze des ergänzten
Formelbestands sind im privaten Nachweis `qa/drakonia-quellen.md` erfasst.
