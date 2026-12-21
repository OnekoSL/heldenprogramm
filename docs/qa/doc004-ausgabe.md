# DOC-004: Ausgabeprüfung

Status: Implementierung vorhanden; die eigenständige DOC-004-Abnahme bleibt
bis zum tatsächlichen Bediennachweis des nativen Druckdialogs offen.

## Automatisierte Prüfungen

- `pnpm docs:output:check`: echte Abschnittsausgaben „Besitz, Kampf“ und
  „Talente“, unveränderte Eingaben, zweimal bytegleiche PDFs, PDF-Texte,
  Schrifteinbettung, neue Seitenfolge/Duplexränder und Windows.Data.Pdf-Seitenbilder.
- `pnpm test:web`: Stale-Sperre, Mindestabschnitt, Reihenfolge,
  Überschreibbestätigung, Speichern-Abbruch, Heldenwechsel und StrictMode.
- `cargo test --locked -p heldenprogramm-hero-print`: atomare Speicherung,
  geänderte Ziele, Seitenparität/Kopien sowie neutraler GDI-Ausgabefall ausschließlich
  nach Microsoft Print to PDF. Voraussetzung für diesen Windows-Fall:
  `pnpm docs:pdf:check` und installierter Microsoft-PDF-Drucker.
- Privates `pnpm qa:e2e`: die sieben bestehenden Windows-Szenarien plus
  `e2e-doc004-vorschau-speichern-001` und `e2e-doc004-auftragslebensdauer-002`.
  Die neuen Fälle prüfen echte Vorschauseiten, bytegleiche Speicherung,
  Optionenänderung, Abbruch, überholte Aufträge und unveränderte Heldendaten.

Der GDI-Test prüft den eigentlichen Ausgabepfad, ersetzt aber keine Bedienprüfung
von PrintDlgEx. Die Dialog-Mocks in UI-/E2E-Tests ersetzen ebenfalls keine native
Dialogabnahme. Im aktuellen Arbeitslauf scheitert das native UI-Prüfwerkzeug schon
beim Start mit `windows sandbox failed: helper_unknown_error`; dies ist ein
Werkzeugfehler und kein erfolgreich geprüfter Dialog.

Lokale öffentliche Nachweise liegen unter `.cache/doc004`, private Nachweise
unter `../regelwerk/.cache/doc004`. Erzeugte PDFs, Bildschirmbilder und Helden
werden nicht eingecheckt. Das private Prüfprotokoll hält Status und Prüfsummen fest.

## Noch erforderliche native Dialogprüfung

Mit dem normalen Produktionsbuild und einem synthetischen Entwurf durchführen:

1. Die Anwendung über den bestehenden lokalen Starter mit dem gebundenen
   Regelpaket öffnen; Druckvorschau aufrufen, ohne die Heldendatei zu speichern.
2. „Drucken …“ betätigen und PrintDlgEx abbrechen. Es darf kein Druckauftrag
   entstehen; PDF speichern und ein erneuter Druckaufruf müssen weiter möglich sein.
3. Erneut „Drucken …“, ausschließlich **Microsoft Print to PDF** wählen.
   A4, tatsächliche Größe, eine Kopie und einen gültigen Seitenbereich bestätigen.
   Einen neuen Dateinamen im persönlichen QA-Ausgabeordner wählen.
4. Das Ergebnis öffnen und Seitenzahl, A4, Orientierung, vollständige Inhalte und
   unveränderte Größe prüfen. Die App meldet „an Windows übergeben“.
5. Duplexränder mit gerader Startseite ablehnen lassen; mehrere unsortierte Kopien
   bei Duplexrändern ebenfalls ablehnen lassen. Nach jeder Ablehnung muss ein
   neuer gültiger Auftrag möglich bleiben.
6. Datum, Betriebssystem, gewählte Optionen und Ergebnisse protokollieren.
   Erst nach erfolgreicher Prüfung DOC-004 auf `done` setzen.

Es werden keine automatischen Aufträge an physische Drucker gesendet.
Die Papierabnahme verbleibt bei QA-004 und schließt später Begleiterbögen ein.

## Historischer Kompatibilitätsstand und Folgeumfang

Beim ursprünglichen DOC-004-Implementierungsstand blieben Druckvertrag v1,
Layout v1, Heldendatei v4, Regeldatenschema v6, Paketformat v2,
Regelpaket `0.2.0-alpha.3` und App-Version erhalten. Diese Angaben beschreiben
den damaligen Prüfumfang; der aktuelle RKP-Arbeitsstand verwendet
Heldendatei v6, Regeldatenschema v26 und Regelpaket `0.2.0-alpha.48`.
Die native Dialogabnahme bleibt auch nach dieser Weiterentwicklung offen.
Die damalige QA-Feldmatrix v2 erweitert ausschließlich die zulässigen Folgeaufgaben um DOC-008;
das historische DOC-001-Prüfschema bleibt im Prototypverzeichnis unverändert.
Der [Begleiterplan](../plans/tierbegleiter.md) beschreibt die folgenden Arbeitspakete.
