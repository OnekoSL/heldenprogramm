# 0044: Exklusive SF-Varianten und Ersatzverbilligungswahl

Datum: 2026-11-29. Status: akzeptiert.

## Anlass

Ein geprüftes Ersatzverbilligungsziel kann eine ausdrückliche Ausprägung
verlangen. Manche Ausprägungen sind verschiedene Kenntnisse derselben SF,
andere legen eine einzelne Kenntnis fest. Diese Unterscheidung darf weder
aus Namen noch aus der ersten angebotenen Variante abgeleitet werden.

## Entscheidung

Regeldatenschema 27 ergänzt das optionale Flag `exklusive_variantenwahl`.
Sein historischer Standard ist `false`. Bei `true` gehört genau eine explizite
Variante zu einer einzelnen SF-Kenntnis; unterschiedliche Varianten erlauben
keinen mehrfachen Erwerb derselben Sonderfertigkeit. Bestehende unabhängig
erwerbbare Varianten behalten ihre bisherige Semantik.

Eine Ersatzentscheidung besitzt optional `sonderfertigkeitsvariante` als
Katalogreferenz. Im Wizard wird nur die ID übertragen; die reine Anwendungsschicht
bindet sie an das aktive Regelpaket. Der Eingabewert ist ausschließlich bei
Ersatzverbilligungsgruppen zulässig. Normale Paketwahlen dürfen ihn nicht verwenden.

Der Wizard bietet zunächst die Ersatzfertigkeit und anschließend deren
Ausprägungen an. Beide Entscheidungen bleiben ohne Vorauswahl. Eine fehlende
Ausprägung ist ein offener Entwurf und erzeugt keinen wirksamen Ersatzrabatt.
Fremde Varianten werden abgewiesen. Ein Zielwechsel verwirft die frühere
Ausprägung; das bloße Öffnen eines Formulars erhält gespeicherte Entscheidungen.

Die Engine bindet jede Vergünstigung an Quelle, Ziel und konkrete Variante.
Ein eigener Kauf ergänzt keine fehlende Ersatzwahl. Auswahl und Erwerb bleiben
getrennt. Rücknahme oder Quellenwechsel entziehen nur die nicht mehr belegte
Vergünstigung; eigene Käufe werden erhalten und mit ihren dann geltenden Kosten
erneut bewertet. Eine andere Ausprägung übernimmt den Rabatt nicht automatisch.

Beim Regelpaketwechsel wird eine weiterhin vorhandene Ausprägung anhand ihrer
Eltern-SF an die neue Katalogversion gebunden. Entfallene Varianten erscheinen
im bestehenden Verlustbericht; es wird keine Gegenvariante gewählt. Ein
abgeleitetes, ungekauftes Rabattangebot wird aus der gespeicherten Entscheidung
neu aufgebaut. Eigene Käufe, Lernbelege und freie Benennungen bleiben erhalten.

Die konkreten Einsatzvoraussetzungen, Kosten und Kurzregeln liegen im privaten
Regelwerk. Quellenbelegte Kurzregeln bleiben gemäß ADR 0031 beschreibend;
dieser Vertrag automatisiert keine zusätzlichen Kampfwertwirkungen.

## Kompatibilität und Abnahme

Schema-Snapshots bis v26 bleiben unverändert; Reader akzeptieren v7 bis v27.
Das Paketformat bleibt v2, das Heldendateiformat v6. Das neue optionale
Entscheidungsfeld wird bei fehlendem Wert nicht serialisiert. Ältere Dateien
erhalten keine erfundene Talentwahl. Alte Programmversionen verstehen neue
Schema-27-Pakete und neu belegte Entscheidungsfelder nicht; Vorwärtskompatibilität
wird nicht behauptet.

Neutrale Rust- und UI-Tests prüfen Pflichtwahl, Variantenidentität, Erwerb,
Rücknahme, Schema-Grenzen und Dateirundlauf. Private Konformitäts- und
Windows-Fälle prüfen die belegten Talente, Voraussetzungen und Preise.
