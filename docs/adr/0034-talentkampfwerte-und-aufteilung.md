# ADR 0034: Ausdrückliche Talentkampfwertaufteilung

- Datum: 2026-11-07
- Status: angenommen

## Entscheidung

Der Kampfwertschritt erhält ein echtes Formular für aktive Nahkampftalente.
Rust liefert kanonische Talentbezüge, Talentwerte, Kampfmodi und berechnete
Ergebnisse. Nur die AT-/PA-Anteile sind Eingaben. Neue positive Talentwerte
erhalten keine stillschweigende Vorauswahl; TaW 0 ist eindeutig 0/0.

`Kampfwertaufteilung` ist eine vollständige Wizard-Transaktion. Fremde und
doppelte Talentzuordnungen werden ohne Sitzungsänderung abgewiesen. Fachlich
unzulässige oder unvollständige Anteile bleiben zur Korrektur sichtbar und
blockieren den Abschluss. Berechnete Endwerte bleiben dabei unbekannt.
Die Vorschau ist an Eingaben und Sitzungsrevision gebunden; React berechnet
keine Kampfwerte.

Die Engine übernimmt Modus und aktuellen Talentwert aus dem Regelpaket und
dem ausgewerteten Fertigkeitszustand. Gespeicherte Zwischenwerte dürfen keine
alternative Berechnung bestimmen. Aktive Basistalente auf 0 werden ergänzt.
Der alte Bestätigungsbefehl bleibt lesbar und erhält vorhandene Entscheidungen.
Eine historische leere Aufteilung bestätigt positive Nahkampf-TaW nicht mehr.
Negative Nahkampf-TaW bleiben bis zur belastbaren fachlichen Klärung ausdrücklich
beanstandet; sie werden weder auf null gesetzt noch automatisch verteilt.

## Druck und Kompatibilität

Nahkampf, Fernkampf und gegebenenfalls reine Attacketechniken erscheinen in
getrennten Tabellen mit ausschließlich anwendbaren Spalten. Der Renderer
filtert den bereits vorhandenen Modus und führt keine Berechnungen aus.
Talentkampfwerte gelten vor individuellen Waffenmodifikatoren und effektiver
Behinderung. Waffen-/Rüstungszustände bleiben ein eigener Auftrag.

Heldendatei v6, Regelpaketschema v11 und Druckvertrag v1 bleiben unverändert.
Die vorhandenen optionalen AT-/PA-Anteile reichen zur Speicherung aus. Die
private WdS-Quellenprüfung und der bewusst gewählte Handwerker-Referenzsplit
stehen im privaten Regelwerk-Repository.
