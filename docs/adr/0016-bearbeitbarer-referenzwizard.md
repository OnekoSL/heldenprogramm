# ADR 0016: Bearbeitbarer Referenzwizard

## Status

Akzeptiert.

## Kontext

Die Wizard-Shell aus UI-001 kann echte Fachzustände darstellen, besitzt aber
keine Eingabeschnittstelle. Die Oberfläche darf weder Regellogik duplizieren
noch das vollständige private Regelpaket erhalten. Gleichzeitig müssen lokale,
noch nicht übernommene Eingaben vor versehentlichem Verlust geschützt werden.

## Entscheidung

- Das plattformunabhängige Crate `heldenprogramm-wizard` projiziert aus Held und
  Regelpaket zwölf geschlossene Formulare und wendet vollständige
  `WizardAenderungDto`-Transaktionen an.
- Rust liefert nur die für den jeweiligen Schritt zulässigen Optionen,
  Zahlenbereiche, Quellen und Würfelanforderungen. Namen und Fachwerte stammen
  aus dem Regelpaket; ein versioniertes Unterstützungsprofil enthält nur die
  stabilen IDs des ersten Referenzpfads.
- Jede erfolgreiche Änderung läuft durch den Abgleich abhängiger
  Folgeentscheidungen und anschließend durch die vollständige Regel-Engine.
  Strukturelle Fehler verändern die Sitzung nicht. Darstellbare Fachfehler
  bleiben als Prüfergebnisse erhalten.
- React verwaltet pro Schritt einen lokalen Formularentwurf. Navigation,
  Dateiwechsel und Schließen bieten bei offenen Eingaben Übernehmen, Verwerfen
  oder Weiterbearbeiten an.
- Würfelwerte sind Benutzereingaben. Der optionale Würfelknopf verwendet im
  Client `crypto.getRandomValues` mit unverzerrter Bereichsabbildung; Rust prüft
  Anzahl und Seiten und erzeugt selbst keinen Zufall.
- UI-002 unterstützt ausschließlich Mittelländer → Mittelländische Städte →
  Handwerker/Handwerkerin samt der Mindestwahlen des Referenzhelden.

## Folgen

Der erste reale Held kann vollständig erstellt, kanonisch ausgewertet und über
das vorhandene Heldendateiformat v3 gespeichert werden. Weitere Katalogpfade,
freie AP-Steigerungen, zusätzliche Käufe, Mehrfachprofessionen und
SL-Freigabeformulare benötigen spätere Arbeitspakete. Regelpaketformat v2 und
Paketversion 0.1.0-alpha.1 bleiben unverändert.
