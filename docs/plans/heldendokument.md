# Plan: Druckbares Heldendokument

Stand: 2026-10-21. DOC-001 liefert geprüfte Referenzen, DOC-002 die reine Projektion.
DOC-003 liefert den abgenommenen PDF-Dienst. DOC-004 ergänzt die Druckbedienung;
seine native Druckdialogabnahme bleibt technisch blockiert.
Die Arbeitspakete und ihr Status stehen in [TODO](../../TODO.md).

## Ziel und festgelegte Gestaltung

Aus einem Helden entsteht ein verständlicher, am Spieltisch nutzbarer
A4-Heldenbogen mit Vorschau, PDF-Export und Windows-Druck. Inhalt und Gliederung
orientieren sich an den offiziellen DSA-4.1-Heldendokumenten und den Ausgaben der
installierten Helden-Software.

Der Nutzer hat die Gestaltungsrichtung festgelegt: **klassisch und vertraut,
aber klar und tintensparend**. Das bedeutet weiße Seiten, schwarze Schrift,
deutliche Tabellen, sparsame Trennlinien und Platz für handschriftliche Einträge.
Die Bildschirm-Themes beeinflussen den Druck nicht.

Ein erstes Grunddokument kann mit dem bestehenden Referenzhelden entwickelt
werden. Vollständige Kampf-, Ausrüstungs-, Magie- und Geweihtenbögen folgen als
ausdrückliche Erweiterungen mit eigenen Datenvoraussetzungen. Eine gelungene
PDF-Ausgabe allein bedeutet noch keine vollständige fachliche Druckabnahme.

## Referenzen und bisheriger Prüfstand

Das private Vorlageninventar liegt im Schwester-Repository unter
`regelwerk/docs/heldendokument/vorlageninventar.md`. Es hält Ausgabe,
Dateiprüfsummen, Seiten, Prüfart und noch fehlende Referenzbeispiele fest.

- Alle acht offiziellen Blätter auf PDF-Seiten 332–339 wurden visuell geprüft.
  Seite 339 enthält den offiziellen Liturgie-/Ritualkenntnisbogen.
- Die unveränderte JAR 1170 (Laufzeitversion 5.5.3) erzeugte über ihren
  tatsächlichen Printable-Pfad sechs isolierte synthetische Profile mit
  insgesamt 42 vollständig aufgezählten und gesichteten Seiten.
- Das unabhängige Quelleninventar erfasst 930 Vorlagenfelder; die private
  Feldmatrix ordnet sie 328 Fachfeldern mit konkreten Folgeaufgaben zu.
  Neue Entwürfe und bekannte synthetische HLD-Altbestände ergänzen die Nachweise.

Die offiziellen Bögen geben Feldumfang und vertraute Gruppierung vor.
Die Helden-Software ergänzt den Vergleich um befüllte Tabellen, zusätzliche
Bogentypen, Seitenwahl und Überläufe. Rechenwerte stammen stets aus unserer
Regel-Engine beziehungsweise aus ausdrücklich gekennzeichneten Importdaten.
Abweichungen oder Fehler einer Vorlage werden dokumentiert und nicht als
neue Regel übernommen.

## Geplanter Dokumentumfang

Die folgende Reihenfolge bezeichnet logische Abschnitte. Lange Inhalte dürfen
zusätzliche Seiten erzeugen; es gibt keine starre Gesamtseitenzahl.

