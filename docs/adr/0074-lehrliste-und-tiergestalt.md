# ADR 0074 – Verbindliche Lehrliste, Schulkodex und einzelne Tiergestalt

Akzeptiert am 17. Dezember 2026 für CORE-005

## Ausgangslage

Die [Halle der Metamorphosen zu Kuslik](../plans/kuslik-metamorphosen.md)
erlaubt die Einsicht in mehr Formeln, als sie unterrichtet. Eine
Verbreitungsschwelle allein bildet die Auswahl auf Schulebene ungenau
ab. Der Schulkodex konkretisiert einen bereits vergebenen Nachteil.
Eine der festen Startformeln benötigt genau eine Tierart. Die bisherige
Wandelschulwahl enthält drei Arten und zusätzliche historische Angaben.

## Entscheidung

Regeldatenschema 56 ergänzt die reguläre Lehre um drei optionale Angaben.

- Bei gesetzter `lehrliste` verwendet der Assistent die aufgeführten
  Formeln in der vorgesehenen Repräsentation mit der geforderten
  Mindestverbreitung. `weitere_zauber` ergänzt belegte Ausnahmen.
  Die Paketprüfung verwirft leere Listen, doppelte oder widersprüchliche
  Referenzen und fehlende Verbreitung. Oberfläche und Regelprüfung
  verwenden dasselbe Angebot. Ohne Liste gilt die bisherige Auswahl.
- `Schulkodex` verbindet die Referenz auf die Prinzipientreue aus dem
  Schulprofil mit einem Text für den Bogen. Die Regel erzeugt keinen
  zusätzlichen Nachteil. Die [Aufnahmeordnung](0070-aufnahmeordnung.md)
  erlaubt das Bekenntnis auch ohne weitere Lehrbedingung. In diesem
  Fall muss die Liste der davon abhängigen Formeln leer sein.
- `Aufnahmeordnung.tiergestalt` verweist auf eine feste Startformel
  mit positivem Wert und enthält Vorschläge für Tierarten. Die
  Einzelwahl und die drei Gestalten der Wandelschule verwenden dieselbe
  Zuordnung aus Formel, Art und Eingabefeld. Eine Steigerung oder
  Begabung bindet die gewählte Art bis zur Rücknahme. Bei einer
  abweichenden Freitexteingabe prüft die Spielleitung die Eignung.

Die SO-Prüfung bei vollständig abgelösten Ausbildungsschulden nutzt
die vorhandenen Bedingungen für Besitz und Wert eines Merkmals.
Die Beträge und die Schwelle für Restschulden stehen im Regelpaket.

## Folgen und Prüfung

`Aufnahmewahl.tierart` ist im Heldenformat 6 optional und fehlt in
Dateien ohne diese Wahl. Der interne Verweis auf die selten benötigte
Wandelschulwahl verkleinert die Rust-Datenstruktur. Die JSON-Darstellung
der bisherigen Wahl bleibt gleich. Zum Öffnen neuer Figuren mit Tierart
ist ein Programm mit Unterstützung für diese Angabe erforderlich.
Die Schemafassungen bis 55 und die bisherigen Starter bleiben erhalten.

Die Tests prüfen unter anderem Fremdangaben bei einem Profilwechsel,
den Abschluss mit gültiger Tierart, die Rücknahme einer Steigerung
und die Grenzen der Lehrliste. Die konkreten Formeln, Quellen und
Beispielfiguren dokumentiert `regelwerk/qa/kuslik-metamorphosen-freigabe.md`.
