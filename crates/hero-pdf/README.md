# A4-PDF-Dienst

Der Dienst verarbeitet `HeldendokumentDto` und erzeugt PDF 1.7, ohne den Helden
oder sein Regelpaket zu ändern. Architektur: [ADR 0027](../../docs/adr/0027-a4-pdf-dienst.md).
Es gibt noch keinen Druckbefehl im Wizard.

## Vorbereitung

Node 24.19.x, pnpm 11.19.x und Rust 1.93.1 bleiben erforderlich. Die
PDF-Laufzeit benötigt weder Python noch eine Typst-Installation; sämtliche
Ressourcen werden mit der Anwendung geliefert.

```powershell
pnpm docs:pdf:prepare
# Alternativ vollständig aus einem lokalen, gepinnten Archiv:
pnpm docs:pdf:prepare --archive 'C:\Werkzeuge\typst-x86_64-pc-windows-msvc.zip'
```

Der explizite Vorbereitungsschritt prüft alle SHA-256-Pins und kopiert Ressourcen
in das ignorierte Tauri-Ressourcenverzeichnis. Normale Prüf- und Renderaufrufe
laden nichts nach. Bei fehlenden Ressourcen wird die Vorbereitung verlangt.
Bei Änderungen an Vorlage oder Schriften müssen Manifest und PDF-Nachweise nach
fachlicher und visueller Prüfung ausdrücklich erneuert werden.

## Aufruf und Abnahme

```powershell
cargo run --locked -p heldenprogramm-hero-pdf --bin render-hero-pdf -- `
  'C:\QA\druckdatensatz.json' `
  'C:\Projekt\apps\desktop\src-tauri\pdf-resources' `
  'C:\QA\Ausgabe' --duplex --quellen
```

Das ausdrücklich angegebene Verzeichnis erhält `heldendokument.pdf` und
`rendernachweis.json`. Der Dienst selbst gibt Bytes zurück; nur die QA-CLI
schreibt diese Ausgaben. Sie überschreibt keine Heldendateien.

`pnpm docs:pdf:check` erzeugt neun neutrale Muster, wiederholt die Ausgabe und
prüft die tatsächlichen PDFs sowie den Aufruf aus Tauri. Für diesen Prüfschritt
wird Python mit **PyMuPDF 2.0** benötigt. `HELDENPROGRAMM_PDF_PYTHON` kann den
Interpreter explizit festlegen. Die Ergebnisse liegen unter `.cache/doc003`.
Der Gesamtcheck enthält dieses Gate. Die zusätzliche private PDF-Abnahme läuft
im Windows-Job des Regelwerks; Ubuntu-Konformität benötigt keinen Renderer.

Die technische Prüfung bestätigt keine Sichtprüfung. Alle endgültigen Seiten
müssen aus dem PDF gerendert und auf Abschneiden, Überlagerungen und Lesbarkeit
geprüft werden. Physischer Papierdruck bleibt QA-004.
