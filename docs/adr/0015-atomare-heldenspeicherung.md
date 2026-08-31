# ADR 0015: Atomare Heldenspeicherung und Wiederherstellung

- Status: akzeptiert
- Datum: 2026-08-31

## Kontext

ADR 0009 trennt den versionierten Heldendateivertrag bewusst von konkreten
Dateisystemzugriffen. Ein Schreibabbruch darf weder die letzte lesbare Fassung
zerstören noch eine beschädigte Zieldatei als vermeintlich gültige Sicherung
übernehmen. Gleichzeitig muss die Anwendung Änderungen außerhalb der laufenden
Sitzung erkennen und ältere Formate ohne stilles Zurückschreiben öffnen können.

## Entscheidung

- `heldenprogramm-hero-storage` bildet die Dateisystemgrenze. Das Crate begrenzt
  Heldendateien auf 16 MiB, verwendet den strikten Loader aus `hero-file` und
  berechnet einen SHA-256-Fingerabdruck über die gelesenen Originalbytes.
- Speicherziele müssen absolut sein und auf `.held.json` enden. Temporärdatei,
  Ziel und Sicherung liegen im selben Verzeichnis.
- Neue Inhalte werden vollständig in eine exklusive Temporärdatei geschrieben
  und synchronisiert. Unter Windows schließt `MoveFileExW` einen Erstsave und
  `ReplaceFileW` ein Überschreiben ab.
- Nur eine bereits gültige Heldendatei darf ersetzt werden. Ihre unveränderten
  Bytes werden beim erfolgreichen Austausch unter `<datei>.bak` zur einzigen
  Sicherung. Beschädigte, fremde und zukünftige Formate bleiben unangetastet.
- Eine gebundene Sitzung speichert den Fingerabdruck des gelesenen Standes. Eine
  Abweichung vor dem nächsten normalen Speichern ist ein Konflikt; nur
  `Speichern unter` darf danach einen neuen Zielpfad wählen.
- Migrationen und kanonische Neuberechnungen geschehen im Speicher und markieren
  den Zustand als ungespeichert. Automatisches Zurückschreiben findet nicht
  statt.
- Eine Sicherung wird nur angeboten, wenn die Hauptdatei nicht geladen werden
  kann und die Sicherung selbst strikt gültig, zum aktiven Regelpaket passend und
  auswertbar ist. Der bewusst geöffnete Rettungsstand bleibt ungebunden und kann
  nur über `Speichern unter` persistiert werden.
- Das Tauri-Dialog-Plugin stellt lediglich Öffnen-, Speichern- und
  Meldungsdialoge bereit. Dateiinhalte werden ausschließlich durch die eigenen
  Rust-Befehle gelesen oder geschrieben; es gibt keine Filesystem-Capability für
  die Weboberfläche.

## Folgen

Ein simulierter Abbruch vor dem nativen Commit lässt Ziel und bestehende
Sicherung unverändert. Öffnen und Speichern können die aktuelle Wizard-Sitzung
erst nach vollständiger Prüfung austauschen. Die Oberfläche muss ungespeicherte
Zustände vor Neu, Öffnen und Schließen durch `Speichern`, `Verwerfen` oder
`Abbrechen` schützen. Autosave, Sicherungshistorien, Verschlüsselung und der
historische HLD-Import bleiben außerhalb dieser Entscheidung.
