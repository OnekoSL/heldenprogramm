# Rust-Fachmodule

- `domain` enthält den plattformunabhängigen Heldenentwurf und seine fachlichen
  Grundtypen. Berechnungen und Regelpaketauflösung gehören nicht in dieses Crate.
- `contracts` bündelt öffentliche Transporttypen und erzeugt daraus die
  versionierten TypeScript-Verträge.
- `rule-data` definiert Regeldaten- und Regelpaketverträge sowie die daraus
  erzeugten JSON-Schemas. Der aktuelle Snapshot v32 ergänzt die Ersetzung von Kultur-Talentwahlen durch
  gültige Kulturvarianten (ADR 0049). v31 ergänzte die paketgebundene Viertelzauberer-Grundlage
  und optionale Begabungsreferenzen. Snapshot v30 ergänzt Einzelbegabung sowie
  ersetzende Kulturzugänge und automatische Merkmale an Rassenvarianten.
  Snapshot v29 ergänzt quellgebundene
  Talentwahlen aktiver Kulturvarianten. Snapshot v28 ergänzt typisierte waffenlose Stilboni und Wirkungen
  der ausdrücklich gewählten SF-Variante. Snapshot v27 ergänzt ausdrücklich gewählte
  Varianten von Ersatzverbilligungszielen und exklusive Varianten einer einzelnen
  SF-Kenntnis. Snapshot v26 bindet übertragbare
  SF-Verbilligungen an geprüfte Ersatzziele. Snapshot v25 erlaubt bei belegten
  Altersgrundgruppen eine freie Alterswahl ohne feste Obergrenze.
  Snapshot v24 ergänzt kontextgebundene Grundausrüstung,
  freiwillige Einzelwahlen und Besitzwahl-Ersetzungen durch Berufsvarianten.
  Snapshot v23 bindet die zweite Fremdsprache und
  den zusätzlichen Mutterschriftbonus eines Pflichtprofils an die Basiswahlen.
  Snapshot v22 ergänzt regionale Sprachauswahl und
  unabhängige Mutterschrift. Snapshot v21 bindet die Weihe und ihre drei
  automatischen Merkmale an den gemeinsamen Grundberuf. Snapshot v20 bindet Merkmalshinweise und
  Sprachbegabung an ihre Katalogdefinitionen. Snapshot v19 bindet Besonderen Besitz
  an einen gestuften Vorteil und eine gemeinsame Professionswahl. Snapshot v18 ergänzt Grundausrüstung
  mit Mengen und abhängigen Gegenstandswahlen. Snapshot v17 ergänzt quellgebundene
  Fremdsprachen- und Schriftwahlen. Snapshot v16 ergänzt Punktmerkmale und automatische
  Merkmalsalternativen; v15 enthält Talentwahl und Quellbonusumverteilung.
  Snapshot v14 ergänzt alternative SF-Angebote, benannte
  Ausprägungen und Reisebelege. Snapshot v13 enthält quellengebundene
  Kontextoptionen für parametrisierte Paketangebote. Snapshot v12 ergänzt quelllokale
  SF-Ersetzungen und Entfernungen mit exakten Vorfahrenzielen. Schema v11 enthält
  den Handwerker-Teilpfad und Wahlgruppenausschlüsse; v10 bindet parametrisierte
  Paketvergaben an stabile lokale IDs und Ausschlussbezüge. Schema v9 enthält
  SF-Wirkungen, Erwerbsstaffeln und explizite Aufenthaltsvoraussetzungen. Die
  Versionen 7 bis 31 sind lesbar. Schema v7 umfasst auch Tier-, Ausbildungs-, Fähigkeits-,
  Vertrauten- und gemeinsame Tierregelverträge; individuelle Begleiter folgen CORE-004.
- `rule-engine` wertet einen Heldenentwurf rein und deterministisch gegen ein
  unveränderliches Regelpaket aus. Es erzeugt kanonische Berechnungen,
  Buchungen, Prüfergebnisse und den abgeleiteten Heldenstatus. Ein separater
  Abgleich bereinigt bei Rücksprüngen ausschließlich strukturell ungültige
  Folgeentscheidungen und liefert dazu einen typisierten Bericht.
  Merkmalgebundene Gaben werden aus ihrer aktuellen Bindung neu aufgebaut;
  mehrere Quellen derselben Gabe vervielfachen den Startwert nicht. Nach
  Bindungsverlust bleiben eigene Steigerungen inaktiv und ohne AP-Buchung
  erhalten; die Rückkehr reaktiviert sie. Freie Aktivierungsbuchungen sind
  unzulässig, das Maximum folgt der höchsten Probeeigenschaft plus 3.
  Historische Gaben ohne Merkmalsbindung bleiben erhalten; dafür wird kein
  neuer Regeldatenvertrag eingeführt.
- `hero-document` projiziert eine im Speicher gebundene Heldendatei und ihr
  Regelpaket rein in den Druckvertrag v1. Der begleitende Engine-Nachweis
  trennt berechnete Werte, fehlende Grundlagen und beanstandete Ergebnisse.
  Keine Dateien, Uhrzeit, Renderer oder Rücksprungbereinigung; öffentliche
  Drucktypen stehen in `contracts`.
- `hero-pdf` erzeugt aus dem Druckvertrag PDF-Bytes mit dem gepinnten Typst.
  Ressourcen, temporäre Aufträge, Abbruch und Fehler bleiben vom reinen
  Projektions-Crate getrennt. Keine Fachberechnung und keine Druckeraufrufe.
- `hero-print` stellt PDF-Seiten unter Windows dar, speichert vorhandene Bytes
  atomar und übergibt bestätigte Druckaufträge über PrintDlgEx/GDI. Der Dienst
  berechnet keine Fachwerte und erzeugt keine neuen PDF-Inhalte.
- `hero-file` kapselt die strikte Heldendateihülle, deterministische
  JSON-Serialisierung und reine In-Memory-Migrationen. Dateisystemzugriffe
  gehören nicht in dieses Crate.

Der Tauri-Anwendungskern unter `apps/desktop/src-tauri` verwendet ausschließlich
die öffentlichen Verträge und enthält keine parallelen Fachtypen.
