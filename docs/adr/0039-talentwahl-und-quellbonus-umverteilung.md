# ADR 0039: Talentwahl und quellgebundene Bonusumverteilung

- Status: akzeptiert
- Datum: 2026-11-16

Eine gekoppelte Paketwahl vergibt unterschiedlich hohe Boni an verschiedene
Talente. Bereits im eigenen Professionspfad enthaltene Boni müssen gegebenenfalls
vollständig auf ausdrücklich gewählte andere Talente verschoben werden.

Schema 15 ergänzt `talentwahl-umverteilung`: eine stabile ID und Beschreibung,
Wahlstufen mit Anzahl und Bonus, eine abgeschlossene Talentliste sowie exakt
gebundene statische Professionsboni mit Herkunft, Talent und Höhe. Die Quelle
und der Paketcontainer müssen den neuen Vertrag unterstützen. Bindungen werden
gegen die wirklichen Paketoperationen und ihre Vererbung geprüft.

Rust projiziert die Hauptwahlen und die tatsächlich erforderlichen
Umverteilungswahlen. Hauptziele sind über alle Stufen verschieden. Eine
Umverteilung verschiebt einen ganzen ursprünglichen Bonus auf genau ein anderes
Listentalent. Mehrere Boni dürfen dasselbe Ziel erhalten; ein anderes Hauptziel
ist ebenfalls zulässig. Ein unveränderlicher Snapshot der gebundenen Quellboni
verhindert Kaskaden, Reihenfolgeeffekte und Verschiebungen fremder Paketwerte.
Erst eine vollständige gültige Entscheidung wirkt; Teilentscheidungen bleiben
editierbar und erzeugen konkrete Prüfergebnisse.

Die bestehende `Paketwahl` speichert alle Entscheidungen. Heldendatei 6 bleibt
unverändert. Geerbte Felder behalten den Basisursprung. Entfallene abhängige
Wahlen durchlaufen den bestehenden Verlustbericht und die Bestätigung vor der
Übernahme. Vorschau und Eingabeprüfung verwenden die gesamte neue Eingabe,
damit Hauptwahl und Umverteilung auch gemeinsam übermittelt werden können.
TypeScript stellt die Rust-Projektion dar und berechnet keine Fachwerte.

Schemas 7–14 und historische Pakete bleiben erhalten. Neutrale Tests prüfen
Kardinalität, Herkunft, Duplikate, Atomarität, Umverteilung und Reihenfolge.
Private Quell- und Fallmatrizen sowie Datei- und Windows-Abnahme liegen im
Regelwerk. Ein begrenzter Talentabschluss erteilt keine vollständige RKP-Freigabe.
