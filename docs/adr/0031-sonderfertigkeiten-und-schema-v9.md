# 0031: Sonderfertigkeiten, Schema v9 und Heldendatei v6

Datum: 2026-11-05. Status: akzeptiert.

Die erste private Sonderfertigkeitsgruppe benötigt mehr als formal gültige
Katalogdokumente. SF-Voraussetzungen prüfen erworbenen, tatsächlich einsetzbaren
Besitz rekursiv und unabhängig von der Reihenfolge der Profile. Zyklen liefern
keine Einsetzbarkeit. Initiative-Voraussetzungen verwenden die zuvor kanonisch
berechneten Grundwerte einschließlich Paketmodifikationen.

Schema v9 ergänzt geschlossene Wirkungstypen für Ausweichboni und situative
Probenerleichterungen. Die Engine stellt reine Abfragen bereit; Geländeabfragen
benötigen die konkrete erworbene Variante. Quellenbelegte Kurzregeln sind
ausdrücklich beschreibend. Kampfabläufe, effektive Behinderung, situative
Spielleiterentscheidungen und spätere Eigenschaftssteigerungen werden dadurch
nicht als automatisiert ausgegeben. Es gibt keine zweite Regelimplementierung
in der Oberfläche.

Erwerbsstaffeln verwenden die gespeicherte Reihenfolge eigener Käufe und
berücksichtigen bereits enthaltene Varianten. Dieselbe Variante kann nicht
mehrfach wirksam erworben werden. Echte Paketangebote werden bei jeder
Auswertung neu aufgebaut; ihre Verbilligungen kumulieren mit belegten
Merkmalsrabatten. Vom Benutzer gespeicherte berechnete Rabattbelege sind keine
Berechtigung. Ein Merkmalsrabatt ersetzt keine Paketberechtigung bei der
Generierung.

Merkmale können Sonderfertigkeiten enthalten und automatische schwächere
Merkmale aufwerten. Die Preisprüfung verwendet den Bestand vor der Aufwertung;
anschließend entfällt nur der ersetzte automatische Eintrag. Frühere eigene
Käufe und ihre Kosten verschwinden dadurch nicht. Probenerleichterungen aus
stärkerem Merkmal und enthaltener schwächerer SF verwenden das Maximum.
Talentmodifikationen werden bei jeder Auswertung aus dem Katalog neu aufgebaut.

Heldendatei v6 ergänzt den erforderlichen, explizit nullable SF-Lernbeleg mit
Aufenthaltsmonaten, längeren Unterbrechungen, Anerkennung und Begründung.
Migrationen v0 bis v5 ergänzen nur `null`. Fehlende Belege blockieren die
Voraussetzung; längere Unterbrechungen benötigen Anerkennung und Begründung.
Die JSON-Vormigration lehnt doppelte Felder ab. Regelpaketfingerabdrücke und
Originaldateien werden nicht geändert. Schema-Snapshots v1 bis v8 bleiben
unverändert; Paketformat v2 und die Reader für Regeldaten v7/v8 bleiben erhalten.

Der Referenzindex bewahrt optional die `ursprungs_schema_version` jedes
validierten Quelldokuments. Ein neuer Paketcontainer beweist keine neue
Fassung seiner unveränderten Einträge. Die historische Gleich-ID-Zuordnung
zwischen Rasse und Altersgruppe gilt deshalb weiterhin für nachweisliche
Schema-7-Einträge. Alte Schema-7-Pakete ohne dieses neue Indexfeld behalten
ihre bisherige Zuordnung. Bei Schema 8/9 ohne Herkunftsnachweis wird keine
Zuordnung angenommen. Explizite Altersreferenzen haben stets Vorrang;
ausstehende, kategoriefalsche oder fehlende Ziele bleiben blockiert.

Der bisherige RKP-Paketvertrag adressiert keine SF-Variante. Automatische
parametrisierte Vergaben und ungebundene Verbilligungsangebote bleiben deshalb
mit konkreten Prüfmeldungen blockiert. Ein direkt geprüfter parametrisierter
Zustand beweist keinen vollständigen Paket- oder Oberflächenpfad. Die Lösung
dieser allgemeinen RKP-Grenze gehört nicht zum ersten Sonderfertigkeitsimport.
