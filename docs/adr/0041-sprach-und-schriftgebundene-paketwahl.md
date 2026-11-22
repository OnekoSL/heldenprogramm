# ADR 0041: Sprach- und schriftgebundene Paketwahl

- Status: akzeptiert
- Datum: 2026-11-17

Eine Profession vergibt mehrere Fremdsprachenboni sowie zwei an Sprachkenntnisse
gebundene Schriftboni. Eine Sprachfamilie bestimmt keine konkrete Schrift;
auch eindeutige, mehrdeutige, schriftlose und ungeklärte Bindungen müssen
unterschieden werden.

Schema 17 ergänzt die Operation `sprach-schriftwahl` einer Basisprofession:
stabile Wahl-IDs, Fremdsprachenstufen mit Anzahl und Bonus, je eine
Mutterschrift- und weitere Schriftwahl sowie vollständige quellgebundene
Einzelsprachzuordnungen. Der Regeldatenvalidator prüft Sprach-/Schriftarten,
Schema und Ursprung, Vollständigkeit, Kardinalitäten und Kollisionen mit
anderen Paketwahlen. Frühere Schemas 7–16 bleiben unverändert lesbar.

Rust löst die aufgelöste kulturgebundene Muttersprache auf. Alle Fremdsprachen
sind über die Wahlstufen verschieden und schließen diese Muttersprache aus.
Die Mutterschrift wird immer ausdrücklich gewählt. Für die weitere Schrift
werden belegte Zuordnungen zu bereits bekannten oder im Block gültig gewählten
Sprachen angeboten. Dazu wird der Zustand vor der Profession neu ausgewertet;
alte berechnete Professionswerte legitimieren keine veraltete Schrift.

Beide Schriftwahlen dürfen dieselbe Schrift treffen. Der vollständige gültige
Block addiert seine Boni zu bestehenden Werten, ohne eigene Steigerungen zu
verschieben. Die konkrete Sprach-/Schriftkomplexität wird nach Einrechnung eigener
Steigerungen zusätzlich geprüft; Überschreitungen bleiben sichtbar, ohne Boni
still zu kürzen oder umzubuchen. Unvollständige
Entscheidungen bleiben bearbeitbar, erzeugen aber keine Teilboni. Fehlende,
mehrdeutige oder schriftlose Muttersprachenbindungen werden ausdrücklich
beanstandet; es gibt keine erfundene Ersatzschrift oder Ersatzverteilung.

Die bestehenden `Paketwahl`-IDs und Wizard-Verträge tragen die Entscheidungen.
Rust projiziert Optionen und Titel; TypeScript stellt sie dar. Eine bisherige
unveränderte abhängige Auswahl darf beim Ändern ihrer Grundlage zunächst in
der Eingabe bleiben. Der Abgleich meldet ihren Verlust vor der bestätigten
Übernahme. Neu eingeschleuste unzulässige Optionen werden weiterhin abgewiesen.
Heldendatei 6 bleibt unverändert. Geerbte Wahlen behalten den Basisursprung.

Die privaten Quellen- und Fallmatrizen dokumentieren die konkrete Auslegung
von „passend“, die belegten Beziehungen und offene Kultur-/Sonderfälle. Der
begrenzte Vertrag ersetzt weder einen vollständigen Dialektkatalog noch die
allgemeinen Sprachlernregeln oder die verbleibende RKP-Freigabe.
