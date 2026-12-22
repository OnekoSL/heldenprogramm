# ADR 0038: Alternative Paket-SF und benannte Ausprägungen

- Status: akzeptiert
- Datum: 2026-11-15

## Anlass

Ein Paketplatz kann eine Wahl zwischen verschiedenen Sonderfertigkeiten anbieten.
Zwei unabhängige Vergaben würden zwei Rabatte erzeugen. Manche Kenntnisse beziehen
sich zudem auf frei benannte Örtlichkeiten, die kein abgeschlossener Katalog erfasst.

## Entscheidung

Schema 14 ergänzt `SonderfertigkeitAlternative`: eine lokale ID, Beschreibung,
Vergabeart, Quelle und mindestens zwei eindeutige Optionen. Jede Option besitzt
eine eigene ID, genau ein SF-Profil und dessen Parameterbindung. Ein Profil kommt
pro Alternative höchstens einmal vor; die gespeicherte SF-Katalogreferenz bestimmt
damit eindeutig den Zweig. Ohne ausdrückliche Wahl entsteht kein Angebot und kein
Erwerb. Fremde oder mehrfach eingeschleuste Zustände bleiben unwirksame Konflikte.

Die neue Bindung `Benannt` setzt eine SF-Definition mit `freie_auspraegung` voraus.
Der gleichnamige optionale Heldenwert benennt die konkrete Ausprägung; er wird
getrimmt, auf 200 Zeichen begrenzt und darf keine Steuerzeichen enthalten.
Katalogvariante und benannte Ausprägung sind gegenseitig ausgeschlossen.
Duplikatprüfung, Erwerbsstaffel und Rabattzuordnung berücksichtigen diese Identität.
Leerraum und Großschreibung werden normalisiert; identische Namen bestehender
Katalogvarianten verwenden deren Identität. Geografische Gleichwertigkeit
unterschiedlicher Namen wird nicht geraten.

`reisebeleg_erlaubt` erlaubt definitionsseitig einen Lernbeleg mit `reisebeleg`.
Dieser verlangt Anerkennung und Begründung. Sonst gelten weiterhin die belegte
Monatszahl und gegebenenfalls eine Entscheidung zu längeren Unterbrechungen.
Auswahl, Lernbeleg und Erwerb bleiben getrennt. Die bestehenden Regeln für freie
Käufe werden dadurch nicht erweitert.

Rust löst die Alternative und alle Preise aus. Der Wizard projiziert erst die
SF-Wahl und anschließend deren Parameter-/Belegfelder. Ein Zweigwechsel löscht
nur den eigenen unbezahlten Platz. Parameterwechsel übernehmen keine alten
Belege aus unveränderten Formularfeldern. Bereits bezahlte Zweige und Ausprägungen
sind nicht umdeutbar. Profilwechsel erhalten unpassende Eingaben zur Klärung;
unbeteiligte Paketplätze und eigene Käufe bleiben erhalten.

## Ergänzung zur Heldenerstellung (UI-008)

Bei einer automatisch in Rasse, Kultur oder Profession enthaltenen
Ortskenntnis genügt die Benennung oder Auswahl der Örtlichkeit. Die
Paketvergabe begründet die Kenntnis. Der Assistent erfragt dafür weder
Aufenthaltsmonate noch einen Reisebeleg und erzeugt keinen Ersatzbeleg.
Ein vorhandener Beleg bleibt beim gleichen Ort erhalten und entfällt bei
einem Ortswechsel. Ein eigener Erwerb, auch mit Verbilligung, erfordert
weiterhin den Nachweis.

## Kompatibilität und Prüfung

Neue Regeldaten benötigen Schema 14 in Paket und Quelldokument; Snapshots 7–13
bleiben unverändert. Heldendateiformat 6 bleibt bestehen: die beiden neuen
Heldenfelder sind optional und fehlen bei `None` bzw. `false` in der Ausgabe.
Der neue Leser lädt alte Dateien ohne erfundene Ortsnamen oder Reisebelege.
Alte Programmstände können Dateien mit diesen neuen Feldern nicht lesen; eine
Vorwärtskompatibilität wird nicht behauptet. Katalog-IDs bleiben stabil.

Neutrale Rust- und UI-Tests prüfen Wahl, Scope, Belegwechsel, bezahlte Zustände,
Schema, Duplikate und Staffel. Dateitests sichern alte fehlende Felder und den
Roundtrip; die Druckprojektion erhält die benannte Ausprägung. Private Quellen,
konkrete Regeln und Fallmatrix liegen im Regelwerk-Repository. Der begrenzte
Teilauftrag ersetzt keine vollständige Professions- oder CORE-005-Freigabe.
