# Rust-Fachmodule

- `domain` enthält den plattformunabhängigen Heldenentwurf und seine fachlichen
  Grundtypen. Berechnungen und Regelpaketauflösung gehören nicht in dieses Crate.
- `contracts` bündelt öffentliche Transporttypen und erzeugt daraus die
  versionierten TypeScript-Verträge.
- `rule-data` definiert Regeldaten- und Regelpaketverträge sowie die daraus
  erzeugten JSON-Schemas. Snapshot v78 ergänzt [Wahre Namen und Bannkreise](../docs/adr/0096-wahre-namen-und-bannkreise.md). Snapshot v77 ergänzt [Gildenwechsel, Kampfstile und Nachteile](../docs/adr/0095-gildenwechsel-und-nachteile.md). Snapshot v76 unterstützt [alternative Merkmalskenntnisse](../docs/adr/0094-alternative-merkmalskenntnis.md). Snapshot v75 ergänzt [Punktvorteile und Kampfsonderfertigkeiten](../docs/adr/0093-punktvorteile-und-kampfsonderfertigkeiten.md). Snapshot v74 prüft [Besitz und Unterricht in Pflichtprofilen](../docs/adr/0092-pflichtprofile-und-lernkosten.md). Snapshot v73 erlaubt eine [persönliche Aufnahmefrage](../docs/adr/0091-persoenliche-aufnahmefrage.md). Snapshot v72 prüft [Objektrituale mit Bindung](../docs/adr/0090-ritual-mit-bindung.md). Snapshot v71 erlaubt [Ritualunterricht ohne Verpflichtung](../docs/adr/0089-ritualunterricht-ohne-verpflichtung.md). Snapshot v70 verbindet [Tiergestalt und Zauberwahl](../docs/adr/0088-tiergestalt-und-gastunterricht.md) und begrenzt den Gastunterricht. Snapshot v69 unterstützt [unterschiedliche Talentboni und Fremdunterricht](../docs/adr/0087-talentwahl-und-fremdunterricht.md). Snapshot v68 trennt [Schulkleidung und Aufnahmebedingungen](../docs/adr/0086-schulkleidung.md). Snapshot v67 ergänzt [zwei Fremdsprachen und Gastunterricht](../docs/adr/0085-zwei-fremdsprachen-und-gastunterricht.md). Snapshot v66 erweitert [Kulturzugang und Lehrlisten](../docs/adr/0084-kulturvarianten-und-lehrliste.md). Snapshot v65 verbindet [Aufnahme und Verpflichtungen](../docs/adr/0083-aufnahme-und-verpflichtungen.md). Snapshot v64 ergänzt [Schriftwahl und Startgeld](../docs/adr/0082-schriftwahl-und-startgeld.md). Snapshot v63 ergänzt [Gastunterricht und schulische Hinweise](../docs/adr/0081-gastunterricht.md). Snapshot v62 ergänzt [Verpflichtungswahl und Meisterhandwerk](../docs/adr/0080-verpflichtungswahl.md). Snapshot v61 ergänzt [Vorurteilsgruppen](../docs/adr/0079-vorurteilsgruppen.md). Snapshot v60 ergänzt [früheren Unterricht und Fremdsprachenwahl](../docs/adr/0078-frueherer-unterricht.md). Snapshot v59 ergänzt [Aufnahmeprüfung und Abschlussjahrgang](../docs/adr/0077-lehrplan.md). Snapshot v58 ergänzt [Fremdunterricht und Selbststudium](../docs/adr/0076-fremdunterricht.md). Snapshot v57 ergänzt die [Lehrfreigabe](../docs/adr/0075-lehrfreigabe.md). Snapshot v56 ergänzt [Lehrliste, Kodex und Tiergestalt](../docs/adr/0074-lehrliste-und-tiergestalt.md). Snapshot v55 ergänzt [Aufnahme und Ausrüstungsbudget](../docs/adr/0073-aufnahme-und-ausruestungsbudget.md). Snapshot v54 ergänzt den [Bordunterricht](../docs/adr/0072-bordunterricht.md). Snapshot v53 ergänzt die [Lernerschwernis](../docs/adr/0071-lernerschwernis.md) für reguläre Schulen. Snapshot v52 ergänzt die [Aufnahmeordnung](../docs/adr/0070-aufnahmeordnung.md) einer regulären Schule. Snapshot v51 verbindet die [reguläre Lehre](../docs/adr/0069-regulaere-lehre.md) mit einem Ausbildungszweig. Snapshot v50 verknüpft einen Nachteil mit
  [doppelten Lernkosten](../docs/adr/0067-doppelte-lernkosten.md) für ausgewählte
  magische Sonderfertigkeiten. Snapshot v49 ergänzt den
  [Unterricht in Bann- und Schutzkreisen](../docs/adr/0066-kreisunterricht.md).
  Snapshot v48 ergänzt die
  [Schmerzschule und vereinbarte GP](../docs/adr/0065-schmerzschulordnung.md).
  Snapshot v47 verknüpft die
  [Wandelschule](../docs/adr/0064-wandelschulordnung.md) mit Tierverboten,
  persönlichem Unterricht, Bindung und Kleidung. Snapshot v46 verknüpft die
  [Schulordnung](../docs/adr/0063-schulordnung.md) mit dem Abschlussjahr,
  zwei Bindungen und einem Ritual. Snapshot v45 definiert die
  [Grenzen bei der Erschaffung](../docs/adr/0062-erschaffungsgrenzen.md).
  Snapshot v44 beschreibt die [gemeinsame
  Akademielehre](../docs/adr/0061-akademielehre.md). Snapshot v43 verbindet Spruchmerkmale und den
  [Ritualunterricht](../docs/adr/0060-ritualunterricht.md) mit dem Lehrplan.
  Snapshot v42 ergänzt den Unterricht des Konzils,
  die Unfähigkeit für eine Talentgruppe und die Lernregel für Hexalogien
  ([ADR 0059](../docs/adr/0059-konzilslehre.md)). Snapshot v41 enthält den Lehrplan ab einem
  Ereignis und Merkmale für das Selbststudium
  ([ADR 0058](../docs/adr/0058-elementarschule.md)). Snapshot v40 trennt gemeinsamen Unterricht
  von erst später verfügbaren Sprüchen und benennt die Adressaten einer
  Verpflichtung ([ADR 0057](../docs/adr/0057-gemeinsame-lehre.md)). Snapshot v39 trennt Vorbildung und Abschluss
  nach der Flucht und bindet den Lehrkanon sowie den Geltungsbereich
  eines Nachteils ([ADR 0056](../docs/adr/0056-schmerzschule.md)). Snapshot v38 ergänzt gebundene Tiergestalten,
  persönliche Voraussetzungen und bedingten Unterricht
  ([ADR 0055](../docs/adr/0055-wandelschule.md)). Snapshot v37 ergänzt historische Abschlüsse,
  Kulturzugang und Lehre ([ADR 0054](../docs/adr/0054-historische-ausbildung.md)).
  Snapshot v36 bindet die abweichende Repräsentation
  einzelner Startzauber an eine feste Vergabe oder Wahloption
  ([ADR 0053](../docs/adr/0053-fremde-startzauber.md)).
  Snapshot v35 beschreibt magische Ausbildungen,
  Zauberwerte und belegpflichtige Käufe
  ([ADR 0052](../docs/adr/0052-magische-ausbildung.md)).
  Snapshot v34 bindet Merkmalskenntnisse
  an eigenständige Sonderfertigkeiten und erlaubt gekoppelte Ausbildungswahlen
  ([ADR 0051](../docs/adr/0051-merkmalskenntnisse.md)).
  Snapshot v33 beschreibt Sprachprofile
  von Kulturen und Lehrsprachen von Professionen einschließlich ihrer Varianten
  ([ADR 0050](../docs/adr/0050-sprachprofile-und-lehrsprachen.md)).
  Snapshot v32 ergänzt die Ersetzung von Kultur-Talentwahlen durch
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
  Versionen 7 bis 57 sind lesbar. Schema v7 umfasst auch Tier-, Ausbildungs-, Fähigkeits-,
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
  Drucktypen stehen in `contracts`. Das optionale Feld `zauber` übergibt
  aktive Formeln mit Hausstatus, Probe, Repräsentation, Spalte und ZfW.
  Bei Figuren ohne bekannte Formeln fehlt die Liste wie bisher.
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
