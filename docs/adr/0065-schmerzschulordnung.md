# ADR 0065 – Abschluss nach der Flucht und Vereinbarung über den GP-Wert

Status: akzeptiert am 14. Dezember 2026

## Anlass

Die [Schmerzschule](0056-schmerzschule.md) hat zwei Abschlusswege.
Wer die Lehre nach der Flucht beendete, musste schon vor der Auflösung
Schüler der Schule sein und mit der eigenen Lehrperson entkommen.
Eine beim Überfall verstorbene Lehrperson konnte bisher eingetragen werden.
Die Grundausstattung enthielt eine für diese Schule unpassende
Kleidungsalternative. Bei einem empfohlenen Nachteil fehlte die
Verknüpfung der Beschreibung mit dem vereinbarten GP-Wert.

## Entscheidung

Schema 48 ergänzt die optionale `ordnung` der Schmerzschule. Sie enthält
die nach der Flucht ausgeschlossenen Lehrpersonen, den Erklärungstext
und die beiden Verweise für den Austausch der Reiseausstattung.
Die Quelldaten, die Chronologie und der Abgleich der Schulwerte liegen
im privaten Regelwerk. Die Desktopansicht übernimmt die Begründung aus
dem Paket. Der Fachkern gleicht vollständige Namensfolgen ab und
berücksichtigt vorangestellte Titel, Interpunktion und Großschreibung.

Die Jahresangaben für Eröffnung und Auflösung erfordern jeweils eine
zeitliche Einordnung. Bestätigungen aus einem anderen Jahr und eine
Lehrperson im falschen Abschlussweg verhindern die Fertigstellung.
Lag schon die Geburt nach der Auflösung, scheidet der spätere Weg aus.
Das Regelwerk gibt kein letztes Abschlussjahr vor. Die Spielrunde
beurteilt den früheren Schulbesuch und den tatsächlichen Ausbildungsstand.

Die Wirkung `vereinbarter-gp-wert` verlangt einen positiven Mindestwert
und eine Spezialisierung aus GP und Beschreibung. Die GP-Formel bezieht
sich auf das Merkmal selbst. Die Spezialisierung bleibt in der vorhandenen
Heldendatei erhalten. Der Freigabeanlass bindet die Zustimmung an den
Preis und die Beschreibung. Der Bogen zeigt beides zusammen. Die
Erschwernis einzelner Proben verändert keinen gespeicherten Talentwert.

## Folgen

Ältere Regelpakete behalten ihre bisherigen Verträge. Die fünf
zusätzlichen freien Wahlen setzen die zugehörigen Schulhinweise voraus.
Das vollständige Profil verändert keine andere Schule und verleiht den
anderen Nutzern des gemeinsamen Nachteils keine eigene Einzelfreigabe.

Die Prüfung in `qa/elburum-freigabe.md` umfasst die Grenzjahre,
beide Zauberwahlen pro Abschlussweg, die Kosten der zusätzlichen Lehre,
unzulässige Kombinationen und die Neuberechnung gespeicherter Figuren.
Der [Leitfaden](../plans/historische-magierschulen.md#elburum-im-assistenten)
beschreibt die Eingabe.
