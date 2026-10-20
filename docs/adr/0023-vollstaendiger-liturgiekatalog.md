# ADR 0023: Vollständiger Liturgiekatalog

- Status: akzeptiert
- Datum: 2026-10-20

## Entscheidung

DATA-005C erfasst den vollständigen Liturgiekatalog der zweiten, überarbeiteten
Auflage des Liber Liturgium (2015). Die zwölf Segnungen, Kultzuordnungen und
Varianten gehören dazu, einschließlich karmaler Hochschamanen und des Namenlosen.
Anwendbare offizielle Errata haben Vorrang. Bereits eingearbeitete und ausdrücklich
zurückgenommene Korrekturen werden unterschieden. WdG2 und WdH3 ergänzen benötigte
Regeln; weitere Liturgiesammlungen und magische Schamanenrituale liegen außerhalb
der Vollständigkeitsgrenze.

Schema v5 erweitert Liturgie- und Weiheeinträge. Historische Schemas v1 bis v4
bleiben eingefroren. Rust erzeugt die Schemas und TypeScript-Verträge; der private
Snapshot wird bytegleich und checksum-gesichert übernommen. Das Regelpaket erhält
`0.2.0-alpha.2`; Paketformat v2, Heldendateiformat v4 und App-Version bleiben
unverändert.

Feste Werte, Einheiten, Intervalle, Grund- und Variantengrade sowie Gesamtkosten
und darin enthaltene permanente Kosten sind typisiert. Formeln, bedingte
Wirkungen und komplexe Regeln werden als quellenbelegte, nicht ausführbare
Beschreibungen gepflegt. Es entsteht keine Liturgie-Ausführungsengine.

Herkunft und Erlernbarkeit sind getrennt. Allgemeine Liturgien können auch
außerhalb ihrer bekannten Herkunft erlernbar sein. Spezielle Liturgien benötigen
einen passenden Kultzugang. Gruppen und regionale Einschränkungen bleiben
ausdrücklich erkennbar. Kultprofile enthalten Mirakelzuordnungen, Auswahlgruppen
und optionale primäre Segnungen. Die Anwendungskenntnis kann bei karmalen
Hochschamanen die entsprechende Ritualkenntnis statt Liturgiekenntnis sein.

Varianten besitzen stabile IDs, kultbezogene Namen, Erwerbsart, Voraussetzungen
und benannte Änderungen. Separates Lernen und spontane Aufstufung sind
unterschiedliche Sachverhalte. Eine gewährte Startliturgie wird nicht nachträglich
an den Voraussetzungen für späteres Lernen gemessen.

## Datenqualität und Kompatibilität

Quelleninventar, alphabetisches Register, Schnellreferenzen und Vollbeschreibungen
werden gegeneinander geprüft. Die Vollbeschreibungen haben bei Registerfehlern
Vorrang. Quellenlücken und offene Fremdreferenzen sind nur mit einzeln geprüfter
Freigabe im Inventar zulässig. Unbekannte Werte werden nicht durch Null oder
vermeintlich naheliegende Werte ersetzt.

Der unbelegte bisherige Liturgieplatzhalter wird aus dem aktiven Katalog entfernt
und im privaten Inventar als ausgeschiedene Alt-ID dokumentiert. Er wird nicht als
Alias einer anderen Liturgie weitergeführt. Bestehende Heldendateien behalten
ihre gespeicherte Paketbindung; weder IDs noch Paketversionen werden automatisch
umgebunden.

Die privaten Quellenprüfungen und das Liturgie-Coverage-Gate ergänzen die
bestehenden Gesamt-, Paket- und Fachprüfungen. Private Texte bleiben im
Regelwerk-Repository. Katalogdaten stellen die Grundlage für die spätere
Lernverwaltung und den Geweihtenbogen bereit, führen diese Funktionen aber nicht
ein.