| Abschnitt                      | Inhalt                                                                                                                                    | Erster nutzbarer Stand                                                                        |
| ------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| Stammdaten und Werte           | Name, Rasse/Kultur/Profession, Aussehen, Alter, Sozialstatus, Vor-/Nachteile, Eigenschaften, Basiswerte, AP                               | Grunddokument für den bestehenden Referenzpfad                                                |
| Talente und Sonderfertigkeiten | Gruppierte bekannte Talente, Proben, Talentwerte, Behinderung, Sprachen/Schriften, Spezialisierungen und SF                               | Grunddokument; Regeln aus dem Talentkatalog                                                   |
| Kampf                          | Basiswerte und Talentverteilung; anschließend Waffen, Schilde/Parierwaffen, Rüstung, Ausweichen, Initiative, Wunden und Ressourcenleisten | Zunächst belegte Werte und beschriftete Schreibfelder; vollständige Berechnung nach DOC-005   |
| Ausrüstung und Besitz          | Vorhandene Gegenstände, Mengen, Notizen; anschließend Gewichte, Trageorte, Verbrauchsgüter, Vermögen und Verbindungen                     | Startausrüstung und Restbudget klar als solche benennen; vollständige Ausrüstung nach DOC-005 |
| Zauber                         | Bekannte Zauber, Repräsentation, Probe, ZfW, Dauer, Kosten, Reichweite, Wirkungsdauer, Merkmale, Hauszauber und Lernangaben               | Erweiterung DOC-006; keine Ausgabe des gesamten Katalogs                                      |
| Rituale und Magie              | Ritualkenntnisse, erlernte Rituale, Proben, Zeiten, Kosten, Wirkung, magische SF, Artefakte und Notizen                                   | DOC-006, abhängig von DATA-005D und den individuellen Heldenzuständen                         |
| Liturgien und Weihe            | Gottheit/Tradition, Liturgiekenntnis, erlernte Liturgien, Grade, Proben, Kosten und Dauer                                                 | DOC-006, abhängig von DATA-005C und den individuellen Heldenzuständen                         |
| Hintergrund und Notizen        | Biografie, Motivation und ausgewählte Freitexte                                                                                           | Optionaler Anhang; lange Texte mit Fortsetzungsseiten                                         |

Einseitige Ausgabe ist Standard; Duplex wird ausdrücklich gewählt. Fortsetzungen
stehen unmittelbar hinter ihrem Abschnitt. Notwendige Hinweise erscheinen
kompakt am Wert und gesammelt im Anhang; ausführliche Quellen sind standardmäßig
ausgeschaltet.

Die Magietabellen dürfen wie die offiziellen Vorlagen A4-Querformat verwenden.
Grundbogen, Talente, Kampf und Ausrüstung beginnen auf festen Hochformatseiten.
Alle Basistalente einschließlich Wert 0 sowie aktivierte Spezialtalente sind
vorgesehen. Überläufe erhalten Fortsetzungsseiten. DOC-001 bestätigt die
Spaltenbreiten mit gefüllten [neutralen Mustern](../../prototypes/hero-document/README.md).

Kompaktbogen, Spielleiterbrief, gruppenweiter
Spielleiterkampfbogen und Buchausschießen werden als spätere Erweiterungen
inventarisiert. Sie sind keine Voraussetzung für den ersten vollständigen
individuellen Heldenbogen. Blanko-Export und interaktiv ausfüllbare PDFs werden
ebenfalls erst nach dem befüllten Dokument betrachtet.

## Druck- und Bedienregeln

- A4 in tatsächlicher Größe; zunächst 12 mm Mindestabstand zum Papierrand,
  bei aktiviertem Duplexprofil 15 mm am inneren Rand. Der Papierprobedruck
  bestätigt diese Vorgaben.
- Fließtext vorzugsweise 10 pt, Tabellentext mindestens 9 pt. Lange Inhalte
  erzeugen Fortsetzungen, statt die Schrift unbegrenzt zu verkleinern.
- Tabellenköpfe und Heldenname werden auf Fortsetzungsseiten wiederholt.
  Zeilen dürfen nicht abgeschnitten, übereinandergelegt oder still weggelassen
  werden. Ein Eintrag, der selbst länger als eine Seite ist, wird an
  gekennzeichneten Abschnitten fortgesetzt.
- Wiederkehrende Eigenschaftszeilen, Ressourcenkästchen und Schreibflächen
  orientieren sich an den Referenzen. Aktuelle Lebens-, Astral- oder Karmapunkte
  werden nur eingetragen, wenn sie als eigener Zustand vorhanden sind;
  andernfalls bleiben beschriftete Schreibfelder.
