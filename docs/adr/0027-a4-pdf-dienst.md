# ADR 0027: Offline-PDF-Dienst für das A4-Grunddokument

- Datum: 2026-10-21
- Status: angenommen
- Umfang: DOC-003; Bedienung und Druck folgen in DOC-004

## Entscheidung

`heldenprogramm-hero-pdf` verarbeitet ausschließlich den Druckvertrag v1. Der
Dienst besitzt keine Regelberechnung und verändert keine Heldendaten. Das
Projektions-Crate bleibt frei von Dateien und Prozessen. Separate PDF-Optionen
wählen Einseitig/Duplex und den Quellenanhang; sie werden aus Rust nach
TypeScript exportiert. PDF-Bytes werden noch nicht über IPC transportiert.

Der Dienst gibt PDF-Bytes und einen Rendernachweis mit SHA-256, Eingabehash,
Layoutversion, Renderer- und Ressourcenidentität zurück. Ein Abbruchsignal
beendet laufende Aufträge; das normale Zeitlimit beträgt 60 Sekunden. Fehlende
Ressourcen, veränderte Prüfsummen, unbekannte Zeichen, Prozess- und Dateifehler
sind typisiert. Temporäre Auftragsdaten werden nach Erfolg und Fehler entfernt.

## Ressourcen und Grenzen

Typst 0.15.1 sowie Noto Sans Regular/Bold bleiben fest gepinnt. Das öffentliche
Ressourcenmanifest beschreibt Archiv, Binärdatei, Lizenzen, Vorlage und den
gemeinsamen Zeichenvorrat beider Schriften. Ein ausdrücklich aufgerufener
Vorbereitungsschritt lädt das gepinnte Archiv oder verwendet ein geprüftes
lokales Archiv. Die Anwendung lädt nichts herunter.

Der Prozess erhält JSON-Daten, eine feste Vorlage, einen eigenen Dateiwurzelpfad
und ausschließlich die mitgelieferten Schriften. Es gibt keine Auswertung von
Benutzertext als Code, keine Online-Paketimports und keinen Shell-Aufruf. Der
PDF-Zeitstempel ist fest; ein sichtbares Datum kommt nur aus DOC-002. PDF 1.7
bleibt durchsuchbar. Die Schriften sind eingebettet; PDF/UA-Konformität wird
nicht behauptet.

Tauri löst die Ressourcen relativ zum Anwendungsstandort auf. Dieselbe
Auflösung wird im isolierten Integrationsbeispiel geprüft. Die portable Ausgabe
und der private Installer liefern denselben Ressourcenbaum einschließlich
Lizenzdateien. Das Release-Gate erlaubt ausschließlich diese neutralen
Ressourcen im normalen Build; private Regelpakete bleiben ausgeschlossen.

## Layout und Inhalt

Layoutversion 1 verwendet vier Kernabschnitte mit jeweils neuem Seitenbeginn.
Fortsetzungen folgen direkt im Abschnitt. Einseitig ist Standard (12 mm
Seitenränder), Duplex wechselt zwischen 15 mm innen und 12 mm außen. Die
Kernseiten sind A4-Hochformat; gemeinsame Bausteine unterstützen Querformat.
Oben/unten sind 22/20 mm vorgesehen. Text bleibt 10 pt, Tabellen mindestens
9 pt. Die Schrift wird für Überläufe nicht verkleinert.

Der Bogen unterscheidet bekannte Null, unbekannte und nicht anwendbare Werte
sowie vorläufige Ergebnisse. Notwendige Hinweise werden zusammengeführt und
mit Feldbezug im Anhang ausgegeben. Quellen sind standardmäßig aus. Hintergrund
erscheint nur, wenn die Projektion ihn ausdrücklich liefert. Schreibflächen
verdecken keine fehlenden Zustände; aktuelle Ressourcen, Besitz und Vermögen
werden nicht aus Erstellungsangaben erfunden. Erworbene Sonderfertigkeiten
stehen für die vertraute Gliederung im Talentabschnitt.

## Nachweise und Folgearbeit

Der öffentliche PDF-Check erzeugt neutrale Muster einschließlich langer
Tabellenzellen, langer Hintergrundtexte, Quellen und Duplex. Er prüft echte
PDF-Texte, Schriften, Seitenmaße, Ränder und Wiederholbarkeit. Die Tauri-Probe
muss dasselbe PDF liefern. Die private Abnahme ordnet 149 Fachfelder zu und
prüft unabhängige Fachwerte. Technische Ergebnisse und Sichtprüfung bleiben
getrennte Nachweise; jede verbindliche Musterseite wird zusätzlich gerendert.

Die Abnahme umfasst neun neutrale und sieben private PDF-Profile mit insgesamt
112 visuell geprüften Seiten, 149 Feldzuordnungen, elf Rust-PDF-Prüfungen und
vier private Prüfungen des Nachweisgates. Beide Gesamtchecks, 172 Fachfälle,
DOC-002-Projektionsprüfungen und sieben Windows-Szenarien bestehen. Installer
und portable Ausgabe wurden lokal gebaut und geprüft; beide liefern über den
Tauri-Dienst bytegleiche PDFs mit den ausgelieferten Ressourcen. Der private
Nachweis `qa/documents/doc003-acceptance.json` bindet Ergebnisse und Prüfsummen.

DOC-001-Prototypen und historische Belege bleiben erhalten. Heldendatei v4,
Regeldatenschema v6, Paketformat v2, Regelpaket 0.2.0-alpha.3 und App-Version
bleiben unverändert. DOC-004 ergänzt Vorschau, Speichern und nativen Druck.
Individuelle Ausrüstung, Magie und Altbestände sowie Papierabnahme bleiben bei
DOC-005/006/007 und QA-004.
