# ADR 0028: Unveränderliche Ausgabesitzung und Windows-Druck

- Datum: 2026-10-21
- Status: Umsetzung; vollständige Windows-Abnahme noch offen
- Umfang: DOC-004 und verbindliche M7-Erweiterung um Tierbegleiter

## Entscheidung

Die Desktop-Sitzung erzeugt aus einer Kopie des aktuellen Helden und seinem
geprüften Paket einen Druckdatensatz. Die reine Projektion bleibt unverändert.
Ein eigener Auftrag hält Revision, Optionen, PDF-Bytes, SHA-256, Rendernachweis
und Seiteninformationen. Die Revisionskennung existiert ausschließlich im Speicher.
Ein Speichern der Heldendatei ist für die Ausgabe nicht erforderlich.

Die Vorschau besitzt eine eigene Ansicht, Seitenübersicht und Zoom. Zurück führt
zum bisherigen Wizard-Schritt. Ausgabeoptionen gelten nur für die Sitzung.
Offene Formulare verwenden den vorhandenen Übernehmen-/Verwerfen-Ablauf.
Geänderte Optionen oder Heldendaten sperren Ausgabe bis zur erneuten Erzeugung.
Überholte Aufträge können keine neueren Ergebnisse überschreiben.

Abschnittsauswahl ist eine separate Ausgabeoption. Der unveränderte Druckvertrag
v1 enthält weiterhin alle fachlichen Daten. Der PDF-Dienst baut nur die gewählten
Kernabschnitte auf und übernimmt dazugehörige Hinweise und Quellen. Globale
Entwurfshinweise bleiben erhalten. Die bisherige vollständige Ausgabe behält
Layoutversion 1 und ihre historischen Nachweise.

Windows.Data.Pdf erzeugt Vorschaubilder aus den vorhandenen PDF-Bytes. IPC liefert
begrenzte Binärbilder, keine frei adressierbaren Dateipfade. Der Cache ist auf
zwölf Bilder und 32 MiB begrenzt. PDF-Seiten ignorieren Bildschirm-Themes.
Die einzige CSP-Erweiterung ist `blob:` für Bilder aus dem lokalen Binärtransport.

Der Speicherdialog liefert einen ausdrücklichen Zielpfad. Ein kurzlebiges Token
bindet die Überschreibbestätigung an dessen Fingerabdruck. Schreiben erfolgt
atomar aus exakt den vorhandenen PDF-Bytes. Heldendatei und Paketbindung werden
nicht verändert; nach einer Änderung der Zieldatei ist eine neue Bestätigung nötig.

PrintDlgEx besitzt das Hauptfenster als Eigentümer und läuft in einem eigenen
STA-Thread. Nur PD_RESULT_PRINT löst einen Auftrag aus. Windows.Data.Pdf und GDI
geben dieselben PDF-Seiten in tatsächlicher Größe aus; A4, Druckbereich und
Duplex-Seitenparität werden geprüft. Kopien und Sortierung übernimmt ausschließlich
der Druckertreiber. Abbruchsignal und AbortDoc beenden laufende Aufträge; bereits
gedruckte Seiten können nicht zurückgenommen werden. Erfolg bestätigt die
Übergabe an Windows, nicht den physischen Papierausdruck.

Die STA-Initialisierung gilt ausschließlich während des Dialogs. PDF-Laden und
Rasterung verwenden anschließend MTA, damit synchron erwartete WinRT-Abschlüsse
nicht die STA-Nachrichtenverarbeitung blockieren. Der Regressionstest durchläuft
dieselbe Initialisierungsfolge. Hintergrund:
[Microsoft zu STA-Nachrichtenverarbeitung](https://learn.microsoft.com/windows/win32/com/single-threaded-apartments).

## Tierbegleiter und Abnahme

DATA-006, CORE-004, UI-003 und DOC-008 werden eigenständige M7-Arbeitspakete.
Sie verwenden die gemeinsamen Zustände aus DOC-005/006 und denselben Ausgabedienst.
Gewöhnliche Tiere und Vertraute erhalten individuelle Werte, Ausbildung,
Ressourcen, Inventarzuordnung und gegebenenfalls eigene Konten und Ritualfähigkeiten.
Meisterabhängige Anpassungen bleiben begründet und als solche sichtbar.

DOC-004 verändert weder Heldendatei v4, Schema v6, Paketformat v2 noch das Paket
0.2.0-alpha.3. Erst DATA-006 führt Schema v7 und Paket 0.2.0-alpha.4 ein.
Migrationen der individuellen Zustände erfolgen in den zuständigen Folgepaketen.
Keine automatische Paketneubindung. M7 bleibt bis zur vollständigen Begleiter-
und Papierabnahme offen.

Die aktive QA-Feldmatrix v2 erlaubt DOC-008 als Folgeaufgabe. Das historische
Prüfschema im DOC-001-Prototyp bleibt erhalten. Alle 15 Tierfelder bleiben
sichtbare Modelllücken; ungeprüfte Einheiten werden nicht als bestätigte Werte
übernommen. Diese QA-Version ändert keinen produktiven Datenvertrag.

Prüfwege und offene Dialogabnahme: [DOC-004-Ausgabeprüfung](../qa/doc004-ausgabe.md).
