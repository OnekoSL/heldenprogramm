# Sicherheit

Das Heldenprogramm befindet sich in Entwicklung. Sicherheitsmeldungen zur
aktuellen Testausgabe und zum aktuellen Stand von `main` sind willkommen.
Für ältere Testausgaben gibt es keine zugesicherte Versorgung mit
Sicherheitskorrekturen.

## Eine Sicherheitslücke melden

Bitte verwende die
[vertrauliche Sicherheitsmeldung auf GitHub](https://github.com/OnekoSL/heldenprogramm/security/advisories/new).
Eröffne für vermutete Sicherheitslücken kein öffentliches Issue und veröffentliche
keine Zugangsdaten oder ausnutzbaren Details in Kommentaren.

Hilfreich sind die betroffene Programmversion, die Windows-Version, eine
Beschreibung der möglichen Auswirkung und Schritte zum Nachstellen mit
erfundenen Beispieldaten. Persönliche Heldendateien, private Regeldaten,
MCP-Verbindungstoken und andere Zugangsdaten gehören nicht in einen Bericht.
Falls ein Zugangsschlüssel bereits öffentlich geworden ist, widerrufe ihn beim
betroffenen Dienst; das Löschen des sichtbaren Textes allein macht ihn nicht
wieder geheim.

Für gewöhnliche Bedienfehler oder falsche Programmausgaben gibt es das
[öffentliche Fehlerformular](https://github.com/OnekoSL/heldenprogramm/issues/new?template=bug_report.yml).
Bereinige dort auch Screenshots und Protokollauszüge um persönliche Namen und
Dateipfade.

## Testausgaben verwenden

- Lade Testausgaben ausschließlich über die
  [Releases dieses Repositorys](https://github.com/OnekoSL/heldenprogramm/releases)
  herunter. Prüfe angebotene SHA-256-Prüfsummen vor dem Start.
- Teste mit Kopien deiner Dateien und bewahre Sicherungen getrennt auf.
- Die lokale KI-Steuerung wird ausdrücklich in der Anwendung aktiviert.
  Ihre angezeigte Verbindungskonfiguration enthält ein Zugriffstoken und gehört
  nur in einen vertrauenswürdigen KI-Client. Trenne die Verbindung nach dem Test.

## Öffentliche Entwicklung

Die CI verwendet einen lokal betriebenen Windows-Runner mit lesendem
Repository-Token. Ihre Qualitätsgates benötigen keine privaten Regeldaten.
Die verwendeten Actions sind auf vollständige Commit-SHAs festgelegt;
Dependabot schlägt Aktualisierungen für Actions sowie JavaScript- und
Rust-Abhängigkeiten vor.

Pull Requests können auch Workflow-Dateien verändern. Deshalb sind Bedingungen
innerhalb einer Workflow-Datei keine verlässliche Sicherheitsgrenze für den
lokalen Runner. Für alle externen Beitragenden ist zusätzlich die serverseitige
Freigabe von Workflow-Läufen erforderlich. Vor einer solchen Freigabe müssen
auch Änderungen an Workflows, Buildskripten und Abhängigkeiten geprüft werden:
Freigegebener Code wird auf dem lokalen Runner ausgeführt.
