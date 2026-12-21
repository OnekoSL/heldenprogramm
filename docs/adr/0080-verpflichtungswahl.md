# ADR 0080 – Verpflichtung und Meisterhandwerk bei der Ausbildung

Akzeptiert am 19. Dezember 2026.

## Anlass

An der [Akademie zu Nostria](../plans/nostria.md) ist eine Verpflichtung
fest im Professionspreis enthalten. Ihr Empfänger steht erst nach der
Wahl fest. Zusätzlich hängt der Preis eines freiwilligen Vorteils von
der Zahl unterschiedlicher Talente ab.

## Entscheidung

Schema 62 ergänzt `RegulaereLehre` um drei optionale Angaben.

- `verpflichtungswahl` enthält mindestens zwei eindeutige Empfänger.
  Die Schule muss den Nachteil vergeben. Ein fester Empfänger und diese
  Wahl schließen sich aus. Die Auswahl steht als optionales Feld
  `verpflichtung` in der bestehenden `Aufnahmewahl`. Der Fachkern weist
  fehlende und fremde Einträge zurück. Das Heldendokument verwendet
  den gespeicherten Empfänger.
- `meisterhandwerk` nennt die professionstypischen Talente. Nur im
  Regelpaket aufgelöste Referenzen geeigneter Gruppen sind zulässig.
  Der Assistent liefert diese als eigene Talentliste. Die vorhandene
  Spezialisierung speichert eine Katalog-ID je Zeile. Der Fachkern prüft
  die Wahl und multipliziert den Einzelpreis mit der Anzahl. Der Druck
  verwendet die Anzeigenamen.
- `weltfremd_bereiche` konkretisiert die Empfehlung der Schule für
  bestimmte Lebensbereiche. Die Auswahl bleibt freiwillig.

## Folgen

Das Heldenformat bleibt bei 6. Fehlt die neue Wahl, schreiben bestehende
Ausbildungswege kein zusätzliches Feld. Alte Pakete behalten ihre
bisherigen Vorgaben. Die geschlossene Lehrliste darf die Alternativen
einer Startwahl enthalten. Welche Formel schon gelernt ist, entscheidet
der Fachkern nach Auswertung der Wahl.
