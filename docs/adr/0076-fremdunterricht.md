# ADR 0076 – Unterricht in fremder Repräsentation und Selbststudium je Formel

Akzeptiert am 18. Dezember 2026 für CORE-005

## Ausgangslage

An der [Akademie der Verformungen](../plans/lowangen-verformungen.md)
ist Garethi die Lehrsprache. Unabhängig davon sind vier Formeln
in elfischer Repräsentation regulär zugänglich.
Für persönlichen Gastunterricht ist eine Zustimmung erforderlich.
Zwei andere Formeln sind nur im Selbststudium erlernbar.
Eine Tierart muss schon für einen festen Hauszauber gewählt werden.

## Entscheidung

Schema 58 ergänzt die reguläre Lehre um drei optionale Angaben.

- `fremdunterricht` gruppiert Formeln nach Repräsentation und gegebenenfalls
  einer Bedingung für die Einzelentscheidung. Die Bedingung wird im
  Freigabetext gezeigt. Eine Entscheidung gilt für die konkrete Formel.
- `selbststudium` bezeichnet einzelne Formeln, die beim Aktivieren und
  Steigern derselben Erschwernis unterliegen. Eine Überschneidung mit
  der schulischen Lernerschwernis wird einmal berechnet.
- `tiergestalt` bindet eine Art an den Startzauber, unabhängig von einer
  abschließenden Lehrliste. Die vorhandene Speicherung der Tierart bleibt erhalten.

## Folgen

Vorschau, Aktivierung und Steigerungsgrenze verwenden dieselbe Lehrform.
Eine Fremdformel wird beim Steigern über den Lehrplan und die gespeicherte
Aktivierung geprüft. Für die Obergrenze zählen die Eigenschaften der
Zauberprobe. Die Preisberechnung berücksichtigt Repräsentation,
Merkmalskenntnis und schulische Erschwernis. Unpassende Repräsentationen
oder doppelte Zuweisungen werden abgewiesen.

Der Reader liest weiter die Schemata 7 bis 57. Der neue Vertrag ändert
das Dateiformat der Helden nicht. Regeldaten, Quellenabgleich und
konkrete Prüffiguren verbleiben im privaten Regelprojekt.
