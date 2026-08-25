# ADR 0010: Deterministische Regel-Engine

- Status: akzeptiert
- Datum: 2026-08-25

## Kontext

Heldenentwürfe enthalten Benutzereingaben und sichtbare berechnete Werte. Diese
Berechnungen dürfen weder in React dupliziert noch aus möglicherweise veralteten
persistierten Endwerten fortgeschrieben werden. Unvollständige Entwürfe müssen
trotzdem lesbar und speicherbar bleiben.

## Entscheidung

- `heldenprogramm-rule-engine` ist ein plattform- und Tauri-unabhängiges Crate.
  Seine öffentliche Auswertung nimmt unveränderte Referenzen auf Entwurf und
  Regelpaket entgegen und gibt einen neu aufgebauten Entwurf zurück.
- Alte Endwerte, Kontensalden, automatische Paketbestandteile, Kosten,
  Einsetzbarkeitsflags und Prüfergebnisse werden vor jeder Auswertung verworfen.
  Benutzereingaben und protokollierte Entscheidungen bleiben erhalten.
- Regelversionswidersprüche, inkonsistente Manifestzähler, abweichende
  Referenzindizes und verletzte Engine-Invarianten sind Systemfehler. Fachlich
  falsche oder unvollständige Eingaben werden als stabile `Pruefergebnis`-Werte
  im Entwurf gemeldet.
- Generierte IDs, Maps, Sets, Buchungen und Meldungen folgen kanonischen
  Sortierregeln. Es gibt keine Zufallszahlen, Zeitstempel oder Maschinenwerte.
- Eine statische Registry ordnet implementierte Regel-IDs bibliografischen
  Quellen zu. Ausstehende Ausdrücke und Katalogreferenzen bleiben typisiert und
  blockieren `regelkonform` und `freigegeben`.
- Der Status wird ausschließlich aus Vollständigkeit, blockierenden Meldungen
  und passenden akzeptierten Spielleiterentscheidungen abgeleitet.

## Folgen

Gleicher Entwurf und gleiches Paket erzeugen bytegleiches fachliches JSON.
Berechnungen lassen sich ohne Oberfläche und Dateisystem testen. CORE-003 darf
später abhängige Folgeentscheidungen sichtbar verwerfen; CORE-002 markiert sie
nur als ungültig. QA-001 übernimmt die vollständigen benannten Prüffälle der
Fachspezifikation, ohne den Engine-Vertrag erneut zu definieren.
