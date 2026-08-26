# ADR 0012: Private Fachkonformität

- Status: akzeptiert
- Datum: 2026-08-26

## Kontext

Die öffentliche Engine soll vollständig prüfbar bleiben, ohne private
DSA-Regeldaten in das Code-Repository zu übernehmen. JSON Schema allein erkennt
zudem keine katalogübergreifenden Invarianten wie lückenhafte Würfeltabellen oder
widersprüchliche Paketoperationen.

## Entscheidung

- `heldenprogramm-rule-data` stellt mit `pruefe_regeldaten` eine reine,
  deterministische Strukturprüfung bereit. Jedes `Regeldatenproblem` enthält
  stabilen Code, JSON-Pfad, Quelle und deutsche Meldung.
- Die Regel-Engine prüft das Regelpaket vor jeder Auswertung. Ein strukturell
  inkonsistentes Paket ist ein Systemfehler; falsche oder unvollständige
  Benutzerentscheidungen bleiben dagegen lesbare fachliche Prüfergebnisse.
- Die 172 privaten Fachfälle verwenden das echte DATA-004-Regelpaket. Jeder Fall
  behält Test-ID und Rust-Testnamen; `qa/coverage.json` bildet gemeinsam mit der
  Spezifikation und den Rust-Registrierungen die verbindliche Sollmenge.
- Der Konformitätsrunner baut das Paket in einem temporären Verzeichnis,
  verifiziert es, übergibt seinen Pfad ausschließlich per
  `HELDENPROGRAMM_RULEPACK` und entfernt es anschließend.
- Die private CI bindet den Code nicht über einen beweglichen Branch, sondern
  über einen vollständigen Commit-SHA ein. Der Zugriffsschlüssel erhält nur
  Leserechte auf Inhalte des Code-Repositorys.

## Folgen

Das öffentliche Windows-Gate benötigt keine privaten Daten. Die private
Ubuntu-Konformität kann dennoch exakt reproduzieren, welche Code- und
Regeldatenstände gemeinsam die 172 Fälle bestanden haben. Regelpakete und
Prüfausgaben werden weder versioniert noch als CI-Artefakte veröffentlicht.
