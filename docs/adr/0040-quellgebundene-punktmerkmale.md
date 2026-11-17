# ADR 0040: Quellgebundene Punktmerkmale und automatische Alternativen

- Status: akzeptiert
- Datum: 2026-11-16

Schema 16 ergänzt `merkmal-vergeben` mit stabiler Vergabe-ID, Beschreibung,
ganzzahligem Wert, Quelle und entweder fester Merkmalreferenz oder geschlossener
Auswahl. Eine Wahl verlangt genau eine ausdrückliche Entscheidung. Die vorhandene
`Paketwahl` speichert diese ohne neue Heldendateiversion. Ursprung und Merkmal
müssen die neue Quellversion tragen; ein neuer Container allein reicht nicht.

Der optionale `punktebereich` kennzeichnet die neue additive Semantik für
punktbasierte schlechte Eigenschaften. Historische Punkte- und Stufenmerkmale
bleiben unverändert. Automatische Beiträge werden bei jeder Auswertung aus den
aktiven Paketoperationen rekonstruiert und besitzen je Ursprung/Slot eine eigene
Instanz. Leere, doppelte, fremde oder frei umverteilte Auswahl gewährt nichts.

Eigene Integer-Einträge speichern zusätzliche Punkte. Voraussetzungen verwenden
den Gesamtwert; die GP-Formel eines freiwilligen Eintrags sieht nur dessen
Beitrag. Automatische Punkte bringen keine zusätzliche GP-Gutschrift und zählen
nicht gegen freiwillige Nachteilslimits. Freiwillige Gesamtwerte müssen im
angegebenen Bereich liegen. Rein automatische Doppelvergaben dürfen das normale
Einzelmaximum überschreiten. Doppelte eigene Einträge oder unzulässige Werte
bleiben als Fehler sichtbar und werden nicht vergütet.

Beim Wechsel vergleicht der Abgleich automatische Instanzen mit der neuen
Auswertung. Entfallene Beiträge werden gemeldet; fremde Paketanteile und eigene
Punkte bleiben bestehen. Ein nach Wegfall der Basis zu kleiner eigener Beitrag
wird nicht gelöscht, sondern zur Korrektur beanstandet. Vorschau und bestehender
Verlustdialog erlauben einen Abbruch vor der Übernahme.

Der Wizard projiziert automatische, eigene und gesamte Punkte samt Grenzen aus
Rust. TypeScript übermittelt nur Eingaben. Die Druckprojektion fasst Beiträge
je Merkmal zum Gesamtwert zusammen. Schema-Snapshots 7–15 und historische Audits
bleiben erhalten. Die allgemeine Ersatzwahl bei doppelten schlechten
Eigenschaften gehört zu einem späteren Auftrag.
