# ADR 0017: Reproduzierbare v0.1-Abnahme

## Status

Akzeptiert.

## Kontext

Die vorhandenen Schema-, Fach-, Speicher- und React-Tests belegen einzelne
Eigenschaften des Systems. Für die private v0.1 muss zusätzlich nachvollziehbar
sein, welches Abnahmekriterium durch welchen tatsächlich ausgeführten Test
belegt wird. Kritische Desktop-Abläufe müssen dabei eine echte Tauri-EXE, das
private Regelpaket und die produktive Rust-Speicherschicht verwenden, ohne von
interaktiven Windows-Dialogen abhängig zu sein.

## Entscheidung

- Das private Regel-Repository hält eine versionierte Abnahmematrix. Jede
  QA-002- und M5-Anforderung verweist auf stabile Rust-, Vitest-, E2E- oder
  Gate-Nachweise in genau einem der beiden Repositories.
- Deterministische `proptest`-Läufe mit 256 Fällen und festem Seed prüfen
  Rundung, GP-/AP-Salden, Eigenschaftsendwerte, Idempotenz und die
  Reihenfolgeunabhängigkeit geordneter Sammlungen.
- WebdriverIO steuert eine instrumentierte Release-EXE. Regelpaketprüfung,
  Wizard-IPC, Regelauswertung und Dateispeicherung bleiben produktiv; nur die
  drei nativen Dialogbefehle erhalten kontrollierte Testantworten.
- Das Cargo-Feature `e2e`, die globale Tauri-API und die WDIO-Capabilities sind
  ausschließlich in einer separaten Testkonfiguration aktiv. Neben den beiden
  Pluginrechten benötigt der eingebettete Dienst das lesende
  `wdio:allow-get-window-states`, um das Testfenster zuverlässig zu fokussieren.
- Ein Produktionsgrenzen-Gate prüft Featurebaum, Konfiguration, Capabilities
  und gebauten Frontend-Code. Der normale Release-Build darf keinerlei
  WDIO-Instrumentierung enthalten.
- Der private Windows-Runner baut das Regelpaket temporär und deterministisch,
  führt die Matrixprüfung und die sechs Desktop-Szenarien seriell ohne Retry
  aus und entfernt alle temporären Dateien auch nach Fehlern.

## Folgen

Die v0.1-Abnahme ist vom fachlichen Kriterium bis zum ausgeführten Test
rückverfolgbar. Der öffentliche Windows-Job bleibt ohne private Daten
ausführbar; die echte Desktop-Abnahme läuft im privaten Repository gegen einen
vollständigen, festgeschriebenen Code-Commit. Native Windows-Dialoge selbst,
Installer, Signierung und globale Coverage-Schwellen bleiben außerhalb von
QA-002.
