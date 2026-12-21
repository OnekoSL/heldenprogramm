# ADR 0055 – Wandelschule und getrennte Tiergestalten

Akzeptiert am 13. Dezember 2026 für CORE-005, Schema 38 und Alpha.69.

## Ausgangslage

[ADR 0054](0054-historische-ausbildung.md) trennt den Abschluss einer
historischen Ausbildung vom Spielbeginn. Das Profil der Wandelschule
benötigt zusätzlich drei Instanzen derselben Formel mit eigenen Werten.
Ein Katalogschlüssel pro Formel würde die Werte überschreiben. Eine
Wahlgruppe mit einem festen Punktewert reicht auch für die beiden
unterschiedlich hohen Schulnachteile nicht aus.

## Entscheidung

Der private Aufbau erzeugt aus der Grundformel drei überprüfbare
Zaubereinträge. Jede Gestalt hat eine feste ID, ihre Tierart gehört zur
Auswahl im Helden. Der Regelkern prüft die Bindung an die Ausbildung,
die Eindeutigkeit der Tierarten und die passende Repräsentation. Er
verhindert eine zusätzliche Aktivierung der Grundformel über die Schule.
Eigene Tierarten außerhalb der geprüften Vorschläge bedürfen der
Bestätigung für diese Kombination, das Profil und die Jahre.

Der Schulnachteil benutzt dieselbe automatische Punktevergabe wie die
übrigen Paketnachteile. Das Profil liefert Bezug und Wert. Die Haltung,
Glaubensangaben und die persönliche Unterweisung sind Entscheidungen
des Spielers. Die Lehre wird anhand dieser Angaben und der wirksamen
Eigenschaften auch bei einer Neuberechnung geprüft.

Die Steigerungsdaten speichern keine zeitliche Reihenfolge zwischen
verschiedenen Zaubern. Für gleichzeitige Eingaben verarbeitet der Kern
die Gestalten in Profilreihenfolge. Ausgangspunkt ist das höchste
Paketniveau. Der erste Sprung auf ein neues Niveau kostet den regulären
Preis. Andere Gestalten profitieren bis einschließlich dieses Niveaus.
Jeder Zielpunkt erhält seine eigene Spalte vor Rundung und Buchung.
Der sichtbare Spaltenwert gilt für den nächsten Punkt nach dem Aufbau.

## Folgen

- Die bisherigen Paketstände bleiben lesbar. Fehlende Zusatzangaben
  älterer Figuren werden beim Wechsel als offene Entscheidungen gezeigt.
- Wizard und Druck projizieren dieselben Wirkdaten. Die projektierten
  Tiernamen ändern keine Katalog-ID. Belegte Steigerungen werden beim
  Wechsel der Tierart geschützt.
- Dieses Modell regelt den Start einer konkreten Schule. Weitere
  Tierformen im Spiel und die chronologische Fortschreibung einzelner
  Lernereignisse bleiben eigene Aufgaben.

Siehe [Historische Magierschulen](../plans/historische-magierschulen.md).
