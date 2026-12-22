# Roadmap

Diese Roadmap beschreibt stabile Ergebnisse und Abnahmekriterien. Konkrete
Arbeitsschritte und ihr aktueller Status werden ausschließlich in [TODO.md](TODO.md)
geführt.

## Produktziel

Eine lokale, offline nutzbare Desktop-Anwendung, die DSA-4.1-Helden
nachvollziehbar und reproduzierbar erschafft. Rust enthält die gesamte Fachlogik;
die Oberfläche übermittelt Entscheidungen und stellt den resultierenden Zustand
sowie Prüfergebnisse dar.

Der fertige Held soll außerdem als klassisches, gut lesbares und
tintensparendes Heldendokument vorgeschaut, als PDF gespeichert und gedruckt
werden können.

Der erste nutzbare Schnitt bildet einen nichtmagischen Helden über den Pfad
`mittellaender` → `mittellaendische-staedte` → `handwerker-handwerkerin` ab.

## M0 – Projektfundament

**Status:** abgeschlossen.

**Ziel:** Saubere Repository-Grenzen, verbindliche Architektur und eine
reproduzierbare Entwicklungsbasis.

**Abhängigkeiten:** keine.

**Abschlusskriterien:**

- Code und private Regeldaten sind getrennt versioniert.
- Roadmap, operative TODO-Liste und Architekturentscheidungen sind vorhanden.
- Tauri-/React-/Rust-Workspace startet auf Windows.
- TypeScript- und Rust-Qualitätsgates laufen über dokumentierte Befehle.
- Lokale Daten, PDFs, Buildartefakte und generierte Regelpakete sind von Git
  ausgeschlossen.

## M1 – Verträge und Regeldaten-Pipeline

**Status:** abgeschlossen.

**Ziel:** Versionierte, validierbare und deterministisch erzeugbare Datenverträge.

**Abhängigkeiten:** M0.

**Abschlusskriterien:**

- Heldendatei und Regelpaket besitzen explizite Format- beziehungsweise
  Schemaversionen.
- Rust-Domänentypen und die TypeScript-Verträge können nicht still
  auseinanderlaufen.
- YAML-Regeldaten werden gegen ein Schema geprüft.
- Der YAML→JSON-Build ist deterministisch und erzeugt Manifest, Paketversion,
  Schemaversion und Prüfsumme.
- IDs sind eindeutig; Referenzen sind gültig oder ausdrücklich `ausstehend`.

## M2 – Domänenkern

**Status:** abgeschlossen.

**Ziel:** Deterministische Regel-Engine ohne Abhängigkeit von der Oberfläche.

**Abhängigkeiten:** M1; die Formalisierung der Regeldaten kann parallel laufen.

**Abschlusskriterien:**

- Entwurfszustand, GP-/AP-Konten und Paketvererbung sind implementiert.
- Berechnungen, Rundung, Validierung und Prüfschweregrade entsprechen der
  Fachspezifikation.
- Rücksprünge berechnen abhängige Werte neu und verwerfen ungültige
  Folgeentscheidungen sichtbar.
- Gleiche Eingaben mit demselben Regelpaket liefern dasselbe fachliche Ergebnis.
- Formatmigrationen für Heldendateien besitzen Tests.

## M3 – Heldenerstellung

**Status:** abgeschlossen.

**Ziel:** Vollständiger, verständlicher zwölfstufiger Erstellungsablauf.

**Abhängigkeiten:** M2 und vollständig formalisierte Daten des Referenzpfads.

**Abschlusskriterien:**

- Der Wizard unterstützt Vorwärts- und Rücknavigation sowie persistente
  Entwürfe.
- Schrittstatus, GP-/AP-Salden, Warnungen, Fehler und Freigabebedarf sind sichtbar.
- Fehler verhindern den Abschluss, beschädigen oder verlieren den Entwurf aber
  nicht.
- Der Referenzheld durchläuft alle zwölf Schritte und wird regelkonform
  abgeschlossen.

