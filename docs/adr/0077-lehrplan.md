# ADR 0077 – Aufnahmeprüfung und Lehrplan ab einem Abschlussjahr

Akzeptiert am 18. Dezember 2026.

## Anlass

Die [Akademie zu Methumis](../plans/methumis.md) nimmt auswärtige
Bewerber nur nach einer Prüfung auf. Außerdem erweitert sie später ihren
Lehrplan. Die Akademie bleibt durchgehend geöffnet. Eine zeitliche Grenze
für die ganze Ausbildung würde ältere Abschlüsse ausschließen.

## Entscheidung

Schema 59 ergänzt die reguläre Lehre um zwei optionale Angaben.

- `ausnahmepruefung` konkretisiert die bereits vorhandene Entscheidung der
  Spielleitung bei unüblicher Herkunft. Die Kultur muss den Zugang erlauben.
  Der Hinweis beschreibt, was im konkreten Fall zu bestätigen ist.
- `lehrplanerweiterung` enthält das erste gültige Abschlussjahr und eine
  nicht leere Liste zusätzlicher Formeln. Der Paketprüfer weist ungültige,
  doppelt belegte und widersprüchliche Einträge zurück.

Der Assistent zeigt das freiwillige Jahresfeld bei einem solchen Lehrplan.
Die Regelprüfung wertet das gespeicherte Abschlussjahr bei jedem Durchlauf
neu aus. Ein leeres Feld belässt es beim bisherigen Angebot. Der
Jahrgang allein setzt weder Spielbeginn noch Alter. Die Druckausgabe
nennt ein eingetragenes Abschlussjahr auch ohne Spielbeginn.

Feste Schriftboni verschiedener Pakete werden ab Schema 59 nach der
Zusammenführung auf die Komplexität begrenzt. Ein Hinweis zeigt Summe und
Grenze. Spätere freie Zuteilungen und Steigerungen unterliegen weiterhin
der Fehlerprüfung. Die Übertragung einer Kulturverbilligung verwendet die
vorhandene Ersatzwahl und die Listenpreise. Bei magischen Käufen
erkennt der Assistent eine übertragene Kulturverbilligung am Nachweis
dieser Wahl. Die Kauf-ID enthält Quelle und Ziel, damit bei geänderter
Wahl der zugehörige Kauf wieder entfernt werden kann.

## Folgen und Prüfung

Die Ausgabe übernimmt bei erneuter Statusableitung auch eine bereits
berücksichtigte Entscheidung der Spielleitung. Sonst erschiene die
Ausnahme auf dem Bogen als regulärer Abschluss. Bei einer neuen
Auswertung wird die Gültigkeit erneut geprüft.

Die Angaben passen in die vorhandene Heldendatei. Schema 58 und ältere
Pakete behalten ihr Verhalten. Die Kataloge, Preisbeispiele und
Quellenbelege bleiben im privaten Projekt. Neutrale Tests prüfen
Schema, Formular und Schriftgrenze. Der private Durchlauf prüft auch
die Grenzjahre, Rückdatierung, gespeicherte Entscheidungen und Druckdaten.
