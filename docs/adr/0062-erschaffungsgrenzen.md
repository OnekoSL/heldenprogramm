# ADR 0062 – Gemeinsame Grenzen für die Erschaffung

Akzeptiert am 14. Dezember 2026 für CORE-005, Schema 45 und Alpha.76.

## Ausgangslage

Ein Nachteil kann unabhängig von einer konkreten Schule sowohl fest
vergeben als auch frei gewählt werden. Einige Grenzen beziehen sich auf
den endgültigen Eigenschaftswert, andere auf den Zukauf von Talentpunkten.
Ein bloßer Vergleich der Endwerte würde hohe Paketwerte bestrafen. Zwei
getrennte Zähler für Talentgruppen würden einen zu großen Zukauf erlauben.

## Entscheidung

Der Regeldatentyp `Erschaffungsgrenzen` benennt Eigenschaften mit einem
gemeinsamen Maximum, Talentgruppen, die Zahl verschiedener Talente und den
zulässigen Zuwachs je Talent. Die Regel gilt für aktive binäre Nachteile.
Die Typprüfung verlangt eindeutige Einträge und positive Grenzen.

Die Engine prüft nach Berechnung der Pakete und Start-AP. Sie führt die
Talente anhand ihrer Katalog-ID zusammen. Das schließt die zusätzliche
Fertigkeitsliste geladener Figuren ein. Eine Aktivierung auf null erhöht
keinen Wert. Eine bezahlte Anhebung eines negativen Werts zählt mit.
Lücken und rückwärts laufende Folgen führen zu einem Fehler.

Der Assistent zeigt auch Basistalente mit Startwert null. Er lässt nur
angebotene Zielwerte bei passendem Ausgangswert zu und verwaltet eigene
Lernschritte separat. Bereits vorhandene individuelle Steigerungen bleiben
geschützt. Eine Freigabe für eine ungeeignete Kombination gilt nur mit der
zugehörigen Rasse, Kultur und Ausbildung. Die Wertgrenzen bleiben wirksam.

## Folgen

Das Heldenformat und die früheren Paketstände bleiben erhalten. Die
zusätzlichen Formulardaten sind optional. Der Nachweis betrifft die
Erschaffung. Ein künftiger Abbau im Spiel benötigt einen eigenen Verlauf
mit Zeit und erworbenen AP. Die [Anleitung](../plans/stubenhocker.md)
beschreibt die Bedienung und die Anwendungsfälle.
