# ADR 0037: Kontextgebundene Paket-SF-Auswahl

- Status: akzeptiert
- Datum: 2026-11-15

## Anlass

Manche parametrierten Paketangebote setzen einen passenden beruflichen Kontext
voraus. Eine freie Variantenliste bildet diese Einschränkung nicht ab. Der
Kontext begründet das Angebot, während ein Lernbeleg dessen separate
Aufenthaltsanforderung erfüllt.

## Entscheidung

Regeldatenschema 13 ergänzt `Kontextauswahl` mit einer Beschreibung und
quellengebundenen Optionen. Jede Option bestimmt eine eindeutige Ausprägung und
ihre Voraussetzungen. Rust filtert die tatsächlich angebotenen Optionen; der
Wizard zeigt Kontextbezeichnung, Ausprägung und Quelle aus dieser Projektion.
Auch eine einzelne Option verlangt eine ausdrückliche Wahl. Unbekannte oder
unerfüllte Voraussetzungen eröffnen kein Angebot.

Jede Ausprägung kommt innerhalb einer Bindung höchstens einmal vor. Damit
repräsentiert die bestehende gespeicherte Varianten-ID eindeutig auch die
Kontextwahl; eine zusätzliche Heldenfeld- oder Dateiformatmigration ist unnötig.
Die Anwendung trennt die Auswahl von Lernbeleg und Erwerbsentscheidung.

Ein bewusster Ausprägungswechsel leert den alten Lernbeleg. Eine durch einen
Paketwechsel ungültig gewordene Eingabe bleibt als unwirksamer Konflikt sichtbar.
Die bestehenden Regeln für quelllokale Entfernungen, fremde Vergaben und eigene
Käufe gelten unverändert. Ein Angebot ohne passende Optionen erzeugt keine
Ersatzwahl und keine automatische SF.

## Folgen und Prüfung

Neue Kontextbindungen verlangen Schema 13 in Paket und Ursprungsdokument.
Snapshots 7–12 bleiben unverändert. Heldendateiformat 6 bleibt bestehen.
Neutrale Rust- und UI-Tests prüfen Projektion, ausdrückliche Wahl, Schema- und
Eindeutigkeitsprüfung sowie den Erhalt widersprüchlicher Altstände. Private
Quellen, Fallmatrix und Regeldaten bleiben im Regelwerk-Repository.