- Bekannte Talente und erlernte Fähigkeiten erscheinen vollständig.
  Unbekannt, nicht anwendbar und ein tatsächlicher Wert von 0 bleiben unterscheidbar.
  Quellenlücken erhalten eine verständliche Kennzeichnung wie „nicht belegt“.
- Lange Zauberwirkungen und Varianten können als optionaler Regelanhang
  erscheinen. Die Übersicht bleibt kompakt und nennt die benötigten
  Anwendungswerte; Kurzregeln werden nicht ungekennzeichnet abgeschnitten.
- Die Vorschau bietet Abschnittsauswahl, Reihenfolge, Seitenzahlen und
  Vorschauvergrößerung. PDF speichern und Drucken sind getrennte Aktionen.
  Seitenwahl und gemischte Ausrichtungen werden vor dem Druck sichtbar.
- PDF, Vorschau und Druck verwenden denselben erzeugten Dokumentstand.
  Vorschauänderungen nach einer Heldenbearbeitung werden neu erzeugt;
  ein veralteter Stand wird nicht still gedruckt.
- Noch nicht übernommene Formulareingaben werden vor der Vorschau mit dem
  vorhandenen Übernehmen-/Verwerfen-Ablauf behandelt. Ein Speichern der
  Heldendatei ist für einen Export nicht erforderlich.
- Unvollständige Helden können als klar gekennzeichneter Entwurf ausgegeben
  werden. Ein fehlendes oder abweichendes Regelpaket umgeht nicht die bestehende
  Paketprüfung. Druck und Export verändern weder Held noch Paketbindung.
- PDF-Dateien enthalten durchsuchbaren Text und eingebettete, lokal verfügbare
  Schriften. Kopf-/Fußzeilen bleiben auf Heldenname, Abschnitt und Seitenzahl
  beschränkt; persönliche Dateipfade gehören nicht in das Dokument.
- Der Druckauftrag wird erst durch die ausdrückliche Druckaktion und den
  nativen Druckdialog ausgelöst. Abbrechen, fehlender Drucker und fehlgeschlagene
  Dateiausgabe verlieren keine Heldenänderungen.

## Datenbedarf und Architektur

### Druckprojektion

Die Rust-Projektion liegt in `crates/hero-document`; ihre öffentlichen DTOs
stehen in `contracts` ([ADR 0026](../adr/0026-rust-druckprojektion.md)).
Es projiziert den Helden und das zugehörige Regelpaket in einen unveränderlichen,
versionierten Druckdatensatz. Berechnung und Regelauflösung bleiben in den
bestehenden Fachmodulen. React erhält den benötigten Druckvertrag über die
generierten TypeScript-Typen und implementiert keine zweite Regelberechnung.

Der Druckvertrag v1 unterscheidet bekannte, vorläufige, unbekannte und nicht
anwendbare Werte. Ein nicht persistierter Engine-Nachweis verhindert, dass
Initialisierungswerte oder veraltete Zwischenergebnisse als bestätigt erscheinen.
Entwürfe mit Regelverstößen bleiben mit Kennzeichnung und Hinweisen ausgabefähig.
Der Hintergrundanhang ist standardmäßig aus. Ein Ausgabedatum muss ausdrücklich
übergeben werden. Vollständige Paketabweichungen blockieren die Projektion;
Altbestände bleiben bis DOC-007 ausgeschlossen.

Der Druckdatensatz trennt Werte, Beschriftungen, Tabellen, Quellenstatus und
optionale Abschnitte von der Seitengeometrie. Profil, Vorlagenversion, Sprache
und Schriftbestand bestimmen die Darstellung. Gleiche Eingaben ergeben dieselbe
Feldfolge und denselben Seiteninhalt.

Das PDF ist das verbindliche Ausgabeergebnis. Die Vorschau zeigt dieses PDF
beziehungsweise eine daraus abgeleitete Darstellung. Für den Druck wird derselbe
Stand verwendet. Dadurch gibt es keine unabhängig gepflegte Bildschirm- und
Druckfassung.

