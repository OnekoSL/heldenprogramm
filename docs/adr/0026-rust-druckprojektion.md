# ADR 0026: Reine Rust-Druckprojektion mit Auswertungsnachweis

- Datum: 2026-10-20
- Status: angenommen
- Umfang: DOC-002; PDF und Anwendungsintegration folgen in DOC-003/004

## Entscheidung

`heldenprogramm-hero-document` projiziert eine `Heldendatei`, ihr geladenes
`Regelpaket` und `DruckoptionenDto` nach `HeldendokumentDto`. Der eigenständige
Druckvertrag v1 wird in `contracts` definiert und mit dem bestehenden Generator
nach TypeScript exportiert. Das Projektions-Crate hängt von Contracts und Engine
ab; Contracts hängt nicht von der Projektion ab.

Die Funktion liest ausschließlich ihre Argumente. Sie öffnet keine Dateien,
fragt keine Uhrzeit ab und verändert weder den Helden noch seine Paketbindung.
Eine ungespeicherte Sitzung darf eine Heldendateihülle nur im Speicher erzeugen.
Die bestehende Byteprüfung lädt das Regelpaket; vor der Engine prüft die Projektion
zusätzlich Format, Regelversion, Paketversion, Schema und Prüfsumme der Bindung.
Paketabweichungen, systemische Engine-Fehler und HLD-Altbestände liefern typisierte
Fehler. Es gibt keine automatische Migration oder Umdeutung.

## Berechnung und Bedeutung

Die Engine wertet auf einer Kopie aus und liefert einen nicht persistierten
Nachweis. Frühe Berechnungsabbrüche dürfen keine gespeicherten Restwerte bestätigen.
Berechnete Karmaenergie wird in dieser Kopie aus Paketmodifikationen neu aufgebaut.
Basistalente werden nur in der Kopie ergänzt. Fehlen Grundlagen wie Paketwahlen,
Eigenschaften oder abgeschlossene Vor-/Nachteilseingaben, bleiben davon abhängige
Werte unbekannt. Das ist bewusst konservativ; vorhandene direkte Eingaben bleiben
sichtbar. Die bisherige Engine-Schnittstelle behält ihr Verhalten.

Kampfzeilen erhalten den neu berechneten Talentwert. Fehlende Zeilen werden aus
der katalogisierten Kampftechnik ergänzt; fehlende AT/PA-Anteile bleiben unbekannt.
Solche virtuellen Leerfelder erzeugen keine erfundene ungültige Benutzerentscheidung.
Die Projektion führt weder Regelberechnungen noch den verwerfenden Rücksprungabgleich
aus. Berechnungsnachweise und Quellen bleiben neben den Druckwerten verfügbar.

Der Vertrag unterscheidet `bekannt`, `vorlaeufig`, `unbekannt` und
`nicht-anwendbar`. Vorläufige Werte enthalten konkrete Hinweise. Die letzten
beiden Zustände besitzen keinen Zahlenwert. Eine bekannte Null bleibt Null.
Schreibflächen sind von fachlicher Verfügbarkeit getrennt. Dokumentweite
Entwurfskennzeichnung und Prüfergebnisse bleiben auch bei fachlich bestätigten
Einzelwerten erhalten.

Die vier Kernbereiche enthalten Identität, Eigenschaften, Ressourcenmaxima,
Talente, erworbene Sonderfertigkeiten, Talentkampfwerte und Erstellungsbesitz.
Start-AP, Startbudget und Einkaufsliste sind ausdrücklich keine laufenden AP,
kein aktuelles Vermögen und kein ausgerüsteter Bestand. Kenntnisse belegen keinen
Erwerb einzelner Rituale oder Liturgien. Einzelne SF-Kästchen der Vorlagen werden
über die erworbene SF-Liste mit Kategorie und Variante abgebildet.

## Ausgabe und Nachweise

Der Vertrag enthält Zahlen und Einheiten, geordnete Tabellen, stabile Fach- und
Zeilen-IDs sowie Quellen. Er enthält keine Seitengeometrie und keinen Renderer-Code.
Die feste Gruppenfolge orientiert sich an der privaten Feldmatrix. Namenssortierung
verwendet Kleinbuchstaben und `ä/ö/ü/ß → ae/oe/ue/ss`, danach die Zeilen-ID;
Benutzerreihenfolgen in Käufen, weiteren Professionen und Freitexten bleiben erhalten.
Der Hintergrundanhang ist standardmäßig aus; leere Abschnitte werden weggelassen.
Das optionale Ausgabedatum ist ein explizites Argument. Sprache ist zunächst Deutsch.

Die privaten 144 ursprünglichen DOC-002-Felder bleiben einzeln nachverfolgbar.
Acht Modelllücken einschließlich der unbelegten SO-Basis-/Modifikationsspalten
sind DOC-005 zugeordnet. Fünf zusätzliche Kontenfelder trennen Erstellung und
laufenden Spielstand. Das private Gate prüft konkrete Pfade in vier tatsächlichen
Rust-Projektionen; die Konformität erzeugt diese erneut und vergleicht sie mit dem
versionierten Snapshot. Neutrale Tests belegen auch Gaben, die das aktuelle private
Paket noch nicht enthält. Erwartete Referenzwerte und die getrennte Transkription
der Vorlagen werden unabhängig von der Projektion gepflegt.

Eine Snapshotänderung muss fachlich geprüft werden. Nur der ausdrückliche
QA-Schalter `HELDENPROGRAMM_UPDATE_DOC002=1` erneuert private Beispieldaten;
normale Checks schreiben sie nicht. Die DOC-001-Prototypverträge und historischen
Rendererbelege bleiben unverändert. Öffentliche Tests bleiben regelneutral.

## Kompatibilität und Folgearbeit

Heldendateiformat v4, Regeldatenschema v6, Paketformat v2, Regelpaket
`0.2.0-alpha.3`, App-Version und festgelegte Werkzeugversionen bleiben bestehen.
DOC-003 verbindet den Druckvertrag mit Typst; DOC-004 ergänzt Bedienung und Druck.
DOC-005 ergänzt fehlende Grundbogen-Zustände, DOC-006 die individuellen Magiedaten
und DOC-007 den lesenden Altbestandsadapter.
