# 0087 Unterschiedliche Talentboni und Fremdunterricht

Angenommen am 19. Dezember 2026 mit Regeldatenschema 69.

## Anlass

Bei einer verpflichtenden Talentwahl können die Optionen unterschiedlich
hohe feste Zuschläge haben. Außerdem kann eine Schule ohne zusätzlichen
Kodex oder Auftraggeber einzelne Formeln in fremder Repräsentation lehren.

## Entscheidung

Die reguläre Lehre kann über `talentwahl` eine Einfachwahl des eigenen
Professionsprofils und die zugehörigen `boni` benennen. Jede Option
muss genau einmal erfasst sein. Zulässig sind feste Werte von 1 bis 20
für Körper-, Gesellschafts-, Natur-, Wissens- und Handwerkstalente.
Der gemeinsame Wert der Wahlgruppe ist null. Ein Punktebudget ist
ausgeschlossen.

Der Assistent zeigt die Werte an den Optionen. Die Regelberechnung
bestimmt den anzurechnenden Wert aus der Wahl am jeweiligen Paket.
Ein zuvor gelerntes Talent löst den Schulbonus noch nicht aus. Beim
Wechsel der Wahl berechnet der Fachkern die Beiträge neu.

Eine geschlossene Liste der regulären Formeln kann auch ohne zusätzliche
Verpflichtung und ohne Kodex mit Fremdunterricht kombiniert werden.
Eine Bestätigung bezieht sich auf die einzelne gelehrte Formel.

## Folgen

Das Heldenformat bleibt bei 6. Vorhandene Auswahlen verwenden weiterhin
dieselben Gruppen und Katalogreferenzen. Der Reader unterstützt Version 7
bis 69. Die [Abnahme von Zorgan](../plans/zorgan.md) umfasst die
Kulturboni, den Wechsel der Talentwahl, verschiedene Repräsentationen
und die Rücknahme einer Lehrentscheidung.