Mit `UI-004` umgesetzt und geprüft: neue Eigenschaftsfelder mit dem
Mindestwert vorbelegen und per Pfeilen den vollständigen zulässigen Bereich
erreichbar machen. Eigenschafts- und SO-Grenzen werden getrennt behandelt;
vorhandene Eingaben bleiben erhalten. Die konkreten Abnahmekriterien stehen
in [TODO.md](TODO.md#bedienkorrektur-eigenschaften-ui-004).

Die priorisierte Fehlerkorrektur `UI-005` ist implementiert: Das Programm
muss über X und Alt+F4 zuverlässig schließen und dabei offene Eingaben sowie
ungespeicherte Heldendaten schützen. Die Windows-Tastaturprobe ist erfolgreich; die direkte Maus-/Dateidialogabnahme
bleibt technisch eingeschränkt. Details stehen in
[TODO.md](TODO.md#fehlerkorrektur-programm-schließen-ui-005).

Die Nachbesserung `UI-006` ergänzt Augenfarbe, Haarfarbe und Größe direkt bei den
jeweiligen Würfelfeldern. Die Ergebnisanzeige verwendet die aktuelle
Rust-Vorschau und blendet überholte Ergebnisse bei Änderungen aus. Prüfstand:
[TODO.md](TODO.md#ergebnisanzeige-bei-aussehenswürfen-ui-006).

Mit `UI-007` zeigt der Wizard offene Pflichtwahlen als „Auswahl offen“ an.
Eindeutig vorgegebene Punkte übernimmt er direkt bei der Wahl. Frei
verteilbare Punkte lassen sich weiterhin einzeln eingeben.

Mit `UI-008` genügt bei bereits enthaltener Ortskenntnis die Wahl oder
Benennung des Orts. Bei einem eigenen Erwerb bleibt der Lernbeleg erforderlich.

Mit `UI-010` bietet der Schritt „Persönlichkeit“ einen lokalen Namensgenerator.
Die Kultur liefert die erste Stilauswahl. Alle Vorschläge sind optional und
lassen sich nach der Auswahl im Namensfeld ändern.

## M4 – Lokale Daten und Altimport

**Status:** abgeschlossen.

**Ziel:** Sichere lokale Speicherung und ein ausschließlich lesender Import der
historischen Helden-Software.

**Abhängigkeiten:** M2; die UI-Integration folgt M3.

**Abschlusskriterien:**

- Eigene UTF-8-JSON-Heldendateien werden atomar gespeichert und wieder geöffnet.
- Vor dem Ersetzen einer gültigen Datei wird eine Sicherung angelegt.
- `helden.zip.hld` wird ohne Änderung der Quelle gelesen.
- Herkunft, Prüfsumme und nicht abgebildete Inhalte erscheinen im Importbericht.
- Archiv- und XML-Grenzen verhindern Pfadtraversal, externe Entitäten und
  unbeschränkten Ressourcenverbrauch.

## M5 – Private v0.1

**Status:** abgeschlossen.

**Ziel:** Privat nutzbarer und reproduzierbarer Windows-Build.

**Abhängigkeiten:** M0 bis M4.

**Abschlusskriterien:**

- Ein frischer Checkout lässt sich mit dokumentierten Befehlen bauen und testen.
- Der Referenzheld kann erstellt, geschlossen, geöffnet und identisch validiert
  werden.
- Automatisierte Fach-, Schema-, Integrations- und UI-Abnahmetests sind grün.
- Backup-, Wiederherstellungs- und bekannte Fehlerfälle sind dokumentiert.
- Keine persönlichen Daten oder nicht freigegebenen Regeldaten sind in Git oder
  einem veröffentlichbaren Build enthalten.

## M6 – Vollständige Katalogbasis

**Status:** abgeschlossen.

Die weltlichen Talente, der LC2-Zauberkatalog, der LL2-Liturgiekatalog und der
WdZ2-/WdA2-Ritualkatalog sind innerhalb ihrer festgelegten Quellen vollständig
erfasst und abgenommen. DATA-005D umfasst 312 Rituale und Zeichen mit
122 Varianten, Schema v6 und Paket `0.2.0-alpha.3`. Beide Gesamtchecks,
172 Fachfälle, neue Ritualprüfungen und sieben Windows-Szenarien sind bestanden.
DOC-001 hat anschließend Vorlagenabgleich und Rendererprobe abgeschlossen;
DOC-002 hat die reine Rust-Druckprojektion und generierten Verträge abgenommen.
DOC-003 hat den A4-PDF-Dienst abgenommen. DOC-004 ist implementiert; seine native
Druckdialogabnahme bleibt technisch blockiert. DATA-006 wurde unabhängig freigegeben
und mit Schema v7 sowie Paket `0.2.0-alpha.4` abgenommen.

**Ziel:** Die privaten Regeldaten über den v0.1-Referenzausschnitt hinaus zu
vollständigen, quellenbelegten Katalogen ausbauen.

**Abhängigkeiten:** M1 und die abgeschlossene private v0.1.

**Abschlusskriterien:**

- Der weltliche Talentkatalog aus WdS/WdH ist vollständig formalisiert.
- Zauber, Liturgien und Rituale besitzen jeweils ein verbindliches
  Quelleninventar und vollständige private Regeldaten.
- Jeder Katalog besitzt eigene Vollständigkeits-, Referenz- und
  Determinismusprüfungen.
- Abhängigkeiten zu noch nicht vollständigen Katalogen bleiben typisiert und
  quellenbelegt sichtbar.

## M7 – Druckbares Heldendokument

**Status:** in Arbeit; DOC-001 bis DOC-003 abgeschlossen.

Acht offizielle Blätter und 42 Seiten aus sechs isolierten JAR-Profilen sind
geprüft. Die private Feldmatrix ordnet 930 Vorlagenfelder 328 fachlichen
Identitäten zu und weist Datenlücken Folgeaufgaben zu. Typst 0.15.1 ist nach
erfolgreichem Vergleich mit WebView2 gewählt; Muster-PDFs und Desktop-Aufrufe
sind geprüft. Beide Gesamtchecks, 172 Fachfälle und sieben Windows-Szenarien
bleiben erfolgreich.

**Ziel:** Ein am Spieltisch nutzbarer A4-Heldenbogen mit Vorschau, PDF-Ausgabe
und Windows-Druck. Grundlage sind offizielle DSA-4.1-Dokumente und tatsächliche
Ausgaben der alten Helden-Software. Die gewählte Gestaltung ist klassisch,
vertraut, klar und tintensparend.

**Abhängigkeiten:** M3/M4 für das Grunddokument; vollständige Kampf- und
Ausrüstungsdaten für den Grundbogen sowie die jeweiligen M6-Kataloge und
individuellen Heldenzustände für Magie, Rituale und Liturgien.

**Abschlusskriterien:**

- Ein geprüftes Vorlageninventar und eine Feldmatrix weisen Inhalt und
  begründete Abgrenzungen nach.
- Alle vorgesehenen Abschnitte besitzen vollständige Werte oder ausdrücklich
  vorgesehene Schreibfelder; unbekannte Werte werden nicht als 0 ausgegeben.
- Vorschau, PDF und Druck zeigen denselben Dokumentstand; lange Inhalte
  setzen sich lesbar fort.
- Bekannte DSA-4.1-Altbestände werden über einen eigenen lesenden Adapter mit
  sichtbarer Herkunft ausgegeben.
- Feld-, PDF-, Layout- und Windows-Prüfungen sowie ein tatsächlicher
  A4-/Duplex-Probedruck sind bestanden.

Der [Druckplan](docs/plans/heldendokument.md) beschreibt die vertikalen Schritte
vom ersten Grunddokument bis zur vollständigen Abnahme. DOC-002 liefert den
versionierten Druckvertrag, vollständige Feldzuordnung und einen unabhängigen
Auswertungsnachweis. 15 neutrale und drei private Projektionsprüfungen, beide
Gesamtchecks, 172 Fachfälle und sieben Windows-Szenarien bestehen.
DOC-003 ergänzt den offline arbeitenden PDF-Dienst mit Layoutversion 1,
generierten Optionen und Fehlern sowie gepinnten Rendererressourcen.
149 Felder und 112 Musterseiten sind fachlich beziehungsweise visuell geprüft.
Die Stammdaten enthalten eine Zeichenfläche für Bild oder Wappen. Der
Besitzbogen unterscheidet bekannte Einzelmengen von fehlenden Mengenangaben.
Installer und portable Ausgabe erzeugen mit ihren Ressourcen bytegleiche PDFs.
DOC-004 ist implementiert; die native Druckdialogabnahme bleibt offen. DATA-006
ist mit 413 Katalogeinträgen, 45 Varianten, Quellenprüfung und neun erfolgreichen
Windows-Szenarien abgenommen. Individuelle Begleiter und Vertraute gehören
verbindlich zu M7: Als Nächstes liefern DOC-005/006 die gemeinsamen Zustände,
CORE-004/UI-003 ergänzen Verwaltung und DOC-008 die Bögen. QA-004 nimmt auch
Begleiter ab; M7 und die Papierabnahme bleiben offen.

`DATA-007` ergänzt als eigenen, begrenzten Katalogschritt die erste Gruppe von
sechs Sonderfertigkeiten und fünf erforderlichen Abhängigkeiten. Schema 9 und
Heldendatei 6 tragen die tatsächlich ausgeführte Erwerbs- und Wirkungsmechanik;
der private Integrationsnachweis benennt verbleibende Parameterbindungen und
beschreibende Spielregeln. Dies ist keine vollständige Freigabe des
Sonderfertigkeits- oder RKP-Katalogs. Der operative Prüfstand steht in der TODO.

## Spätere Meilensteine

- Weitere Rassen-, Kultur- und Professionspfade
- Steigerung nach der Heldenerstellung
- Kompakt- und gruppenbezogene Spielleiterbögen
- Community-Distribution nach abgeschlossener Rechte- und Lizenzklärung

## Nicht Bestandteil von v0.1

- Rückexport in das historische HLD-Format
- Cloud-Synchronisierung oder Benutzerkonten
- Kampf- oder Spielsitzungsfunktionen
- Kompatibilität mit den historischen Plugin-Schnittstellen
- Öffentliche Verteilung der aus DSA-Publikationen abgeleiteten Regeldaten

## Freie Auswahl von Rasse, Kultur und Profession

Der [RKP-Umsetzungsplan](docs/plans/freie-rkp-auswahl.md) erweitert den bisherigen
Referenzpfad auf das vollständige WdH3-Angebot. Er umfasst Varianten,
Pflichtprofile, Paketentscheidungen, Magie und Weihen sowie konkrete
Spielleiterfreigaben. Die Abnahme verlangt vollständige private Regeldaten und
je eigenständig wählbarem Eintrag einen geprüften Pfad; Suchlisten allein reichen
nicht aus. Freie Zusatzkäufe, AP-Steigerungen und weitere Professionen bleiben
spätere Arbeitspakete. Der operative Status steht unter `CORE-005` in der TODO.

Der aktuelle RKP-Prüfstand ist Schema 78 / alpha.112. Alpha.61 enthält den
Quellenabgleich der 725 Profile und zwölf zusätzliche Varianten. Alpha.62 ergänzt
die gemeinsame Magierausbildung samt 62 Varianten und übernimmt die modellierten
Startzauber in den Heldenentwurf. Alpha.63 ergänzt die Berechnung und
Eingabe der bislang offenen Merkmale dieses Grundprofils. Freigabepflichtige
Angaben sind an die konkrete Auswahl gebunden. Alpha.64 berechnet 50
Lehrsprachen in 48 Profilen und ergänzt 16 Sprachprofile für Kulturen und
Varianten. Alpha.65 schließt 88 offene Einträge zu Merkmalskenntnissen.
Die Wahlen und vergünstigten Käufe beeinflussen die Lernkosten der Zauber.
Alpha.66 schließt 19 weitere Angaben im Magierzweig. Der Assistent
unterscheidet ein Rabattangebot, einen ruhenden Erwerb und eine wirksame
Sonderfertigkeit. Für einzelne Ausbildungen ist ein Lernbeleg erforderlich.
Alpha.67 ergänzt 22 Vergaben in 13 Ausbildungen und berücksichtigt die
Repräsentation des einzelnen Spruchs bei Wahl, Steigerung und Kosten.
Alpha.68 ergänzt die [ehemaligen Magierschulen](docs/plans/historische-magierschulen.md)
in CORE-005. Drei Wege durch Ysilia sind bis zur Wiederöffnung geprüft.
Alpha.69 ergänzt Tuzak mit zwei üblichen Kulturen, persönlichem Zugang,
Schulnachteil, drei Tiergestalten und besonderem Lehrangebot.
Alpha.70 ergänzt Elburum mit zwei Abschlusswegen, persönlichen Bedingungen,
Geltungsbereich für Gesucht II und gildenlosem Unterricht.
Alpha.71 ergänzt den historischen dämonischen Zweig in Rashdul. Damit
sind alle vier ehemaligen Ausbildungswege mit Beispielen belegt.
Alpha.72 ergänzt den elementaren Zweig nach dem Umsturz 1021 BF,
die getrennte Wahl von Element, Wand und Aura-Rabatt sowie Selbststudium
und Steigerungen mit Start-AP. Der ältere Lehrplan ist unbelegt.
Alpha.73 ergänzt [alle sechs Zweige von Drakonia](docs/plans/drakonia.md).
Mit Alpha.74 sind die freiwilligen Merkmale der Schule, die Steigerung
der Ritualkenntnis, der Ritualkauf im Feuerzweig und Sumpfstrudel verfügbar.
Alpha.75 schließt den Einzelbeleg für die [gemeinsame Basis der
Standardmagier](docs/plans/standardmagier.md) ab. Die Prüfung umfasst
alle 55 Ausbildungswege. Alpha.76 ergänzt [Stubenhocker](docs/plans/stubenhocker.md)
mit Eigenschaftsgrenzen und einer gemeinsamen Talentwahl für beide
Gruppen. Alpha.77 ergänzt die [Einzelfreigabe für Ysilia](docs/plans/historische-magierschulen.md)
mit vier vollständigen Beispielen und dem Kauf des verbilligten Rituals.
Alpha.78 ergänzt die [Einzelfreigabe für Tuzak](docs/plans/historische-magierschulen.md#tuzak-im-assistenten)
mit drei vollständigen Figuren, den Grenzen der Tierwahl und dem
persönlichen Unterricht. Alpha.79 ergänzt die [Einzelfreigabe für Elburum](docs/plans/historische-magierschulen.md#elburum-im-assistenten).
Fünf vollständige Figuren decken beide Abschlusswege, beide Wahlzauber
und die Grenzjahre der Schule ab. Alpha.80 gibt die gemeinsame Akademiebasis
von [Rashdul und ihren historischen dämonischen Zweig](docs/plans/historische-magierschulen.md#rashdul-im-assistenten)
frei. Vier Figuren belegen den Abschluss vor dem Umsturz und den
optionalen Kauf des höheren Kreises. Alpha.81 ergänzt die Einzelfreigabe
für den [elementaren Zweig nach dem Umsturz](docs/plans/historische-magierschulen.md#elementarer-zweig-nach-dem-umsturz).
Die 108 Kombinationen von Element, Wand und Aura-Rabatt sowie acht
vollständige Figuren belegen die Erstellung mit und ohne Astralen Block.
Alpha.82 ergänzt die Einzelfreigabe für [Drakonia](docs/plans/drakonia.md)
mit der gemeinsamen Ausbildung und den sechs Zweigen. Die beiden
Talentwahlen im Erzzweig sind mit vollständigen Figuren belegt.
Alpha.83 ergänzt die gemeinsame Ausbildung in [Punin](docs/plans/punin.md)
und beide Pflichtzweige. Acht vollständige Figuren belegen die vier üblichen
Kulturen für jeden Zweig. Alpha.84 ergänzt die [Schule der Austreibung zu
Perricum](docs/plans/perricum.md) mit beiden Zauberwahlen und dem Zugang aus
Mittelländischen Städten. Alpha.85 ergänzt [Khunchom](docs/plans/khunchom.md)
mit sechs Abschlüssen und 168 Kombinationen in den drei üblichen Kulturen.
Alpha.86 ergänzt die [Sulman Al-Nassori](docs/plans/sulman.md) mit dem
ersten Abschluss 1029 BF, drei Kulturzugängen und eigenen Wahlmöglichkeiten.
Alpha.87 ergänzt die [Halle der Antimagie zu Kuslik](docs/plans/kuslik-antimagie.md)
mit sechs Abschlüssen und einem zweckgebundenen Ausrüstungsbudget.
Alpha.88 ergänzt die [Halle der Metamorphosen zu Kuslik](docs/plans/kuslik-metamorphosen.md)
mit sechs Abschlüssen, Tierart, Kodex und der verbindlichen Lehrliste.
Alpha.89 ergänzt die [Halle der Macht zu Lowangen](docs/plans/lowangen-macht.md)
mit neun Abschlüssen aus drei Kulturen und drei Sprachschwerpunkten.
Alpha.90 ergänzt die [Akademie der Verformungen zu Lowangen](docs/plans/lowangen-verformungen.md)
mit sechs Abschlüssen, Tierwahl und Unterricht in fremder Repräsentation.
Alpha.91 ergänzt die [Akademie des Magischen Wissens zu Methumis](docs/plans/methumis.md)
mit vier regulären Abschlüssen und zwei durch die Spielleitung bestätigten Ausnahmen.
Alpha.92 ergänzt die [Zauberschule des Kalifen zu Mherwed](docs/plans/mherwed.md).
Die Abnahme umfasst alle 36 Kombinationen aus Herkunft, Element und Zauberwahl.
Alpha.93 ergänzt die [Schule der variablen Form zu Mirham](docs/plans/mirham.md).
Der Assistent trennt die Ortsboni von der Ausbildung und berücksichtigt
die vier erschwerten Zaubermerkmale auch beim schelmischen Unterricht.
Alpha.94 ergänzt die [Schule der Beherrschung zu Neersand](docs/plans/neersand.md).
Das Abschlussjahr bestimmt das elfische Lehrangebot. Der Assistent
berechnet bei den beiden Schadenszaubern die Kosten für das Buchstudium.
Alpha.95 ergänzt die [Halle des Lebens zu Norburg](docs/plans/norburg.md).
Beide Kulturen, die Fremdsprache und der hexische Unterricht sind geprüft.
Alpha.96 ergänzt die [Akademie von Licht und Dunkelheit zu Nostria](docs/plans/nostria.md).
Der Assistent prüft die Verpflichtung, die beiden Berufe und die
Talente für Meisterhandwerk. Die Zauberwahl bestimmt das weitere Angebot.
Alpha.97 ergänzt die [Halle des Windes zu Olport](docs/plans/olport.md).
Der Assistent prüft die Aufnahme, trennt Gastunterricht und reguläre
Lehre und erlaubt die nötigen Steigerungen für Runenkunde.
Alpha.98 ergänzt das [Stoerrebrandt-Kolleg zu Riva](docs/plans/riva.md).
Beide Abschlüsse sind in allen drei üblichen Kulturen geprüft. Bei der
Sprachwahl bietet der Assistent die passenden Schriften an.
Alpha.99 ergänzt das [Informations-Institut zu Rommilys](docs/plans/rommilys.md).
Die Aufnahme verlangt zwei Angaben. Verbindliche Ausschlüsse bleiben
auch bei einem Schulwechsel wirksam. Alle vier Zauberkombinationen
sind in beiden üblichen Kulturen geprüft.

Alpha.100 ergänzt die [Schule der Vierfachen Verwandlung zu Sinoda](docs/plans/sinoda.md).
Der Assistent erkennt die Exilvarianten in drei Gastkulturen und trennt
Sinodas Lehrplan von der früheren Ausbildung in Tuzak.

Alpha.101 ergänzt die [Schule der Hellsicht zu Thorwal](docs/plans/thorwal.md).
Der Assistent prüft beide Fremdsprachen gegen die Kultur und unterscheidet
den regulären Unterricht von einzeln zu bestätigenden Lehrangeboten.

Alpha.102 ergänzt die [Anatomische Akademie zu Vinsalt](docs/plans/vinsalt.md).
Die Schule prüft die Aufnahme unabhängig von der weißen Reisekleidung.
Der Assistent bietet den für beide Adelsvarianten erforderlichen
Vorteil auch ohne Empfehlung der Schule an.

Alpha.103 ergänzt die [Schule des Seienden Scheins zu Zorgan](docs/plans/zorgan.md).
Der Assistent zeigt Singen +2 und Musizieren +3 als Alternativen.
Die Ausbildung umfasst Unterricht in elfischer und schelmischer
Repräsentation mit einer Einzelentscheidung für die Schelmenmaske.

Alpha.104 ergänzt den [Kreis der Einfühlung](docs/plans/einfuehlung.md).
Bei Adlerschwinge wählt die Spielerin eine Tierart. Für druidische
und hexische Zusatzformeln gilt eine gemeinsame Obergrenze. Der
Assistent berücksichtigt den Nachlass für Halbelfen in menschlicher
Kultur und bietet den fehlenden Sprachpunkt für Kulturkunde an.

Alpha.105 ergänzt die [Schülerin der Magistra Kiranya von Kutaki](docs/plans/kiranya.md).
Die persönliche Ausbildung erlaubt den verbilligten Erwerb der
Kugelbindung. Die Spielerin entscheidet selbst, ob sich die Schülerin
ihrer Lehrmeisterin verpflichtet.

Alpha.106 ergänzt den [Schüler der Sevastana Gevendar](docs/plans/sevastana.md).
Der Assistent prüft die Stabbindung und die Eigenschaftsgrenzen für
Apport. Glück und Glück im Spiel lassen sich einzeln wählen.

Alpha.107 ergänzt den [Schüler des Rafim Bey](docs/plans/rafim.md).
Die Aufnahmefrage gilt für beide Kulturen. Die Hauszauberwahl lässt
die borbaradianische Repräsentation von Hartes Schmelze unverändert.

Alpha.108 gibt die gemeinsame Ausbildung und beide Zweige der
[Universität von Al’Anfa](docs/plans/alanfa.md) frei. Die 16 Figuren
decken alle Startzauberwahlen, die drei Verpflichtungen, die Lernkosten
für Mirham und beide Varianten des Besonderen Besitzes ab.

Alpha.109 gibt das [Kampfseminar Andergast](docs/plans/andergast.md)
frei. Die sechs Beispiele zeigen alle üblichen Kulturen und die
Entscheidung über die Ersatzverbilligung bei Waldkundig. Kauf und
Einsatz der Meisterparade sowie der Zugang zum Ecliptifactus sind geprüft.

Alpha.110 gibt [Belhanka](docs/plans/belhanka.md) frei. Der reguläre
Abschluss mit Telekinese und die Alternative mit Eigenschaften sind
für Horasreich und Zyklopeninseln belegt. Die Schule verbindet die
zusätzliche Sprache mit der Schrift und bietet das Stabritual Apport
verbilligt an.

Alpha.111 gibt [Bethana](docs/plans/bethana.md) frei. Der Assistent
prüft den Zwölfgötterglauben und ordnet den Abschluss in die
Gildengeschichte ein. Die Ausbildung bietet einen Rabatt auf
Mercenario oder Unauer Schule. Neu berechnet werden auch die Folgen
von Glasknochen, Kurzatmig und Lahm.

Alpha.112 gibt [Brabak](docs/plans/brabak.md) frei. Der Assistent
trennt die Wahren Namen aus den Zaubern, dem Ritual und dem Besonderen
Besitz. Der Preis des weiterführenden Bannkreises hängt vom gewählten
ersten Kreis ab. Bei Stein wandle lassen sich Konstruktionsthesen erfassen.

55 von 725 Bestandsprofilen sind freigegeben, darunter 50 von 63 Magierprofilen.
Als Nächstes folgen die beiden Ausbildungszweige in Donnerbach.
Die historische Abnahme vom
2026-11-24 bestätigt regelkonformen Abschluss und Dateirundlauf für alle
sechs geprüften Wüstenkrieger-/Achmad’Sunni-Pfade. `RKP-Alpha112 starten.bat`
öffnet den neuen Prüfstand. Ohne vorgegebenen Regelpaketpfad wählt der normale
Starter bei jedem Start die höchste lokal verfügbare Paketversion. Die Paketliste wird im Hintergrund
ermittelt. Die vollständige Prüfung erfolgt bei Vorschau und Übernahme.
Gladiatorenstil ergänzt jetzt die Ersatzverbilligung um eine ausdrückliche
Wahl zwischen Raufen und Ringen für eine einzelne Stilkenntnis. Alpha.50 berechnet
deren AT-/PA-Stilbonus bei erworbener, einsetzbarer Kenntnis. Alpha.51 ergänzt
die festen Boni von Unauer Schule und Hammerfaust einschließlich der Kombination
mit Gladiatorenstil. Alpha.52 vervollständigt die AT-/PA-Stilboni mit
Bornländisch, Hruruzat und Mercenario. Alpha.53 vervollständigt die
Dschungelstämme-Pflichtgrundlagen, die drei Kulturvarianten und die belegten
Professionswege für bestimmte Hruruzat-Druckwerte bei vollständigen Eingaben.
Ein begrenzter generischer Gaben-Lebenszyklus ergänzt dafür den Fachkern;
Schema und Dateiformate bleiben unverändert. Zur Alpha.53-Abnahme sind alle 49 privaten
Fachfälle, vier Originalpaket-Gegentests und beide Gesamtchecks bestanden.
Die drei gezielten Windows-Fälle einschließlich Dateirundlauf und PDF-Export
sind abgenommen; drei Kampfansichten und alle sechs PDF-Seiten wurden
visuell geprüft. Alpha.54 ergänzt den Hammerfaust-Kulturrabatt für Thorwal
und die erbende Variante Binnenland mit dem vorhandenen Fachkern. Erwerb,
Voraussetzungen und Rabatt bleiben getrennt. Alpha.55 ergänzt Thorwals
Aberglaube 5, Kulturkunde, bedingte Professionszugänge, zwei ausdrücklich
gewählte Binnenland-Handwerke je +1 sowie Jähzorn 6 der Rasse Thorwaler.
Schema 29 bindet Talentwahlen an Kulturvarianten; vollständige Pflichtangaben
liefern bestimmte Druckwerte, fehlende Wahlen weiterhin unbekannte Werte.
Alpha.56 ergänzt Hruruzat als verbilligtes Angebot für Darna, Miniwatu,
Tocamuyac und die Verlorenen Stämme einschließlich beider Varianten. Die
Miniwatu-Pflichtgrundlagen folgen in Alpha.57: enthaltene Merkmale,
Kulturkunde, Professionszugänge und genau eine Sprache (Garethi oder Tulamidya
+4). Vollständige Pflichtangaben liefern bestimmte Hruruzat-Druckwerte;
fehlende Wahlen weiterhin unbekannte Werte. Alpha.58 ergänzt Tocamuyac samt
Rassenvariante und Fischergrundlagen für bestimmte Hruruzat-Druckwerte.
Einzelbegabung, ersetzende Kulturzugänge und binäre Rassenmerkmale werden mit
Schema 30 ausgewertet. Alpha.59 ergänzt die Darna-Pflichtgrundlagen und die paketgebundene
Viertelzauberer-Grundlage. Garethi oder Tulamidya +3 und Ackerbau oder
Steinschneider/Juwelier +2 werden ausdrücklich gewählt. Die enthaltenen
Punktnachteile, Kulturkunde und Berufszuordnungen sind gebunden. Bei vollständigen
Angaben erscheinen AsP und die erworbenen Hruruzat-Endwerte auch im Druck.
Schema 31 bindet die magische Grundlage und 45 mögliche Übernatürliche Begabungen,
ohne Zauber oder Zusatzvorteile automatisch zu vergeben. Alpha.60 ergänzt die Pflichtgrundlagen der Verlorenen Stämme, Chirakah und
Shokubunga bis zur Hruruzat-Druckausgabe. Freier Viertelzauberer-Erwerb, magische
Zusatzvorteile und vollständige schamanische Berufsregeln bleiben offen.
Zusätzliche Kampfoptionen, weitere
Stilvergaben und die vollständige RKP-Freigabe bleiben offen.
Die folgenden Abschnitte dokumentieren den Verlauf;
ihre damaligen Restgrenzen werden durch die jeweils späteren Schritte ergänzt.

Die begrenzte Geländekunde-Fortsetzung `DATA-008` ist am 2026-11-05 abgenommen:
Schema 10 bindet 95 automatische oder verbilligte Vergaben in 76 bestehenden
RKP-Profilen. Variantenbezogene Rabatte, Mehrfachbesitz und Erwerbsreihenfolge
werden im Rust-Kern geprüft; Heldendatei 6 bleibt erhalten. Beide Gesamtchecks
und die gezielten 52 Fachprüfungen bestehen. Der private Variantenbindungsnachweis
grenzt 32 noch nicht ausführbare Pakete konkret ab. Eine vollständige RKP-Freigabe
oder die Behebung der fünf bekannten Referenzheldenfehler folgt daraus nicht.

Der Novadi-Teilauftrag vom 2026-11-16 ergänzt in alpha.13 die automatische
Wüstenkunde für beide belegten Geschlechtskontexte und ihre Oasenvarianten.
Der bestehende Schema-14-Vertrag und feste Lernbelege reichen dafür aus;
Vollprofilregeln und die allgemeine CORE-005-Freigabe bleiben offen.

Der begrenzte Handwerker-Referenzpfad ist am 2026-11-06 als Schreiner/Tischler
mit expliziten Pflichtwahlen vervollständigt. Abschluss, echte Dateispeicherung
und Wiederöffnung, stabile Druckprojektion sowie Windows-Oberfläche und
PDF-Ausgabe sind geprüft. Schema 11 und ein separates alpha.9-Regelpaket
erhalten historische Pakete und Heldendatei v6. Die allgemeine RKP-Abnahme
bleibt unter CORE-005 offen; der aktuelle Prüfstand steht in der TODO.

Am 2026-11-07 ergänzt [ADR 0034](docs/adr/0034-talentkampfwerte-und-aufteilung.md)
die tatsächliche AT-/PA-Eingabe mit Rust-Prüfung und getrennten Drucktabellen
für Nahkampf, Fernkampf und reine Attacketechniken. Vorhandene Dateiformate
und das private alpha.9-Paket bleiben erhalten.

Am 2026-11-07 ergänzt [ADR 0035](docs/adr/0035-quelllokale-paket-sf-aenderungen.md)
quelllokale Ersetzungen und Entfernungen für 18 Basis-/Variantenpakete in einem
separaten alpha.10-Arbeitsstand mit Schema 12. Eigene Erwerbe, andere Quellen
und historische Pakete bleiben erhalten. Kontextabhängig passende Geländearten
und die weitere vollständige RKP-Abnahme bleiben unter CORE-005 offen.

## Ergänzung: lokale KI-Steuerung

Am 2026-11-09 ergänzt [ADR 0036](docs/adr/0036-lokale-mcp-steuerung.md)
die MCP-Werkzeuge Held lesen, Änderung prüfen und Änderung übernehmen an
derselben laufenden Heldensitzung. Vorschauen bleiben ohne Mutation; einmalige
Prüfungs-IDs und die Sitzungsrevision binden die Übernahme an den geprüften
Stand. Die Oberfläche zeigt KI-Änderungen und erhält offene Formulareingaben.
Aktivieren und Trennen erfolgen in der Anwendung; Dateiwechsel beenden die
Verbindung. Die vorhandene Fachabdeckung bleibt maßgeblich.

Der offizielle MCP-SDK-Client und der vollständige Windows-Ablauf sind geprüft.
Die [Abnahme](docs/qa/mcp-steuerung.md) dokumentiert Voraussetzungen und Grenzen.
Diese Ergänzung verändert weder die verbleibende CORE-005-Abnahme noch die
Reihenfolge des Heldendokuments und der Tierbegleiter.

Der begrenzte Fernhändler-/Kauffahrer-Teilauftrag „Kommerzielles Interesse“
(2026-11-16, Schema 15 / alpha.14) ergänzt vier verschiedene Talentwahlen und
quellgebundene Umverteilungen ursprünglicher Paketboni. Quellen-/Fallmatrix,
Rust-Kern, Wizard und Speichern/Wiederöffnen gehören zum Teilumfang;
Sprach-/Schriftklauseln, Merkmalsalternativen, Ausrüstung und Besitz bleiben offen.
CORE-005 bleibt `in-progress`; der aktuelle Prüfstand steht in der TODO-Liste.

Die anschließende Quellenabgrenzung der Fernhändler-Restregeln ist abgeschlossen:
32 offene Stellen wurden fünf Teilaufträgen zugeordnet. Die automatische Wahl
Neugier 5 oder Goldgier 5 einschließlich Kauffahrer ist jetzt in Schema 16 / alpha.15
implementiert. Rust trennt automatische und freiwillige Punkte, begrenzt ihre GP
und meldet entfallene Beiträge. Der Wizard zeigt die Aufteilung; Datei und
Druckprojektion bewahren den Gesamtwert. Die 21 Abnahmefälle stehen im privaten
Regelwerk; aktueller Prüfstand in der TODO-Liste.

Die anschließende Sprach-/Schriftwahl einschließlich Kauffahrer ist in Schema 17 /
alpha.16 implementiert: vier verschiedene Fremdsprachen, belegte Schriftbindungen,
ausdrückliche Pflichtwahlen, additive Boni und Komplexitätsprüfung. Quellenmatrix,
31 Rust-Abnahmefälle und ein Windows-Fall decken auch Verlustabgleich und
Dateiroundtrip ab; aktueller Prüfstand in der TODO-Liste.

Die Grundausrüstung einschließlich Kauffahrer ist in Schema 18 / alpha.17
umgesetzt. Feste Mengen, die Mantelalternative und die Abhängigkeit der
Waffenwahl vom Kampftalent schließen 15 Pfade. Der Wizard zeigt den Bestand,
und entfallene Waffenwahlen benötigen Bestätigung. Schema 19 / alpha.18
schließt anschließend die beiden Pfade zum Besonderen Besitz. Der Vorteil
schaltet eine Einzelwahl frei, Kauffahrer erweitert sie um die Beteiligung.
Schema 20 / alpha.19 ordnet die zehn empfohlenen und ungeeigneten Merkmale
einschließlich Kauffahrer zu. Die freiwillige Sprach- und Schriftbegabung
ist mit GP- und AP-Auswertung angebunden. Die Referenzabnahme führt beide
Profile über die Mittelländische Landbevölkerung bis zur gespeicherten
und wieder geöffneten Heldendatei. In alpha.20 schließen zwei verschiedene
Handwerkswahlen mit +2 und +1 insgesamt 14 Kulturmeldungen. Alpha.21
vergibt die passende Kulturkunde automatisch und lässt bei offener
Heimatregion eine Angabe zu. Alpha.22 formalisiert den kulturellen Zugang
zur Gruppe der reisenden und Wildnis-Professionen mit 18 Grundprofessionen
und 41 Varianten und Pflichtprofilen. Beide Fernhändler-Referenzpfade
werden regelkonform.
Alpha.23 bestätigt den Zugang zu 16 kriegerischen Grundprofessionen
und 55 abgeleiteten Pfaden. Gladiator, Schwertgeselle und Stammeskrieger
sind mit zwölf Grundprofessionen und 17 abgeleiteten Pfaden ausdrücklich
ausgeschlossen. Alpha.24 ergänzt die gesellschaftlichen Professionen.
Zehn Grundprofessionen haben kulturellen Zugang, vier setzen einen
Adelshof voraus und vier sind ausdrücklich ausgeschlossen. Varianten
und Pflichtprofile folgen dem jeweiligen Basispfad. Alpha.25 ersetzt
die offene Handwerksgruppe durch zwölf Zugangsregeln. Gelehrte und
Edelhandwerker sind ausgeschlossen. Domestik und seine sechs Profile
setzen die bestehende Adelshof-Angabe voraus. Alpha.26 erfasst sieben
magische Grundprofessionen und 104 zugängliche Profile mit einem
variantengenauen Ausschluss für Sumupriester. Alpha.27 schließt die
Professionsgruppen mit dem Zugang zum Zwölfgötterkult und prüft
Zusatzprofessionen auch bei geschlossener Liste. Alpha.28 korrigiert
die Peraine-Basis und das ländliche Noviziat auf WdH3 S. 222. Der
Referenzpfad enthält die belegten Voraussetzungen, 24 KaP und SO 7–11.
Alpha.29 vergibt die Peraine-Weihe, Geweiht, Moralkodex 6 und Verpflichtungen
für beide Noviziate. Alpha.30 ergänzt die regional gebundene Fremdsprache +6
und die Mutterschrift +4 der Peraine-Basis. Alpha.31 bindet die Handwerkswahl
+2 für beide Noviziate. Alpha.32 ergänzt die zweite Fremdsprache +3 und
den Mutterschriftbonus +2 des städtischen Profils. Alpha.33 zeigt die
empfohlenen und ungeeigneten Merkmale beider Noviziate. Alpha.34
schließt die offenen Berufsmeldungen beider Noviziate einschließlich
Karmalqueste, Liturgien, Ausrüstung, Besonderem Besitz und der
städtischen Talentspezialisierung ab.
Alpha.35 ergänzt den belegten Sumpfeinsatz des Wasserbüffelhirten
als Kontext für die verbilligte Geländekunde.
Alpha.36 ergänzt die im Hirtenpaket enthaltene Ortskenntnis für einen
passenden, frei benannten Weidegrund einschließlich aller Berufsvarianten.
Alpha.37 ergänzt die Hirten-Grundausrüstung für alle Berufsvarianten und
die profilorientierte Wahl des Besonderen Besitzes.
Alpha.38 formalisiert beide Novadi-Kulturprofile, ihre Oasenvarianten, den
frühen Achmad’Sunni-Pfad und die belegten Professionszugänge. Alpha.39
ergänzt den eigenständigen Stammeskrieger der Beni Dervez mit den
belegten Kulturzugängen. Alpha.40 ergänzt für die Novadische Sharisad
die optionale Ausbildung zur Zaubertänzerin mit den fünf enthaltenen
Ritualen. Alpha.41 setzt die automatische Nachteilswahl des
Novadischen Wüstenkriegers einschließlich Achmad’Sunni um. Alpha.42
ergänzt die enthaltene Unauer Schule und Reiterkampf sowie die drei
Sonderfertigkeitsrabatte. Alpha.43 ergänzt die Grundausrüstung mit
leichter Rüstung und der Wahl zwischen Khunchomer und Säbel. Alpha.44
ergänzt das Shadif-Pferd samt Zubehör als Besonderen Besitz. Alpha.45
ergänzt die empfohlenen und ungeeigneten Berufsmerkmale einschließlich
der beiden benannten Vorurteile. Alpha.46 ergänzt den Berufsbonus auf
Fesseln/Entfesseln (+1) einschließlich Achmad’Sunni.
Die anschließende Windows-Abnahme auf alpha.46 sichert und öffnet sechs
Entwürfe mit den Novadi-Kultur- und Oasenprofilen. Für den regelkonformen
Abschluss fehlten damals die Alterszuordnung der Tulamiden sowie bei
Novadi-Männerwerten die Ersatzverbilligung der Unauer Schule.
Alpha.47 schließt die Alterslücke mit 15 + W3 und freier Alterswahl ab
16 Jahren. In der Windows-Abnahme schließen damit beide
Achmad’Sunni-Pfade mit Frauenwerten regelkonform ab.
Alpha.48 überträgt auf ausdrückliche Wahl die Novadi-Kulturverbilligung
der bereits enthaltenen Unauer Schule auf Hammerfaust. Damit erreichen
auch alle vier geprüften Pfade mit Männerwerten den regelkonformen
Abschluss und Dateirundlauf.
CORE-005 bleibt `in-progress`.
