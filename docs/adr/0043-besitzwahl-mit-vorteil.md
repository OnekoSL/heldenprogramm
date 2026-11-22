# ADR 0043 – Besitzwahl mit Vorteil

Status akzeptiert. Datum 2026-11-18.

Schema 19 verwendet `besonderer_besitz` einer Basisprofession für eine
Einzelwahl und dieselbe Liste direkter Varianten für zusätzliche Optionen.
Die Wahl-ID wird aus der Basis-ID mit dem Suffix `-besonderer-besitz`
gebildet. Nur typisierte Gegenstandsreferenzen auf dafür zugelassene
Katalogeinträge aus Schema 19 sind zulässig.

Der gestufte Vorteil schaltet das Angebot frei. Die Kostenformel steht in
der Merkmalsdefinition. Rust setzt die Besitzposition bei jeder Auswertung
aus der aktuellen Wahl neu zusammen. Das Ursprungsschema begrenzt die
neue Behandlung auf die dafür übertragenen Daten. Die Auswahl und das
Freigabeprotokoll verwenden die bestehenden Felder der Heldendatei 6.

Die Vorteilsstufe wird bei Vor-/Nachteilen bestimmt. Ausrüstung zeigt
die gemeinsame Wahl aus Basis und aktiven Varianten. Die Freigabe höherer
Stufen ist an die Basisprofession, den Gegenstand und die Stufe gebunden.
Der vorhandene Verlustabgleich meldet entfallene Gegenstände und Freigaben.
Der besondere Besitz erscheint als eigener Abschnitt in der Druckprojektion.