### Geprüfter Renderer

DOC-001 verglich Typst 0.15.1 mit WebView2 PrintToPdf anhand identischer neutraler
JSON-Eingaben und lokaler Noto-Sans-Schriften. Text, Schrifteinbettung, Umbrüche,
lange Einzelzeilen, A4-/Duplex-Ränder und Hoch-/Querformat wurden praktisch geprüft.
[ADR 0025](../adr/0025-heldendokument-rendererprobe.md) wählt Typst. Der Tauri-Aufruf
ist als isoliertes Beispiel nachgewiesen; das normale Wizard-Frontend hat noch
keinen Druckbefehl. Die Vorschau entsteht aus dem erzeugten PDF.

Der produktive Dienst und die Ressourcenbereitstellung sind in
[ADR 0027](../adr/0027-a4-pdf-dienst.md) beschrieben.

### Noch fehlende Heldeninformationen

Der aktuelle Entwurf besitzt Eigenschaften, abgeleitete Basiswerte,
Talent-Kampfwerte, Biografie und ein Erstellungsbudget. Er besitzt noch kein
vollständiges Modell für ausgerüstete Waffen, Rüstung nach Trefferzonen,
Trageorte, laufendes Vermögen, aktuelle Ressourcen oder Begleiter. DOC-002
weist außerdem Titel, Stand, Geburtsdatum, laufende AP und die offene
SO-Basis-/Modifikationsdarstellung ausdrücklich DOC-005 zu.

DOC-001 führt deshalb eine Feldmatrix mit den Zuständen **vorhanden**,
**ableitbar**, **handschriftliches Feld**, **Datenmodell fehlt** und
**nicht im ersten Umfang**. DOC-005 ergänzt die für den vollständigen
Kampf-/Ausrüstungsbogen benötigten Daten, Eingaben und Berechnungen. Eine
Katalogdefinition allein ersetzt keinen individuellen Heldenzustand.

Dasselbe gilt für Liturgien, Rituale, Ritualkenntnisse und Repräsentationen:
DOC-006 prüft sowohl die Katalogdaten als auch Erwerb und Werte des konkreten
Helden. Magische Merkmale werden aus dem neuen Zaubervertrag und der tatsächlich
gewählten Repräsentation projiziert.

Falls dafür persistente Felder erforderlich sind, wird die Heldendateiversion
mit einer expliziten, getesteten Migration erweitert. Die Planung selbst
ändert weder Heldendateiformat v4 noch Regeldatenschema v6. Bestehende
Regelpaketbindungen werden nicht automatisch umgebunden.

### Tierbegleiter und Vertraute

Der [verbindliche Begleiterplan](tierbegleiter.md) hält Quellenumfang, Datenbedarf,
Abhängigkeiten und Abnahmefälle vollständig fest.

Tierbegleiter gehören seit der Planerweiterung vom 2026-10-21 verbindlich zu M7.
DATA-006 wurde unabhängig von der offenen nativen DOC-004-Abnahme freigegeben. Danach folgen die gemeinsamen
Zustände aus DOC-005/006, CORE-004 (individuelle Begleiter), UI-003 (Verwaltung)
und DOC-008 (Übersicht und eigenständige Bögen). Die 15 vorhandenen Tierfelder
werden unabhängig gegen die Quellen geprüft und erweitert. Eigene Bögen sind
auch ohne Heldenkernseiten auswählbar; M7 endet erst nach ihrer Papierabnahme.

Grundlage sind die vorhandene Zoo-Botanica, dritte Auflage 2007, und die
Vertrautenregeln aus WdZ2; WdH3 und WdS2 ergänzen benötigte Schnittstellen.
Die inoffizielle Spielhilfe Reitkunst & Rassepferde bleibt ausgeschlossen.
DATA-006 implementiert Schema v7 und Paket 0.2.0-alpha.4. Das Inventar bestimmt den
Sollbestand; ein vollständiges Monster- oder Pflanzenprojekt wird nicht eröffnet.

