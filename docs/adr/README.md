# Architecture Decision Records

Architekturentscheidungen werden als fortlaufend nummerierte ADRs dokumentiert.
Ein akzeptiertes ADR wird nicht nachträglich umgedeutet; eine Änderung erhält ein
neues ADR, das die vorherige Entscheidung ersetzt.

| ADR                                                        | Status     | Entscheidung                                                                 |
| ---------------------------------------------------------- | ---------- | ---------------------------------------------------------------------------- |
| [0001](0001-desktop-stack.md)                              | akzeptiert | Tauri, React/Vite, TypeScript und Rust                                       |
| [0002](0002-repository-grenzen.md)                         | akzeptiert | Getrennte Repositories für Code und private Regeldaten                       |
| [0003](0003-rechte-und-veroeffentlichung.md)               | akzeptiert | Private Entwicklung und Veröffentlichungssperre für Regeldaten               |
| [0004](0004-workspace-und-runtime-versionen.md)            | akzeptiert | Strukturierter Workspace, feste Laufzeiten und EXE-Build ohne Installer      |
| [0005](0005-qualitaetsgates-und-ci.md)                     | akzeptiert | Verbindlicher Gesamtcheck und private Windows-CI                             |
| [0006](0006-rust-domain-und-typescript-vertraege.md)       | akzeptiert | Rust-Domänenkern und generierte TypeScript-Verträge                          |
| [0007](0007-regeldatenvertraege-und-schema-snapshot.md)    | akzeptiert | Rust-generierte Regeldatenschemas und privater Snapshot                      |
| [0008](0008-regelpaketvertrag-und-determinismus.md)        | akzeptiert | Versionierter Regelpaketvertrag und deterministischer privater Build         |
| [0009](0009-heldendateiformat-und-migrationen.md)          | akzeptiert | Strikte Heldendateihülle mit Paketbindung und expliziten Migrationen         |
| [0010](0010-deterministische-regel-engine.md)              | akzeptiert | Reine kanonische Regelauswertung und abgeleiteter Heldenstatus               |
| [0011](0011-konformitaetsvertraege.md)                     | akzeptiert | Schema- und Paketformat v2 für die vollständige Fachkonformität              |
| [0012](0012-private-fachkonformitaet.md)                   | akzeptiert | Private ausführbare Suite für alle 172 Fachfälle                             |
| [0013](0013-abgleich-abhaengiger-folgeentscheidungen.md)   | akzeptiert | Sichtbarer Abgleich strukturell ungültiger Folgeentscheidungen               |
| [0014](0014-wizard-shell-und-regelpaket-laufzeit.md)       | akzeptiert | Externes Regelpaket und schreibgeschützte Wizard-Shell                       |
| [0015](0015-atomare-heldenspeicherung.md)                  | akzeptiert | Atomare Speicherung, Einzelsicherung und bewusste Wiederherstellung          |
| [0016](0016-bearbeitbarer-referenzwizard.md)               | akzeptiert | Reine Wizard-Anwendungsschicht für den bearbeitbaren Referenzpfad            |
| [0017](0017-reproduzierbare-v01-abnahme.md)                | akzeptiert | Abnahmematrix, Invarianten und isolierte echte Windows-E2E-Prüfung           |
| [0018](0018-sicherer-hld-import.md)                        | akzeptiert | Sicherer HLD-Import und eigenständiger editierbarer Altbestand               |
| [0019](0019-synthetischer-hld-fixture-korpus.md)           | akzeptiert | Synthetischer, reproduzierbarer und datenschutzsicherer HLD-Testbestand      |
| [0020](0020-private-windows-auslieferung.md)               | akzeptiert | Private Komplettpaketierung als Offline-NSIS und portables ZIP               |
| [0021](0021-vollstaendiger-talentkatalog.md)               | akzeptiert | Vollständiger weltlicher Talentkatalog mit eigenständigem Inventar           |
| [0022](0022-vollstaendiger-zauberkatalog.md)               | akzeptiert | Vollständiger LC2-Katalog mit typisierten Werten und belegten Kurzregeln     |
| [0023](0023-vollstaendiger-liturgiekatalog.md)             | akzeptiert | LL2-Liturgiekatalog, Kultprofile und Schema v5                               |
| [0024](0024-vollstaendiger-ritualkatalog.md)               | akzeptiert | WdZ2-/WdA2-Ritualkatalog, Anwendungsphasen und Schema v6                     |
| [0029](0029-tierkatalog-und-schema-v7.md)                  | akzeptiert | Tier-, Ausbildungs- und Vertrautenkatalog, Einheiten und Schema v7           |
| [0030](0030-freie-rkp-auswahl.md)                          | akzeptiert | Freie RKP-Auswahl, revisionsgebundene Vorschau und konkrete Freigaben        |
| [0031](0031-sonderfertigkeiten-und-schema-v9.md)           | akzeptiert | SF-Wirkungen, Erwerbsstaffeln, Schema v9 und Heldendatei v6                  |
| [0033](0033-handwerker-referenzpfad-und-schema-v11.md)     | akzeptiert | Vollständiger Handwerker-Teilpfad, Pflichtwahlen und Schema v11              |
| [0034](0034-talentkampfwerte-und-aufteilung.md)            | akzeptiert | Explizite AT-/PA-Aufteilung und getrennte Kampftabellen                      |
| [0035](0035-quelllokale-paket-sf-aenderungen.md)           | akzeptiert | Quelllokale SF-Ersetzungen und Entfernungen mit Schema 12                    |
| [0036](0036-lokale-mcp-steuerung.md)                       | akzeptiert | Lokale MCP-Werkzeuge an derselben Heldensitzung mit Vorschau und Revision    |
| [0037](0037-kontextgebundene-paket-sf-auswahl.md)          | akzeptiert | Quellengebundene Kontextwahl für Paket-SF mit Schema 13                      |
| [0041](0041-sprach-und-schriftgebundene-paketwahl.md)      | akzeptiert | Quellgebundene Fremdsprachen und abhängige Schriftwahlen mit Schema 17       |
| [0042](0042-grundausruestung-mit-mengen-und-wahlen.md)     | akzeptiert | Paketgrundausrüstung mit Mengen und abhängigen Wahlen in Schema 18           |
| [0043](0043-besitzwahl-mit-vorteil.md)                     | akzeptiert | Vorteilsgebundene Besitzwahl mit Variantenerweiterung und Freigabe           |
| [0044](0044-exklusive-sf-varianten-und-ersatzwahl.md)      | akzeptiert | Ausdrückliche Ausprägung einer Ersatzverbilligung und exklusive SF-Varianten |
| [0045](0045-waffenlose-stilboni-und-variantenwirkungen.md) | akzeptiert | Variantenabhängige waffenlose Stilboni und gemeinsame AT-/PA-Berechnung      |
| [0046](0046-kulturvarianten-talentwahlen.md)               | akzeptiert | Quellgebundene Talentwahlen aktiver Kulturvarianten mit Schema 29            |
| [0047](0047-einzelbegabung-und-rassenvarianten.md)         | akzeptiert | Einzelbegabung und ersetzende Rassenvarianten mit Schema 30                  |
| [0047](0047-oeffentliche-testverteilung.md)                | akzeptiert | Begrenzter öffentlicher Testerdownload und private Quellen                   |
| [0048](0048-sichere-abhaengigkeiten.md)                    | akzeptiert | Sicherheitsupdates und geprüfte Abhängigkeiten für Anwendung und Tests       |
| [0048](0048-viertelzauberer-grundlage.md)                  | akzeptiert | Viertelzauberer-Grundlage und Begabungsoptionen mit Schema 31                |
| [0049](0049-kulturwahl-ersetzungen.md)                     | akzeptiert | Ersetzung von Kultur-Talentwahlen durch Varianten mit Schema 32              |
| [0049](0049-testversion-0-1-1.md)                          | akzeptiert | Neue Testausgabe mit aktuellen Abhängigkeiten und unveränderten Regelquellen |
| [0050](0050-sprachprofile-und-lehrsprachen.md)             | akzeptiert | Kultursprachprofile und Lehrsprachen der Ausbildung mit Schema 33            |
| [0051](0051-merkmalskenntnisse.md)                         | akzeptiert | Merkmalskenntnisse und gekoppelte Ausbildungswahlen mit Schema 34            |
| [0052](0052-magische-ausbildung.md)                        | akzeptiert | Magische Ausbildung und Erwerbsbelege mit Schema 35                          |
| [0053](0053-fremde-startzauber.md)                         | akzeptiert | Repräsentation einzelner Startzauber mit Schema 36                           |
| [0054](0054-historische-ausbildung.md)                     | akzeptiert | Historische Ausbildung und Lehrangebot mit Schema 37                         |
| [0055](0055-wandelschule.md)                               | akzeptiert | Wandelschule und getrennte Tiergestalten                                     |
| [0056](0056-schmerzschule.md)                              | akzeptiert | Abschluss nach der Flucht und Unterricht einer gildenlosen Schule            |
| [0057](0057-gemeinsame-lehre.md)                           | akzeptiert | Gemeinsamer Unterricht und zeitliche Grenzen eines Schulzweigs               |
| [0058](0058-elementarschule.md)                            | akzeptiert | Unterricht nach dem Umsturz und Selbststudium in Rashdul                     |
| [0059](0059-konzilslehre.md)                               | akzeptiert | Konzilslehre und optionale Lernkosten für Hexalogien                         |
| [0060](0060-ritualunterricht.md)                           | akzeptiert | Ritualunterricht und freiwillige Merkmale am Konzil                          |
| [0061](0061-akademielehre.md)                              | akzeptiert | Gemeinsame Lehrregeln mit schulabhängigen Ausnahmen                          |
| [0062](0062-erschaffungsgrenzen.md)                        | akzeptiert | Eigenschaftsgrenzen und gemeinsames Kontingent für Talentsteigerungen        |
| [0063](0063-schulordnung.md)                               | akzeptiert | Schulordnung und Abschlussjahr                                               |
| [0064](0064-wandelschulordnung.md)                         | akzeptiert | Tierwahl und persönlicher Unterricht der Wandelschule                        |
| [0065](0065-schmerzschulordnung.md)                        | akzeptiert | Abschluss nach der Flucht und Vereinbarung über den GP-Wert                  |
| [0066](0066-kreisunterricht.md)                            | akzeptiert | Kauf eines verbilligten Kreises bei bereits bekannter Grundform              |
| [0067](0067-doppelte-lernkosten.md)                        | akzeptiert | Doppelte Lernkosten durch einen magischen Nachteil                           |
| [0068](0068-talentvoraussetzungen.md)                      | akzeptiert | Talentvoraussetzungen bei Paketvergabe und eigenem Erwerb                    |
| [0069](0069-regulaere-lehre.md)                            | akzeptiert | Reguläre Akademielehre ohne Zeitgrenzen                                      |
| [0070](0070-aufnahmeordnung.md)                            | akzeptiert | Aufnahme und Verpflichtungen einer regulären Schule                          |
| [0071](0071-lernerschwernis.md)                            | akzeptiert | Lernerschwernis nach Zaubermerkmal                                           |
| [0072](0072-bordunterricht.md)                             | akzeptiert | Bordunterricht und erster Abschlussjahrgang                                  |
| [0073](0073-aufnahme-und-ausruestungsbudget.md)            | akzeptiert | Aufnahme und zweckgebundenes Ausrüstungsbudget                               |
| [0074](0074-lehrliste-und-tiergestalt.md)                  | akzeptiert | Verbindliche Lehrliste, Schulkodex und einzelne Tiergestalt                  |
| [0075](0075-lehrfreigabe.md)                               | akzeptiert | Einzelentscheidung zum Unterricht nach Verbreitung und Lehrformel            |
| [0076](0076-fremdunterricht.md)                            | akzeptiert | Unterricht in fremder Repräsentation und Selbststudium je Formel             |
| [0077](0077-lehrplan.md)                                   | akzeptiert | Aufnahmeprüfung und Lehrplan ab einem Abschlussjahr                          |
