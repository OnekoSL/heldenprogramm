# DOC-001: neutrale Rendererprobe

Die Probe erzeugt sichtbare PDF-Seiten, ohne einen Helden zu laden oder den
Wizard zu erweitern. Die Rendererentscheidung steht in
[ADR 0025](../../docs/adr/0025-heldendokument-rendererprobe.md).

`fixture.schema.json` beschreibt ausschließlich QA-Daten: Abschnitte, Tabellen,
Millimeterbreiten und vier ausdrücklich getrennte Zellzustände (`known`,
`unknown`, `not-applicable`, `writing`). `known: "0"` bleibt sichtbar.
`field-matrix.schema.json` ist das regelneutrale Prüfschema der privaten Matrix.
Produktive Druckverträge entstehen erst in DOC-002 aus Rust.

## Reproduktion unter Windows

Node 24.22.x, pnpm 11.19.x und Rust 1.93.1 bleiben projektweit festgelegt.
`tools.json` pinnt Typst und die WebView2-SDK-Dateien; die installierte WebView2
Runtime wird pro PDF protokolliert. `fonts/manifest.json` pinnt Regular, Bold
und die dazugehörige OFL-Lizenz. Keine Schriften aus der installierten JAR.

```powershell
pnpm docs:renderer:check
./prototypes/hero-document/run-probe.ps1 `
  -Typst 'C:\lokale-werkzeuge\typst.exe' `
  -WebViewSdk 'C:\lokale-werkzeuge\webview2-1.0.3537.50' `
  -Python 'C:\lokale-werkzeuge\python.exe' `
  -OutputDirectory 'C:\lokale-ausgaben\doc001'
```

Python benötigt PyMuPDF; die Vorschau zusätzlich Pillow. Das Windows-.NET-
Framework kompiliert den isolierten C#-Helper. Das Skript lädt nichts herunter,
verwendet getrennte WebView-Benutzerverzeichnisse und öffnet kein sichtbares
Hilfsfenster. Der Aufruf erzeugt zwei PDFs pro Renderer, technische JSON-Berichte
und die Tauri-Nachweise `tauri.pdf` und `tauri-webview.pdf`. Die ausgegebenen PDF-Seiten werden anschließend
mit `render-preview.py PDF AUSGABEVERZEICHNIS` gerendert und visuell geprüft.

Die technischen Berichte unter `evidence/` belegen den geprüften Stand.
Das normale Gesamtgate prüft Eingabevertrag, Schriftpins und den Bezug des
Nachweises auf den aktuellen Prototyp. Die lokale PDF-Prüfung wird separat mit
`run-probe.ps1` ausgeführt; sie benötigt die gepinnten Werkzeuge.

Der Build-Nachtrag vom 6. Dezember 2026 in `evidence/review.json` prüft die
Common-Controls-Manifeste beider Tauri-Beispiele und den tatsächlichen Aufruf
der Rendererprobe erneut. Typst liefert das bytegleiche, bereits visuell
geprüfte PDF; die WebView-Ausgabe behält identische Seiteninhalte und Pixel.
Die ursprüngliche Sichtprüfung vom 20. Oktober 2026 und ihre Berichte bleiben
erhalten. Der Nachtrag behauptet keine neue Sicht- oder Papierprüfung.
Die Umgebungsangaben in `tools.json` dokumentieren weiterhin den ursprünglichen
Vergleich; die aktuelle Node-Version steht in `.node-version` des Repositorys.

## Maßhaltiger Seitenentwurf

Die JSON-Datei ist zugleich der konkrete Spaltenplan: jede Spaltenbreite ist in
Millimetern angegeben. Portrait bietet 183 mm, Querformat 270 mm Nutzbreite.
Innenrand 15 mm, Außenrand 12 mm wechseln bei Duplex; oben/unten sind 22/20 mm für
Kopf und Fuß reserviert. Fließtext 10 pt, Tabellen/Kopf/Fuß 9 pt, Überschriften
14/12 pt. Linien 0,35 pt, keine Farbflächen, Zellabstand 1,5 mm.

| Kernabschnitt | Aufbau                                                                                                          |
| ------------- | --------------------------------------------------------------------------------------------------------------- |
| Stammdaten    | Identität, Herkunft, Eigenschaften, Ressourcenmaximum/aktueller Stand, Vor-/Nachteile, Herkunft und Schreibraum |
| Talente       | Gruppen und Basis-/Spezialkennzeichnung, Probe, Wert einschließlich 0, Ergänzungszeilen                         |
| Kampf         | Basis-/Talentwerte getrennt von Waffeninstanzen, Rüstung, Ressourcen und Kampfnotizen                           |
| Besitz        | Gegenstand, Anzahl, Gewicht, Trageort; Erstellungsbudget und laufendes Vermögen getrennt; Notizen               |
| Zauber        | Breite Tabelle mit Repräsentation und eigenem Wert pro Zeile                                                    |
| Rituale       | Vier Kenntniszeilen und getrennte Anwendungsphasen                                                              |
| Liturgien     | Grund-/Variantengrad, Kosten mit permanentem Anteil, Wirkungsbeschreibung                                       |

Die ersten vier Abschnitte beginnen jeweils auf einer eigenen Hochformatseite.
Fortsetzungen erhalten denselben Abschnittskopf und wiederholte Spaltenköpfe.
Schreibzeilen haben mindestens die normale Zeilenhöhe mit 3 mm vertikalem
Innenabstand. Eine Zeile darf wachsen und über Seiten umbrechen; es gibt keine
automatische Schriftverkleinerung. Die letzte Probenstrecke demonstriert
Fortsetzungen und den überlangen Eintrag. Ihre Absatzmarken dienen der Prüfung,
nicht der späteren Benutzeroberfläche.

## Abnahmegrenze

Beide Renderer erhalten identische Daten und dieselben Fonts. Der PDF-Prüfer
kontrolliert A4 mit höchstens 0,5 pt Rundungstoleranz, beide Ausrichtungen,
Texterhalt einschließlich aller Absatzmarken, Schrifteinbettung, Mindestgröße,
Seitenränder und wiederholbare Text-/Pixelinhalte. Wiederholungsköpfe dürfen
einen langen Textstrom unterbrechen, aber keine Wörter verlieren.

Die Sichtprüfung beurteilt zusätzlich Abschneiden, Überlagerungen, Tabellenköpfe
und Lesbarkeit. Sie wird nie automatisch durch den technischen Prüfer erteilt.
Eine erfolgreiche Probe bestätigt den Renderer und den Entwurf; vollständige
Feldprojektion, Schrift-/Layoutfeinschliff mit echten Daten und Papierabnahme
bleiben DOC-002 bis DOC-007 beziehungsweise QA-004.
