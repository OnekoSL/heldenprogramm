# ADR 0068 – Voraussetzungen für die Aktivierung und Steigerung von Talenten

Akzeptiert am 15. Dezember 2026 für CORE-005

## Ausgangslage

Der Regeldatenvertrag enthält bereits `Talentwertvoraussetzung` mit
einer Untergrenze und einer Bedingung. Die Berechnung hat diese Angaben
bislang nicht ausgewertet. Das fällt unter anderem bei den beiden
Talentwahlen im [Erzzweig](../plans/drakonia.md#die-talentwahl-im-erzzweig)
auf. Ein Zweigwechsel kann eine zuvor vorhandene Grundlage entfernen.

## Entscheidung

Der Regelkern prüft die Bedingungen nach der Neuberechnung sämtlicher
Talentwerte. Damit zählt auch eine im selben Entwurf gesteigerte
Grundlage. Die Reihenfolge der Talente im Katalog ist unerheblich.

- Eine Untergrenze von 0 gilt bereits für die Aktivierung. Eine Untergrenze
  von 11 lässt einen Endwert von 10 zu.
- Bei einer fehlenden Grundlage bleibt eine reine Paketvergabe bestehen.
  Ein Hinweis nennt die fehlende Voraussetzung. Das Talent ruht.
- Eine eigene Aktivierung oder Steigerung mit fehlender Grundlage erzeugt
  einen Fehler am betroffenen Talent. Die Eingabe bleibt korrigierbar.
- Eine fehlende Fertigkeit erfüllt die betreffende Bedingung nicht.
  Bei Alternativen genügt ein anderer belegter Treffer.

Die Zuordnung der Voraussetzungen und die Hinweise stammen aus dem
Regelpaket. Der Assistent verwendet das Ergebnis der Regelberechnung.

## Folgen

Alpha.82 verwendet weiterhin Schema 50. Das Format der Heldendatei und
die Schnittstelle zum Assistenten bleiben unverändert. Ohne hinterlegte
Voraussetzungen entstehen keine neuen Prüfungen. Die Abnahme vergleicht
die sieben bisherigen Drakonia-Figuren mit Alpha.81 und enthält einen
zusätzlichen Abschluss mit der alternativen Talentwahl.