Tierart und individuelles Tier, Grundwert und Modifikator, Maximum und aktueller
Stand, mögliche und erworbene Ausbildung bleiben getrennt. Meisterabhängige
Anpassungen benötigen Begründung und dokumentierte Freigabe. Auswahlwerte werden
explizit gespeichert; die Auswertung würfelt nicht. Gemeinsame Inventar- und
Kontenfunktionen verhindern Doppelzählungen. Vertrautenrituale werden aus dem
vorhandenen Ritualkatalog referenziert und dem Tier als Ausführendem zugeordnet.

### Importierte Altbestände

DOC-007 ist ein eigener lesender Adapter für bekannte DSA-4.1-Importstrukturen.
Er übernimmt vorhandene Werte und kennzeichnet ihre Herkunft. Er berechnet
Altbestände nicht ungefragt mit dem neuen Regelpaket neu. Unbekannte Felder
bleiben in einem nachvollziehbaren Zusatzabschnitt oder Importhinweis sichtbar.
Myranor und unbekannte Regelsysteme erhalten keine scheinbar vollständige
DSA-4.1-Druckausgabe. Maßgeblich bleibt [ADR 0018](../adr/0018-sicherer-hld-import.md).

### Repository-Grenze

Code, neutrale Layouts und synthetische Prüfbeispiele liegen im Code-Repository.
Private Feldabgleiche und regelhaltige Referenzprüfungen liegen im Regelwerk.
Offizielle PDF-Hintergründe, JAR-Schriften, persönliche Helden und erzeugte
Referenz-PDFs werden nicht in den normalen Code-Build übernommen.

## Arbeitspakete und Reihenfolge

| ID       | Ergebnis                                           | Voraussetzung und Abnahme                                                                                                                                                                         |
| -------- | -------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DOC-001  | Referenzsatz, Feldmatrix und Layout-/Rendererprobe | Offizielle Seiten und tatsächlich erzeugte JAR-Ausgaben für profanen, kämpferischen, magischen, geweihten und übervollen Helden gegenübergestellt; Felder zugeordnet; Rendererentscheidung belegt |
| DOC-002  | Rust-Druckprojektion und generierte Verträge       | DOC-001; korrekte Werte, Quellenlücken, stabile Reihenfolge, Paketprüfung und keine Veränderung des Helden                                                                                        |
| DOC-003  | A4-Grunddokument als PDF                           | DOC-001/002; Stammdaten, Talente, bekannte Kampf-/Ausrüstungswerte, optionale Biografie; gefüllter Referenzheld, lange Inhalte und gemischte Ausrichtung korrekt gerendert                        |
| DOC-004  | Vorschau, PDF speichern und Windows-Druck          | DOC-003; derselbe PDF-Stand in allen Ausgaben, Abschnittsauswahl, Abbruch und Dateifehler geprüft                                                                                                 |
| DATA-006 | Tier-, Ausbildungs- und Vertrautenkatalog          | DOC-004; unabhängiges Quelleninventar, Schema v7, Paket 0.2.0-alpha.4 und Vollständigkeitsgate                                                                                                    |
| DOC-005  | Vollständige Kampf- und Ausrüstungsdaten           | DOC-001 und bestehende Engine; Datenlücken geschlossen, nötige Eingaben/Migrationen geprüft, Werte mit Quellen und Referenzausgaben abgeglichen                                                   |
| DOC-006  | Magie-, Ritual- und Geweihtenabschnitte            | DOC-003, DATA-005B/C/D und erforderliche Heldenzustände; Zauberübersicht, Ritual-/Liturgiedaten, Repräsentationsunterschiede und optionale Kurzregeln vollständig                                 |
| DOC-007  | Druckadapter für DSA-4.1-Altbestände               | DOC-002/004 und IO-003; bekannte Importstrukturen belegt, Herkunft und nicht zuordenbare Inhalte sichtbar, Originaldaten unverändert                                                              |
| CORE-004 | Individuelle Begleiter                             | DATA-006, DOC-005/006; Werte, Ausbildung, Ressourcen, Inventar und Vertrautenkonten getrennt und regelgestützt                                                                                    |
| UI-003   | Begleiterverwaltung                                | CORE-004; Anlage, Änderungen, begründete Anpassungen und Konten unter Windows geprüft                                                                                                             |
| DOC-008  | Begleiterübersicht und eigenständige Bögen         | UI-003 und DOC-004; Feld-/PDF-/Sichtprüfung einschließlich Vertrauter                                                                                                                             |
| QA-004   | Vollständige Druckabnahme                          | DOC-004/005/006/007/008; Feld-, Layout-, PDF- und Windows-Prüfungen sowie protokollierter Papierprobedruck einschließlich Begleitern bestanden                                                    |

