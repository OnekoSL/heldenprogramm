# ADR 0071 – Lernerschwernis nach Zaubermerkmal

Akzeptiert am 16. Dezember 2026 für CORE-005

## Ausgangslage

Die [reguläre Lehre](0069-regulaere-lehre.md) war bisher an eine
Verpflichtung und ein vergünstigtes Ritual geknüpft. In
[Khunchom](../plans/khunchom.md) ist die Weihe der Schale bereits enthalten.
Die Schule verlangt keine zusätzliche Verpflichtung. Der Lehrplan nennt
aber Zaubermerkmale, bei denen das Lernen während der Generierung teurer
ist, und eine Ausnahme für antimagische Formeln.

## Entscheidung

Schema 53 erweitert `RegulaereLehre` um `lernerschwernis`. Deren Liste
`merkmale` enthält mindestens einen Eintrag. Beide Listen verwenden die
vorhandenen Merkmalarten. Doppelte Einträge und Überschneidungen mit
`ausnahmen` sind ungültig.

Die Engine prüft die Merkmale der gewählten Repräsentation. Schon ein
Treffer in den Ausnahmen hebt den Zuschlag auf. Anderenfalls genügt ein
Treffer in der ersten Liste für genau eine zusätzliche Spalte. Die Rechnung
berücksichtigt den Zuschlag zusammen mit Kenntnissen und weiteren
Modifikatoren vor der Begrenzung auf die zulässigen Spalten. Vorschau,
Aktivierung und Steigerung verwenden dieselbe Berechnung.

Verpflichtung, Gegenüber und Ritualunterricht bilden weiterhin eine Einheit.
Alle drei dürfen bei einem direkten Profil ohne Aufnahmeordnung mit eigener
Lernerschwernis gemeinsam entfallen. Die bisherigen Versionen bis 52 behalten
ihre Prüfungen. Heldenformat 6 und die bisherigen Regelpakete bleiben lesbar.

## Auswirkungen und Prüfung

Die Schule verwendet die vorhandenen Kulturzugänge, Paketwahlen und
Ritualvergaben. Die Startwerte enthalten den Preis der Weihe. Der
Assistent verlangt weder eine [Aufnahmeerklärung](0070-aufnahmeordnung.md)
noch historische Jahreszahlen.

Bei fehlenden Grundlagen für Pakettalente kann der Assistent ab Schema 53
eindeutige Mindestwerte für Wissen und Handwerk als Kaufziele anbieten.
Bei mehreren möglichen Schriften bleibt die Wahl offen. Die Engine berechnet
Aktivierung, Kosten und das Ruhen des Pakettalents. Die gesonderte Grenze
für Körper- und Kampftalente bleibt davon unabhängig. Die Vertragsantwort
lässt `grundlagen` weg, wenn die Liste leer ist.

Die Einzelprüfung `rkp_khunchom` im Regel-Repository prüft unter anderem
eine Mehrfachzuordnung, die Ausnahme Antimagie, das Zusammenspiel mit
Objektkenntnis, Kauf und Rücknahme einer Talentaktivierung sowie ungültige
Daten. Die Desktoptests prüfen die Eingabefelder und die Übergabe an den
Assistenten.
