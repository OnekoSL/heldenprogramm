# 0046: Talentwahlen an Kulturvarianten

Datum: 2026-12-06. Status: akzeptiert.

## Entscheidung

Schema 29 ergänzt die optionale Liste `wahlgruppen` an `Kulturvariante`.
Die Gruppe verwendet den vorhandenen Talentwahlvertrag. Ihre Optionen müssen
aufgelöste Talente sein; Gruppen- und Options-IDs sind eindeutig, Auswahlgrenzen
und Ausschlüsse müssen konsistent sein. Nichtleere Listen benötigen sowohl im
Paket als auch im Ursprung Schema 29. Ältere fehlende Listen sind leer und
werden leer nicht serialisiert.

## Auswertung und Bearbeitung

Nur wirksam ausgewählte Varianten der aktuellen Kultur liefern Wahlangebote.
Eine Entscheidung gehört ausdrücklich zum Ursprung `Kulturvariante` und zur
Gruppen-ID. Die Engine verwendet denselben Auswertungsweg wie andere
Talentwahlen: vollständige gültige Eingaben liefern additive Paketboni;
fehlende, doppelte, überzählige oder fremde Eingaben liefern keinen Teilbonus.
Eine Gruppe erhält keine vorgewählte Antwort.

Der Wizard projiziert diese Angebote über das vorhandene Paketformular.
Die Oberfläche benötigt keine eigene Regelberechnung. Beim Variantenverlust
entfällt der Bonus; der bestehende strukturierte Abgleich entfernt die nicht
mehr angebotene Folgeentscheidung und meldet den Verlust zur Bestätigung.
Ein erneutes Hinzufügen der Variante erfordert eine neue ausdrückliche Wahl.
Unabhängige eigene Erwerbungen bleiben erhalten.

Druck und Wizard verwenden die gleichen neu ausgewerteten Endwerte. Ungültige
Pflichtwahlen bleiben Fehler und verhindern weiterhin bestimmte Druckendwerte.
Es gibt keine Sonderfreigabe im Druckrenderer.

## Kompatibilität und Abnahme

Reader akzeptieren Schema 7 bis 29; die Snapshots bis v28 bleiben unverändert.
Heldendateiformat 6, Paketformat 2 und Druckvertrag 1 ändern sich nicht.
Historische Paketbindungen werden erst bei einem ausdrücklichen Paketwechsel
neu ausgewertet. Alte Dateien erhalten keine erfundenen Folgeentscheidungen.

Neutrale Tests prüfen additive und wiederholbare Auswertung, vollständige
Auswahlgrenzen, falsche Ursprünge, doppelte Eingaben, Variantenverlust und
Schema-/Definitionsgrenzen. Private Prüfungen binden den konkreten Quellenfall
an Engine, Wizard, Dateirundlauf und positive sowie negative Druckausgabe.
