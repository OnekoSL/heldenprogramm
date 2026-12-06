# ADR 0047: Öffentliche Testverteilung mit privaten Quellen

- Status: akzeptiert
- Datum: 2026-12-06
- Ändert ADR 0003 und ADR 0020 ausschließlich für die hier bezeichnete Testausgabe.

## Kontext

Der Projektinhaber möchte einen öffentlichen Download für freiwillige Tester
auf seiner Webseite verlinken. Er hat ausdrücklich bestätigt, dass das benötigte
Regelpaket öffentlich weitergegeben werden darf. Ihm wurde erläutert, dass diese
Daten im Download auslesbar bleiben, auch wenn das Quellrepository privat ist.
Diese dokumentierte Projektfreigabe ersetzt keine allgemeine Code- oder Datenlizenz
und behauptet keine unabhängig geprüfte Rechtefreigabe durch Dritte.

## Entscheidung

- `OnekoSL/heldenprogramm` bleibt öffentlich. `OnekoSL/regelwerk` bleibt privat.
- Die vier vorhandenen, geprüften Originalartefakte von `v0.1.0` werden als
  öffentliche Vorabversion unter `OnekoSL/heldenprogramm` bereitgestellt:
  Windows-Installer, portables ZIP, Herkunftsmanifest und SHA-256-Prüfsummen.
- Das enthaltene Regelpaket ist `0.1.0-alpha.1` mit Schema 2. Neuere Arbeitsstände
  sind nicht Teil dieses Downloads. Programmdateien und Paket werden nicht neu
  gebaut oder still gegen aktuellere Dateien ausgetauscht.
- Manifest, Prüfsummen und öffentliches Code-Tag müssen übereinstimmen. Der
  Code-Commit lautet `0459081bfc7caa73780422106896235ef6f01b75`.
- Buchseiten, Quellensammlungen, Import-Snapshots, interne Arbeitsdaten und eigene
  Heldendateien werden nicht veröffentlicht. Das Regelwerk-Repository wird
  nicht gespiegelt.
- Die historische Anleitung im unveränderten ZIP nennt die damalige Ausgabe
  weiterhin privat. Die öffentlichen Release-Hinweise erläutern die neue Freigabe.
- Die öffentliche Ausgabe ist unsigniert und bleibt als Testversion gekennzeichnet.
  Öffentliche Releases werden nach vollständigem Upload unveränderlich veröffentlicht.
- Fehler werden über Issues gemeldet; sensible Sicherheitsmeldungen über
  GitHubs privaten Meldeweg. Tester erhalten keine Schreibrechte.

## Repository-Schutz

Der öffentliche Hauptzweig verlangt Pull Requests und erfolgreiche Qualitätsprüfungen;
Löschen und Force-Push sind gesperrt. Secret Scanning, Push Protection und Dependabot
werden aktiviert. Actions sind auf benötigte Anbieter und vollständige Commit-SHAs
begrenzt; das Standardtoken bleibt nur lesend.

Die vorhandenen Windows-Runner bleiben auf ausdrücklichen Wunsch lokal. Alle externen
Workflow-Läufe im öffentlichen Repository benötigen vorab eine manuelle Freigabe nach
Prüfung des gesamten Beitrags. Dies isoliert den Rechner nicht. Ein Fork-Filter in der
Workflow-Datei ist keine unabhängige Sicherheitsbarriere. Das private Repository führt
keine Fork-Workflows aus. Bestehende Ubuntu-Jobs und der bisherige private Release-Build
bleiben bei GitHub.

## Grenzen

`REL-002` bleibt für die allgemeine Lizenzierung und weitere Veröffentlichungen offen.
Die kostenlose private Repository-Konfiguration bietet hier weder Branchschutz noch
GitHub Secret Scanning/Push Protection; GitHub lehnt diese Einstellungen ab.
Dependabot-Warnungen und minimale Workflow-Berechtigungen gelten auch dort.

Öffentlich bereits heruntergeladene Kopien werden durch das Privatstellen nicht
zurückgerufen. Diese Änderung ersetzt keine vollständige Anwendungssicherheitsprüfung
und behebt nicht automatisch alle gemeldeten Abhängigkeitsschwachstellen.
