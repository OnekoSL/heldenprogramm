# ADR 0075 – Einzelentscheidung zum Unterricht nach Verbreitung und Lehrformel

Akzeptiert am 17. Dezember 2026 für CORE-005

## Ausgangslage

Die [Halle der Macht zu Lowangen](../plans/lowangen-macht.md) lehrt
verbreitete Formeln regulär. Für einen zweiten Bereich entscheidet
die Spielleitung über die Eignung des Schülers. Auch eine einzelne
seltene Formel mit geringerer Verbreitung ist belegt. Die bisherige
Prüfung hätte jede belegte Formel unterhalb der regulären Schwelle zur
Entscheidung angeboten. Die [abschließende Lehrliste](0074-lehrliste-und-tiergestalt.md)
bildet nur fest benannte Formeln ab.

## Entscheidung

Regeldatenschema 57 ergänzt `RegulaereLehre` um die optionale
`lehrfreigabe`. Sie enthält eine zweite Verbreitungsschwelle, eine
Liste seltener Formeln und den Hinweis für die Einzelentscheidung.
Die zweite Schwelle muss positiv sein und unter der regulären liegen.
Ausnahmen müssen gültige, eindeutige Formeln der Lehrrepräsentation sein.
Leere Begründungen, widersprüchliche Listen und eine gleichzeitige
abschließende Lehrliste verhindern die Paketfreigabe.

Die Prüfung berücksichtigt nur die ausgewiesene Lehrtradition in
der passenden Repräsentation. Bei einer ausdrücklich benannten
seltenen Formel ist immer eine Zustimmung erforderlich. Für das
übrige Angebot gelten die beiden Verbreitungsschwellen. Unterhalb
der zweiten Schwelle endet das Angebot. Der Assistent trennt seltene
Formeln und sonstige Einzelentscheidungen bei der Auswahl.

Die Verpflichtung einer direkten Schule kann für diesen Lehrplan
ohne Ordensfrage, Ritualrabatt oder Zeitangabe hinterlegt werden.
Ihre Beschreibung erscheint im Schulformular und beim Nachteil auf
dem Bogen. Kulturzugang, ausgeschlossene Nachteile und die Aufteilung
der Sprachpunkte verwenden die vorhandenen Regeln.

Eine optionale Tiergestalt in der Lehrfreigabe gilt erst bei Wahl der
zugehörigen Formel. Die [Tierwahl für feste Startzauber](0074-lehrliste-und-tiergestalt.md)
und die Wahl beim zusätzlichen Unterricht verwenden dasselbe Feld im
Heldenformat. Die Aktivierung auf ZfW 0 erlaubt noch die Korrektur der
Art. Eigene Wertsteigerungen und Begabung binden die Gestalt. Eine
vollständig zurückgenommene Aktivierung hinterlässt keine Tierwahl.

## Folgen und Prüfung

Die früheren Datenstände bleiben lesbar. Ohne `lehrfreigabe` gelten die
bisherigen Entscheidungen. Die Bestätigung einer Formel verwendet den
vorhandenen Entscheidungskontext im Heldenformat 6. Eine Zustimmung darf
weder eine andere Formel noch eine andere Repräsentation freigeben.

Die Abnahme prüft die Anzeige der Gruppen, beide Verbreitungsschwellen,
alle angebotenen Aktivierungen, die AP-Buchung und die Gültigkeit
der Zustimmung. Den privaten Nachweis dokumentiert
`regelwerk/qa/lowangen-macht-freigabe.md`.
