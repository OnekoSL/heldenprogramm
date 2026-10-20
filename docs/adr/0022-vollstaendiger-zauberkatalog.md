# ADR 0022: Vollständiger Zauberkatalog

- Status: akzeptiert
- Datum: 2026-10-20

## Kontext

DATA-005B erweitert den privaten Katalog um alle in LC2 belegten Zauber,
einschließlich eigenständig zu lernender Formeln aus Sammel- und
Variantenbeschreibungen. Der Katalog soll Erstellungs- und Anwendungsdaten
bewahren, ohne eine automatische Zauberausführung einzuführen.

## Entscheidung

Regeldatenschema v4 ergänzt vollständige Zauberdatensätze. Historische Schemas
v1 bis v3 bleiben eingefroren. Paketformat v2, Heldendateiformat v4 und die
App-Version bleiben unverändert; das private Regelpaket erhält
`0.2.0-alpha.1`.

Feste Werte und Einheiten sind typisiert. Variable Formeln und Sonderregeln
werden als ausdrücklich nicht ausführbare, quellenbelegte Kurzregeln gespeichert.
Diese eng begrenzte Ausnahme ersetzt für Zauberanwendungsdaten das Verbot freier
Formeltexte aus ADR 0007. Die bestehende ausführbare Regel-Engine erhält weder
einen Formelauswerter noch eine zweite Magieregelsprache.

Zaubermerkmale sind ein eigener Typ. Verbreitung unterscheidet Tradition,
tatsächliche Repräsentation, Grad und Einschränkungen; die Repräsentationsliste
wird daraus abgeleitet. Varianten besitzen stabile IDs, Voraussetzungen,
Erschwernis, Kombinationsregeln und benannte Änderungen.

Quellenlücken werden einzeln mit betroffenem Feld und Beleg erfasst. Fehlt eine
belegte Probe oder Komplexität, bleibt das Pflichtfeld ausdrücklich `null`.
Weder ein ähnlicher Zauber noch ein Registerfehler begründet einen erfundenen
Wert. Der private Inventarabgleich erlaubt ausschließlich die einzeln
dokumentierten Quellenlücken. Nullwerte ohne passende Begründung und doppelte
Lücken sind auch in Rust ungültig.

Ein unabhängig erfasstes Quelleninventar begrenzt Vollständigkeit, Varianten,
Aliasse und erlaubte Fremdreferenzen. Die eigentlichen Beschreibungen haben bei
Registerwidersprüchen Vorrang. Nur nachweislich auf die gewählte Auflage
anwendbare offizielle Errata dürfen Regeln ersetzen. Andere Zauberkataloge und
inoffizielle Ergänzungen liegen außerhalb der Grenze.

## Folgen

Rust erzeugt Schemas und TypeScript-Verträge. Der private Snapshot wird
bytegleich und checksum-gesichert übernommen. Das Zauber-Coverage-Gate ist Teil
des Gesamtchecks und der Fachkonformität; separate Quellenprüffälle sichern
Werte unabhängig von Inventar und Erfassungshilfen.

YAML bleibt das Pflegeformat. PDF-Extraktion und Erfassungshilfen sind keine
Laufzeitabhängigkeiten. Private Texte bleiben im Regelwerk-Repository.
Bestehende Heldendateien behalten ihre gespeicherte Paketbindung; eine abweichende
Paketversion oder Prüfsumme wird weiterhin sichtbar abgelehnt.
