# ADR 0069 – Reguläre Akademielehre ohne Zeitgrenzen

Akzeptiert am 15. Dezember 2026 für CORE-005

## Ausgangslage

In [Punin](../plans/punin.md) bestimmt der Zweig die Startzauber und den
Ritualrabatt. Eine gemeinsame Schule trägt die Verpflichtungen und
Voraussetzungen. Der bisherige Assistent verband die Auswahl zusätzlicher
Lehrzauber mit Angaben zur Ausbildungszeit. Für diese Ausbildung gibt es
weder eine Schließungsgrenze noch zusätzliche Ausbildungsjahre.

## Entscheidung

Schema 51 ergänzt den bestehenden Ausbildungsdatensatz um die optionale
`regulaere_lehre`. Sie steht am gewählten Pflichtprofil und verwendet
die gemeinsame Darstellung für Kulturen, Repräsentation und Lehrangebot.
Der Paketprüfer verfolgt die Herkunft über die Schule bis zur Grundprofession.
Er prüft die Verpflichtung, die Ritualkenntnis, das Ritual und die zugehörige
vergünstigte Sonderfertigkeit. Zeitmodelle dürfen nicht zugleich gelten.

Für die passende Repräsentation prüft der Regelkern zuerst die Ausschlüsse,
dann die Formeln mit Rufbedingung und die ausdrücklich gelehrten Formeln.
Die Listen müssen disjunkt sein. Danach greift die Verbreitungsgrenze.
Eine erforderliche Zustimmung bezieht sich auf den konkreten Lernzugang.
Das Angebot blendet bereits aktivierte Formeln aus.

Ohne zusätzliche Formeln bleibt die Ausbildungszeit leer. Bei einer
Ergänzung speichert der bestehende Auswahltyp den Zweig und die Formeln.
Fremde Profilkennungen, Jahresangaben und zusätzliche Lehrjahre scheitern
an der Regelprüfung. Der Bogen nennt den Zweig und die Akademie, der
Assistent zeigt keine Jahresfelder an.

## Folgen

Das Format der Heldendatei bleibt gleich. Ältere Pakete behalten ihre
bisherige Berechnung. Ab Version 51 kann eine binäre Merkmalswirkung
die Wundschwelle verändern. Feste Additionen aus Sprachpaketen bleiben
bis zur Komplexität erhalten. Die Eigenschaftsgrenze beschränkt gekaufte
Steigerungen. Neutrale Schemafälle und der private Beispieltest
`rkp_punin` prüfen die Vertragserweiterungen.
