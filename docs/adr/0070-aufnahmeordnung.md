# ADR 0070 – Aufnahme und Verpflichtungen einer regulären Schule

Akzeptiert am 16. Dezember 2026 für CORE-005

## Ausgangslage

Die [reguläre Lehre](0069-regulaere-lehre.md) war bisher an einen
Ausbildungszweig unter einer gemeinsamen Schule gebunden. Bei
[Perricum](../plans/perricum.md) führt bereits das Schulprofil zum
Abschluss. Die Aufnahme setzt eine Antwort der Spielerin oder des Spielers
voraus. Eine weitere Verpflichtung ist freiwillig.

## Entscheidung

Regeldatenschema 52 ergänzt `RegulaereLehre` um eine optionale
`Aufnahmeordnung`. Sie beschreibt das Bekenntnis, eine zusätzliche Bindung,
den Austausch der Reisekleidung und die Unterrichtsbedingungen für einzelne
Formeln. Bei einer direkten Schule liegt der automatische Nachteil auf dem
Abschlussprofil. Der Validator prüft die Bezüge, die Kleidung und die
Trennung der Gruppen im Lehrangebot.

Im Heldenformat 6 enthält `Ausbildungszeit.aufnahme` die profilgebundene
Wahl. Ein fehlendes Bekenntnis bleibt von einer ausdrücklichen Ablehnung
unterscheidbar. Beide verhindern den regelkonformen Abschluss. Die
zusätzliche Bindung erweitert die Bezeichnung derselben Verpflichtungen
im Dokument. Der GP-Saldo bleibt unverändert.

Der Assistent zeigt die Aufnahme ohne Jahresfelder. Bei einem Profilwechsel
verwirft er die alte Wahl. Bereits gelernte Formeln entfallen aus der
Aktivierungsliste. Bei bedingtem Unterricht nutzt die Regelprüfung die
vorhandene Entscheidung der Spielleitung mit Bezug zur einzelnen Formel.

## Folgen

Ältere Regelpakete und Heldendateien bleiben ohne Aufnahmeangaben lesbar.
Die Auswahl eines früheren Schulprofils erzeugt keine Vorbelegung des
Bekenntnisses. Die Schule und ihre konkreten Referenzen stehen im privaten
Regelpaket. Der Programmcode wertet ausschließlich die beschriebenen Felder aus.
