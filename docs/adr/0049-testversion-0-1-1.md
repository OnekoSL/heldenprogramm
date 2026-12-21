# ADR 0049: Öffentliche Testversion 0.1.1

- Status: akzeptiert
- Datum: 2026-12-06
- Erweitert ADR 0047 um die ausdrücklich beauftragte neue Testausgabe.

## Entscheidung

Die App erhält einheitlich Version `0.1.1`. Die privaten Regelquellen werden
nicht geändert: Ihr aktueller Paketbau erzeugt `0.2.0-alpha.34` mit Schema 23
und Paketformat 2. Die bisher veralteten Release-Pfade werden auf dieses Paket
abgestimmt. Heldendateiformate und vorhandene Paketbindungen bleiben erhalten.

Der Build erfolgt lokal auf Windows aus zwei sauberen, festgeschriebenen
Checkouts mit `pnpm release:build` im Regelwerk-Repository. Das private Repository bleibt
privat. Das Feature `private-release` bündelt das Regelpaket sowie PDF- und
MCP-Ressourcen; der normale Code-Build bleibt datenfrei. Die E2E-Plugins sind
in der ausgelieferten Anwendung nicht aktiviert.

Nach erfolgreichen Gesamtchecks, Fach- und Windows-Abnahmen sowie der
Release-Verifikation werden exakt vier Dateien als öffentliche Vorabversion
`v0.1.1` bereitgestellt: Installer, portables ZIP, Herkunftsmanifest und
SHA-256-Liste. Code-Tag und Manifest müssen denselben vollständigen Code-Commit
nennen. Zuerst werden alle Dateien in einen Entwurf geladen und geprüft;
erst danach wird das Release unveränderlich veröffentlicht. `v0.1.0` wird
weder überschrieben noch neu gebaut.

## Grenzen

Die Projektfreigabe gilt für den Testerdownload mit seinem benötigten Paket.
Buchseiten, Quellen, Arbeitsdaten und Heldendateien werden nicht veröffentlicht.
Eine allgemeine Code- oder Datenlizenz wird dadurch nicht erteilt. Die allgemeine
RKP-Fachfreigabe bleibt offen. Der Download bleibt unsigniert und als Testversion
gekennzeichnet; technische Abnahme und Prüfsummen werden im Release dokumentiert.