DATA-005B/C/D und M6 sind abgeschlossen; das Regelpaket bleibt
`0.2.0-alpha.3`. DOC-001 bis DOC-003 sind abgenommen. Neun neutrale und sieben
private PDF-Profile mit 112 Seiten wurden technisch und visuell geprüft;
149 Fachfelder besitzen Rendernachweise. Installer und portable Ausgabe liefern
über dieselbe Ressourcenauflösung bytegleiche PDFs. Der nächste vertikale
Schnitt implementiert DOC-004: Vorschau, PDF speichern und Windows-Druck.
DOC-005 schließt die fachlichen Lücken des Grundbogens. DOC-006 verwendet die
vollständigen Kataloge und ergänzt die noch fehlenden individuellen Zustände.

Die bereits priorisierte Katalogarbeit bleibt in TODO sichtbar. Eine Planung
des Druckdokuments setzt kein Implementierungspaket automatisch auf
`in-progress`.

## Abnahmematrix

1. **Feldtreue:** Jedes Pflichtfeld der privaten Referenzmatrix besitzt eine
   belegte Herkunft oder eine ausdrücklich begründete Ausnahme. Zahlen stimmen
   mit dem kanonischen Heldenstand überein; unbekannte Werte werden nicht als 0 ausgegeben.
2. **Referenzprofile:** Profaner Referenzheld, Kämpfer mit mehreren Ausrüstungen,
   Zauberer mit mehreren Repräsentationen, Geweihter, Ritualanwender,
   übervoller Held, unvollständiger Entwurf und bekannter HLD-Altbestand.
3. **Grenzfälle:** Sehr lange Namen, Umlaute, leere optionale Abschnitte,
   zahlreiche Fähigkeiten, mehrseitige Freitexte, Quellenlücken und ein
   einzelner Eintrag über mehr als eine Seite.
4. **PDF-Prüfung:** Seitenformat/-ausrichtung, vollständige Textextraktion,
   Schrifteinbettung, stabile Seitenfolge und normalisierte Golden-Dateien.
   Gerenderte Seiten werden visuell auf Überlagerungen und Abschneiden geprüft.
5. **Bedienung:** Vorschau aktualisieren, Auswahl ändern, PDF speichern,
   vorhandene Datei behandeln, nativen Druckdialog öffnen/abbrechen und
   Fehlerzustände ohne Datenverlust.
6. **Papier:** Ein tatsächlicher A4-Ausdruck bei 100 %, einschließlich
   Querformat und beidseitigem Ausdruck, bestätigt Ränder, Leserichtung,
   Schriftgröße, Graustufen und Schreibflächen. Ohne diesen Nachweis bleibt
   der Papieranteil der Abnahme ausdrücklich offen.
7. **Regression:** Beide Gesamtchecks, 172 bestehende Fachfälle und bestehende
   Windows-Abnahme bleiben grün. Neue Drucktests ergänzen die Nachweismatrix.

M7 ist erst abgeschlossen, wenn QA-004 bestanden ist. Ein PDF-Prototyp oder ein
Grundbogen mit noch offenen Datenfeldern wird zuvor nicht als vollständiges
Heldendokument bezeichnet.
