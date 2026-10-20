# ADR 0025: Typst für das druckbare Heldendokument

- Datum: 2026-10-20
- Status: angenommen für DOC-002 bis DOC-004
- Umfang: Rendererentscheidung nach DOC-001; keine Druckfunktion im Wizard

## Problem und Entscheidung

Das Heldendokument benötigt A4-Seiten mit festen Kernabschnitten, beliebig langen
Fortsetzungen, durchsuchbarem Text und reproduzierbaren Umbrüchen. Die Vorschau
muss aus demselben PDF entstehen, das gespeichert und später gedruckt wird.

Wir verwenden **lokales Typst 0.15.1** mit fest eingebetteten Noto-Sans-Schriften.
Die isolierte Probe liegt unter
[`prototypes/hero-document`](../../prototypes/hero-document/README.md).
Der neutrale JSON-Vertrag ist ein QA-Format. Er ersetzt weder den Rust-Domänenkern
noch den in DOC-002 zu entwickelnden Druckvertrag.

## Vergleich

Beide Kandidaten erhielten dieselbe JSON-Datei und dieselben beiden TTF-Dateien.
Die Probe enthält vier Kernseiten, drei breite Fähigkeitstabellen, leere Abschnitte,
lange Namen, Unicode, 80 Tabellenzeilen und einen einzelnen Eintrag mit 50
markierten Absätzen über mehrere Seiten.

| Kriterium                                          | Typst 0.15.1                                              | WebView2 PrintToPdf                                                       |
| -------------------------------------------------- | --------------------------------------------------------- | ------------------------------------------------------------------------- |
| Lokale Ausführung                                  | CLI, keine Paketimporte oder Netzquellen                  | Lokale HTML-Datei, eingebettete Fonts, externe Requests gesperrt          |
| Durchsuchbarer vollständiger Text                  | Bestanden                                                 | Bestanden                                                                 |
| A4, Hoch-/Querformat                               | Bestanden                                                 | Bestanden                                                                 |
| Eingebettete Schriften, Tabelle mindestens 9 pt    | Bestanden                                                 | Bestanden; Chromium-Rundung unter 0,01 pt berücksichtigt                  |
| Mehrseitige Tabelle, Eintrag länger als eine Seite | Bestanden                                                 | Bestanden                                                                 |
| Wiederholte Seiteninhalte                          | Identische Texte und Pixel; zusätzlich bytegleich         | Identische Texte und Pixel; PDF-Metadaten verhindern Bytegleichheit       |
| Umfang der Probe                                   | 12 Seiten                                                 | 15 Seiten                                                                 |
| Desktop-Einbindung                                 | Aus tatsächlichem Tauri-Setup ausgeführt; identisches PDF | Helper aus tatsächlichem Tauri-Setup ausgeführt; identische Seiteninhalte |

Die vorab festgelegte Entscheidungsregel bevorzugt Typst, wenn beide Wege die
Ausgabeanforderungen erfüllen. Die erfolgreichen PDF-Berichte und Werkzeugpins
liegen im Prototypverzeichnis. Sichtprüfung und technische Prüfung bleiben
getrennte Nachweise.

## Einbindung und Folgekosten

Das Tauri-Beispiel `document_renderer_probe` startet die festgelegte lokale
Typst-Binärdatei ohne sichtbares Hilfsfenster, mit einem begrenzten Dateiwurzelpfad,
ausgeschalteten Systemschriften und festem Erstellungszeitpunkt. Es verarbeitet
ausschließlich die neutrale Probe und besitzt keinen produktiven IPC-Befehl.
Das Windows-Beispiel benötigt wie die Hauptanwendung ein Common-Controls-6-Manifest.
Es startet ebenfalls den isolierten WebView2-Helper; dessen PDF wird gegen den
direkten Helper-Aufruf auf identische Text- und Pixelinhalte geprüft.

DOC-003 muss die geprüfte Binärdatei und Schriften als versionierte
Anwendungsressourcen paketieren, Lizenzen beilegen sowie Timeout, Abbruch,
temporäre Dateien und Fehlermeldungen behandeln. DOC-004 integriert PDF-Vorschau,
Speicherung und nativen Druck. Die Rust-Projektion liefert ausschließlich Daten;
Benutzertexte dürfen keinen Typst-Code erzeugen. Keine Online-Paketauflösung.
Ein Renderer-/Font-Update erfordert einen erneuten Seitenvergleich.

Typst verursacht eine zusätzliche plattformspezifische Binärdatei und deren
Updatepflege. Dafür sind Layoutversion und PDF-Ausgabe von der automatisch
aktualisierten WebView2-Runtime unabhängig. WebView2 bleibt eine geprüfte
Alternative; seine produktive Einbindung würde einen asynchronen,
abbruchfähigen PrintToPdf-Aufruf und zusätzliche Runtime-Regressionsprüfungen
benötigen. Der Vergleich nutzt SDK 1.0.3537.50 und Runtime 155.0.4283.62.

Der [Typst-0.15.1-Vertrag](https://github.com/typst/typst/blob/v0.15.1/Cargo.toml)
nennt Rust 1.92 als Mindestversion und ist damit mit Rust 1.93.1 vereinbar.
Microsoft dokumentiert
[`PrintToPdf`](https://learn.microsoft.com/en-us/microsoft-edge/webview2/how-to/print).
Die festgeschriebenen Noto-Dateien verwenden die
[SIL Open Font License](https://github.com/notofonts/noto-fonts/blob/ffebf8c1ee449e544955a7e813c54f9b73848eac/LICENSE).

## Grenzen

Keine neue öffentliche Druck-DTO, keine Heldenmigration und keine neue
Anwendungsoberfläche. Heldendateiformat v4, Regeldatenschema v6,
Regelpaket 0.2.0-alpha.3 und App-Version bleiben bestehen. Die Muster enthalten
neutrale Beispielwerte; private Vorlagen, JAR-Ausgaben und Feldabgleiche bleiben
im Regelwerk. Physischer A4-/Duplex-Probedruck bleibt Teil von QA-004.
