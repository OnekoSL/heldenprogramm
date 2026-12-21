# 0053 – Repräsentation einzelner Startzauber

Am 13. Dezember 2026 angenommen.

## Anlass

Eine Magierausbildung kann einzelne Formeln in einer anderen Repräsentation
lehren. Ein Spruch kann je nach Wahl als Hauszauber oder als gewöhnlicher
Startzauber mit anderem Wert vergeben werden. In beiden Fällen muss der
Fachkern dieselbe Fassung des Spruchs verwenden.

## Entscheidung

Schema 36 ergänzt `ProfessionsMagiepaket` um die optionale Liste
`fremdzauber`. Jedes Paar aus Zauber und Repräsentation bezieht sich auf
eine vorhandene Vergabe oder Wahloption im selben Profil. Die Liste
enthält weder zusätzliche Werte noch eine weitere Aktivierung. Ohne
Eintrag gilt die Repräsentation des Profils. Für diese Zuordnung müssen
Paket und Quellprofil mindestens Schema 36 haben. Die Paketprüfung
verwirft widersprüchliche, doppelte, unbelegte und ungenutzte Zuordnungen.

Für die erste Umsetzung sind vier fremde Repräsentationen der
gildenmagischen Ausbildung belegt. Beim Erwerb einer passenden zweiten
Repräsentation bleibt der Spruch in seiner ursprünglichen Fassung.
Die wirksamen Kenntnisse entscheiden über die Lernspalte. Die Vorschau
im Assistenten und die Abrechnung verwenden dieselbe Berechnung.
Das Maximum einer fremden Formel bei der Erschaffung ergibt sich aus
den wirksamen Probeneigenschaften. Dieselbe Grenze gilt für den Beitrag
zur Mindestpunktzahl vor dem Erwerb einer zweiten Repräsentation.

## Folgen

Paketformat 2 und Heldendatei 6 bleiben erhalten. Frühere Pakete
verwenden weiter ihre bisherige Berechnung. Die Vorschau ergänzt den
Vertrag der Wahloption um einen optionalen Zauberzustand ohne bezahlte
Steigerungen. Ein Wechsel zu einer anderen Fassung desselben Spruchs
mit eigenen Steigerungen erzeugt einen sichtbaren Konflikt. Das
gleichzeitige Führen mehrerer Fassungen derselben Formel und ein
allgemeines Lernzeitmodell bleiben getrennte Aufgaben.
