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

Der aktuelle Arbeitsstand ist Schema 32 / alpha.60. Die historische Abnahme vom
2026-11-24 bestätigt regelkonformen Abschluss und Dateirundlauf für alle
sechs geprüften Wüstenkrieger-/Achmad’Sunni-Pfade. `RKP-Alpha60 starten.bat`
öffnet diesen Stand ausdrücklich; der normale Starter bleibt bei alpha.4.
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
