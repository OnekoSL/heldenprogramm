# ADR 0013: Abgleich abhängiger Folgeentscheidungen

- Status: akzeptiert
- Datum: 2026-08-26

## Kontext

Die kanonische Regel-Engine berechnet fachliche Werte neu, erhält aber bewusst
alle Benutzereingaben. Nach einem Rücksprung können dadurch Varianten,
Paketwahlen oder Freigaben bestehen bleiben, deren typisierter Ursprung nicht
mehr ausgewählt ist. Die spätere Oberfläche muss solche Verluste erklären
können, ohne selbst Fachabhängigkeiten nachzubauen.

## Entscheidung

- `gleiche_heldenentwurf_nach_aenderung_ab` ist eine reine Ergänzung zu
  `werte_heldenentwurf_aus`. Die bestehende Auswertungsfunktion entfernt keine
  Benutzereingaben.
- Ein typisierter Abhängigkeitsgraph bereinigt bis zu einem stabilen Zustand nur
  strukturell verwaiste Folgeentscheidungen. Kompatible Eingaben bleiben
  bytegleich erhalten; Grenz-, Konten-, Kosten- und Voraussetzungskonflikte
  bleiben als korrigierbare Prüfergebnisse bestehen.
- Der geänderte Erstellungsschritt schützt seine primäre Auswahl. Untergeordnete
  Varianten ohne diese Basis dürfen im selben Schritt entfernt werden.
- Jede Entfernung erhält einen strukturierten Berichtseintrag und einen
  nicht blockierenden Hinweis mit dem Code
  `FOLGEENTSCHEIDUNG_VERWORFEN`. Reihenfolge, Pfade und Meldungen sind
  deterministisch.
- Der Bericht ist kein dauerhaftes Auditprotokoll. Eine neue Auswertung entfernt
  alte Hinweise; Heldendateiformat v3 bleibt unverändert.
- Zusätzliche Professionen werden nicht aus bekannten Katalog-IDs erraten. Der
  Vorteil stellt ihre Berechtigung über die typisierte Merkmalswirkung
  `weitere-profession` bereit.

## Folgen

UI-001 kann den öffentlichen `Entwurfsabgleich` darstellen, ohne eigene
Regellogik einzuführen. Eine spätere Undo-Funktion müsste entfernte Eingaben
gesondert speichern und ist nicht Teil dieser Entscheidung. Regeldaten-,
Regelpaket- und Heldendateiversionen werden durch CORE-003 nicht erhöht.
