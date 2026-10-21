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
