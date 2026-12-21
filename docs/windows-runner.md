# Lokale Windows-Runner

Seit 2026-11-15 laufen die Windows-Jobs auf dem lokalen Windows-Rechner.
GitHub Actions löst die Jobs weiterhin aus und protokolliert ihre Ergebnisse.
Die Ubuntu-Jobs für Dokumentation und Fachkonformität bleiben bei GitHub.

## Zuordnung und Zeitlimits

| Repository       | Job                      | Runner                         | Zeitlimit   |
| ---------------- | ------------------------ | ------------------------------ | ----------- |
| `heldenprogramm` | `Quality / windows`      | `local-windows-heldenprogramm` | 90 Minuten  |
| `regelwerk`      | `Acceptance / windows`   | `local-windows-regelwerk`      | 120 Minuten |
| `regelwerk`      | `Documentation / ubuntu` | `ubuntu-latest`                | 15 Minuten  |
| `regelwerk`      | `Conformance / ubuntu`   | `ubuntu-latest`                | 150 Minuten |

Beide Windows-Runner tragen `self-hosted`, `Windows`, `X64` und
`helden-windows`. Sie sind getrennt beim jeweiligen Repository registriert;
`heldenprogramm` ist öffentlich und `regelwerk` privat.
Auf ausdrücklichen Wunsch bleiben beide Windows-Runner lokal.
Im öffentlichen Repository müssen Workflow-Läufe aller externen Beitragenden
serverseitig freigegeben werden. Vor einer Freigabe den gesamten Beitrag,
einschließlich Workflow-Dateien, Installationsskripten und Abhängigkeiten prüfen.
Der zusätzliche Fork-Filter im Workflow ist durch einen Pull Request veränderbar
und stellt allein keine Sicherheitsgrenze dar. Ohne diese Prüfung keine externen
Workflow-Läufe auf dem lokalen Rechner freigeben.
Jeder Windows-Job begrenzt Cargo auf vier parallele Build-Aufgaben, damit
gleichzeitige Builds den virtuellen Speicher des Rechners weniger belasten.
Die Fachkonformität prüft weiterhin alle Fälle; die Windows-Abnahme führt
anschließend ihre vollständigen PDF-, Import- und Desktop-Prüfungen aus.

## Lokale Installation

Die Runner liegen unter `J:\gh-runners\heldenprogramm` und
`J:\gh-runners\regelwerk`. Ihre `_work`-Verzeichnisse enthalten ausschließlich
CI-Checkouts. Die Entwicklungs-Checkouts unter `J:\Projekte` werden nicht benutzt.

Der offizielle Runner wird anhand seiner veröffentlichten SHA-256-Prüfsumme
geprüft und je Repository mit einem kurzlebigen Registrierungstoken eingerichtet.
Die Tokens und erzeugten Runner-Zugangsdaten gehören nicht in Git.
Die Runner-Anwendung aktualisiert sich automatisch.

Unter `J:\gh-runners\tools` liegen eigene Kopien von PowerShell 7 und
Python 3.12 sowie je Repository eine Python-Umgebung mit `PyMuPDF==2.0`.
Die erste Einrichtung verwendet die lokal vorhandenen Laufzeiten
PowerShell 7.6.9 und Python 3.12.14. System-Python wird nicht verändert.
Git, Rustup mit der festgeschriebenen Rust-Toolchain, die MSVC-Buildwerkzeuge
und WebView2 müssen auf dem Rechner verfügbar sein.
Node und pnpm richtet der Workflow in den festgeschriebenen Versionen ein.

Die Windows-Aufgabenplanung startet jeweils eine Aufgabe
`Heldenprogramm Runner - heldenprogramm` beziehungsweise
`Heldenprogramm Runner - regelwerk` bei Anmeldung des eingerichteten Benutzers.
Sie laufen mit normalen Benutzerrechten in dessen interaktiver Sitzung;
die Desktop-Abnahme kann dort ihre Tauri-Testfenster öffnen.
Der Rechner muss eingeschaltet und die Sitzung für Desktop-Tests verfügbar sein.
Es wird keine automatische Windows-Anmeldung eingerichtet.

Die Aufgaben rufen `J:\gh-runners\start-runner.ps1` auf. Das ist eine Kopie von
[`scripts/start-windows-runner.ps1`](../scripts/start-windows-runner.ps1).
Nach Änderungen am Startskript die lokalen Runner im Leerlauf stoppen,
die Kopie erneuern und wieder starten.

## Caches und Python

Das Startskript setzt pro Runner:

- `HELDENPROGRAMM_CI_CACHE_ROOT` auf
  `J:\gh-runners\cache\<Repository>`;
- `HELDENPROGRAMM_PDF_PYTHON` auf
  `J:\gh-runners\tools\python-<Repository>\Scripts\python.exe`;
- `PNPM_CONFIG_STORE_DIR` auf einen eigenen `pnpm-store` im Cache;
- `AGENT_TOOLSDIRECTORY` auf einen eigenen Werkzeugcache unter `tools`.

[`scripts/prepare-windows-ci.ps1`](../scripts/prepare-windows-ci.ps1) prüft
Python 3.12 und verknüpft `target` jedes CI-Checkouts per NTFS-Junction mit
einem getrennten externen Rust-Build-Cache. Dadurch funktionieren die bestehenden
Build-, PDF- und E2E-Skripte mit ihren bisherigen `target`-Pfaden.
Der normale Checkout-Cleanup entfernt die Junction, erhält aber den externen
Cache. Dieses Verhalten wurde mit Git auf dem eingerichteten Rechner geprüft.
Ein unerwartetes vorhandenes `target`-Verzeichnis wird nicht überschrieben.

Der Code-Cache `J:\gh-runners\cache\heldenprogramm` ist wegen seines
Platzbedarfs zusätzlich auf
`C:\Users\nukun\AppData\Local\HeldenprogrammCI\cache\heldenprogramm`
verknüpft. Die privaten Abnahme-Caches liegen weiterhin auf `J:`.

Die private Abnahme besitzt eigene Caches für Code und Fachtests. Sie verwendet
weiterhin genau den Code-SHA aus `regelwerk/qa/upstream-code.json` und den
öffentlichen Code-Checkout ohne zusätzlichen Leseschlüssel. Private Pakete und Heldendateien bleiben lokal;
der Workflow lädt keine Prüfartefakte hoch.

## Betrieb

Status und letzte Ergebnisse sind in GitHub Actions sowie lokal verfügbar:

```powershell
Get-ScheduledTask -TaskName 'Heldenprogramm Runner - *'
Get-Content 'J:\gh-runners\heldenprogramm\listener.log' -Tail 20
Get-Content 'J:\gh-runners\regelwerk\listener.log' -Tail 20
```

Ein einzelner Runner lässt sich über seine Aufgabe starten oder stoppen:

```powershell
Start-ScheduledTask -TaskName 'Heldenprogramm Runner - heldenprogramm'
Stop-ScheduledTask -TaskName 'Heldenprogramm Runner - heldenprogramm'
```

Vor Wartung in den GitHub-Runner-Einstellungen prüfen, dass kein Job läuft.
Ausführliche Runner-Diagnosen liegen im jeweiligen `_diag`-Verzeichnis.
Ein offline geschalteter Runner lässt neue Windows-Jobs warten; es gibt keinen
automatischen Wechsel auf einen GitHub-gehosteten Windows-Rechner.
