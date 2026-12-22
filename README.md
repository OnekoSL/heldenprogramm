# Neues Heldenprogramm

Lokale, offline nutzbare Desktop-Anwendung zur regelkonformen Erstellung von
DSA-4.1-Helden. Das Projekt startet Windows-first, hält den Fachkern aber
plattformunabhängig.

## Öffentliche Test-Beta für Windows x64

**[Heldenprogramm v0.2.0-beta.2 auf GitHub](https://github.com/OnekoSL/heldenprogramm/releases/tag/v0.2.0-beta.2)**

- [Windows-Installer](https://github.com/OnekoSL/heldenprogramm/releases/download/v0.2.0-beta.2/Heldenprogramm_0.2.0-beta.2_x64-setup.exe) für die Offline-Installation ohne Administratorrechte
- [Portables ZIP](https://github.com/OnekoSL/heldenprogramm/releases/download/v0.2.0-beta.2/Heldenprogramm-v0.2.0-beta.2-windows-x64-portable.zip) vollständig entpacken und `Heldenprogramm starten.bat` öffnen
- [SHA-256-Prüfsummen](https://github.com/OnekoSL/heldenprogramm/releases/download/v0.2.0-beta.2/SHA256SUMS.txt) vor dem Start vergleichen. Beide Ausgaben sind unsigniert.

Beide Ausgaben enthalten das Regelpaket `0.2.0-alpha.112` mit Schema 78.
Ein Zugriff auf das private Regelwerk-Repository ist nicht erforderlich.
Die Beta unterstützt lokale Heldendateien, lesenden HLD-Import, PDF-Ausgabe
und die lokale MCP-Anbindung.

**Bitte mit Testhelden oder Kopien arbeiten.** Bestehende Heldendateien
bleiben an ihre Paketversion und Prüfsumme gebunden. Bei Bedarf die passende
ältere Ausgabe aufbewahren. [v0.1.1 mit Alpha.34](https://github.com/OnekoSL/heldenprogramm/releases/tag/v0.1.1)
bleibt verfügbar.

[Fehler melden](https://github.com/OnekoSL/heldenprogramm/issues/new/choose).
Sicherheitsprobleme bitte über den vertraulichen Meldeweg in [SECURITY.md](SECURITY.md)
melden. Keine privaten Heldendateien oder persönlichen Daten öffentlich anhängen.
[ADR 0049](docs/adr/0049-testversion-0-1-1.md) dokumentiert die Veröffentlichung
von v0.1.1. Regelquellen und interne Arbeitsdaten bleiben privat.

## Projektstatus

In der öffentlichen Test-Beta `v0.2.0-beta.2` sind 55 von 725 Bestandsprofilen
fachlich freigegeben, darunter 50 von 63 Magierprofilen. Weitere Profile sind
auswählbar und können Lücken enthalten. Die
[Release-Hinweise](docs/release-0.2.0-beta.2.md) beschreiben die Neuerungen
und enthalten konkrete Testvorschläge.

Die Meilensteine **M0 – Projektfundament**, **M1 – Verträge und
Regeldaten-Pipeline**, **M2 – Domänenkern**, **M3 – Heldenerstellung** und
**M4 – Lokale Daten und Altimport** sowie **M5 – Private v0.1** sind
abgeschlossen. Die stabile Zielreihenfolge steht
in [ROADMAP.md](ROADMAP.md), die operative Arbeitsliste in [TODO.md](TODO.md).

Aktive Priorität ist `CORE-005`: die vollständige freie Auswahl von Rasse,
Kultur und Profession. Die 724 Quellpakete, der Stammeskrieger der Beni Dervez und zwölf weitere
Profile sind adressierbar. Die vollständige
fachliche Freigabe und Auswahlpfadabnahme stehen noch aus. Der aktuelle
Arbeitsstand ist **Schema 78 / `0.2.0-alpha.112`**. Die historische Alpha.48-Abnahme vom 2026-11-24
führt alle sechs geprüften Wüstenkrieger-/Achmad’Sunni-Pfade zum regelkonformen
Abschluss einschließlich Speicherung und Wiederöffnung. Der begrenzte
Handwerkerpfad und die lokale MCP-Steuerung sind ebenfalls abgenommen.
Der aktuelle Prüfstand steht in [TODO.md](TODO.md).

`RKP-Alpha112 starten.bat` öffnet gezielt diesen Arbeitsstand nach Programm-
und privatem Regelpaketbau. Dazu im Verzeichnis `regelwerk` den Befehl
`node scripts/build-rkp-abgleich.mjs` ausführen. Die früheren Stände bleiben
über die Schalter `--alpha61` bis `--alpha111` verfügbar. Der normale
Starter wählt die höchste lokal verfügbare Paketversion, sofern kein Paketpfad vorgegeben ist.
Alpha.49 ergänzt **Gladiatorenstil mit ausdrücklicher Wahl zwischen Raufen
und Ringen** als weitere passende Ersatzverbilligung. Die Talentfestlegung
gehört zu einer einzelnen Stilkenntnis; Auswahl und Erwerb bleiben getrennt.
Alpha.50 berechnet die AT-/PA-Stilboni für die erworbene, einsetzbare Ausprägung.
Alpha.51 ergänzt die festen AT-/PA-Boni von Unauer Schule und Hammerfaust.
Alpha.52 ergänzt Bornländisch, Hruruzat und Mercenario. Damit sind die
AT-/PA-Stilboni aller sechs waffenlosen WdH3-Stile erfasst; sie addieren sich
je Talent bis +2 AT und +2 PA. Wizard und Druck verwenden dieselben Endwerte.
Alpha.53 ergänzt die Pflichtgrundlagen der Dschungelstämme, ihre drei Varianten
und die belegten Professionszugänge. Vollständige Eingaben können damit auch
für den Hruruzat-Referenzhelden bestimmte Druckwerte liefern; fehlende
Pflichtentscheidungen bleiben sichtbar. Zur Alpha.53-Abnahme bestanden alle 49 privaten Fachfälle,
vier Gegentests mit Originalpaketen und beide Gesamtchecks.
Die drei gezielten Windows-Fälle einschließlich Dateirundlauf und PDF-Export
sind abgenommen; drei Kampfansichten und alle sechs PDF-Seiten wurden
visuell geprüft. Alpha.54 bindet Hammerfaust als verbilligtes Angebot an Thorwal
und die erbende Variante Binnenland. Erwerb und wirksamer Stilbonus bleiben
getrennt. Alpha.55 ergänzt Aberglaube 5, Kulturkunde, die belegten
Professionszugänge und die ausdrückliche Binnenland-Wahl von zwei verschiedenen
Handwerken mit jeweils +1. Die Rasse Thorwaler erhält ihren enthaltenen Jähzorn 6.
Bei vollständigen Pflichtangaben erscheinen die Kampfendwerte samt erworbenem
Hammerfaust-Bonus auch im Druck. Schema 29 ergänzt dafür Talentwahlen an
Kulturvarianten; fehlende Wahlen liefern weiterhin unbekannte Druckwerte.
Alpha.56 ergänzt die Hruruzat-Verbilligung für Darna, Miniwatu, Tocamuyac
und die Verlorenen Stämme samt Chirakah und Shokubunga. Der eigene Erwerb
bleibt erforderlich. Alpha.57 ergänzt die Miniwatu-Pflichtgrundlagen mit
Entfernungssinn, Hitzeresistenz, drei schlechten Eigenschaften, Kulturkunde,
Professionszugängen und der ausdrücklichen Sprachwahl Garethi oder Tulamidya +4.
Vollständige Pflichtangaben liefern bestimmte Hruruzat-Druckwerte; ohne
Sprachwahl bleiben sie unbekannt. Alpha.58 ergänzt Tocamuyac samt Rassenvariante
und den Fischerberuf: enthaltene Merkmale, Schwimmbegabung, Kulturkunde, Seefischerei,
Professionszugänge, Lernbelege und ausdrückliche Pflichtwahlen. Garethi oder Tulamidya
erhält +5. Mit vollständigen Angaben erscheinen die Hruruzat-Endwerte auch im Druck.
Schema 30 ergänzt Einzelbegabung sowie ersetzende Kulturzugänge und automatische
Merkmale an Rassenvarianten. Alpha.59 ergänzt die Darna-Pflichtgrundlagen und die paketgebundene
Viertelzauberer-Grundlage. Garethi oder Tulamidya +3 und Ackerbau oder
Steinschneider/Juwelier +2 werden ausdrücklich gewählt. Die enthaltenen
Punktnachteile, Kulturkunde und Berufszuordnungen sind gebunden. Bei vollständigen
Angaben erscheinen AsP und die erworbenen Hruruzat-Endwerte auch im Druck.
Schema 31 bindet die magische Grundlage und 45 mögliche Übernatürliche Begabungen,
ohne Zauber oder Zusatzvorteile automatisch zu vergeben. Alpha.60 ergänzt die Pflichtgrundlagen der Verlorenen Stämme, Chirakah und
Shokubunga bis zur Hruruzat-Druckausgabe. Freier Viertelzauberer-Erwerb, magische
Zusatzvorteile und vollständige schamanische Berufsregeln bleiben offen.
Weitere freiwillige Merkmalsdefinitionen, Stilmechaniken und die vollständige
Bindung aller RKP-Vergaben bleiben gesonderte Aufgaben.

Der historische begrenzte Fernhändler-Arbeitsstand verwendet Schema 14 / alpha.12.
Er ergänzt die ausdrückliche Alternative Geländekunde/Ortskenntnis mit
getrennten Ausprägungen und Lernbelegen. Nach Programm- und privatem
Regelpaketbau startet `RKP-Fernhaendler starten.bat` diesen Teilumfang.
Weitere offene Professionsregeln bleiben sichtbar. Dieser Alpha-12-Stand bleibt
als historischer Prüfstand startbar.
Der bisherige Hirten-Arbeitsstand alpha.11 bleibt separat startbar.

Der historische Fernhändler-/Kauffahrer-Teilauftrag **Kommerzielles
Interesse** verwendet Schema 15 / alpha.14. Vier verschiedene Listentalente
(+4/+2/+1/+1) und die vollständige Umverteilung betroffener ursprünglicher
Professionsboni werden im Rust-Kern ausgewertet und im Wizard ausdrücklich
gewählt. `RKP-Kommerzielles Interesse starten.bat` öffnet dieses Arbeitsregelpaket.
[ADR 0039](docs/adr/0039-talentwahl-und-quellbonus-umverteilung.md) beschreibt den
Vertrag; spätere Ergänzungen und die Referenzabnahme stehen in der TODO-Liste.

Das druckbare Heldendokument entsteht in M7. Der
[Druckplan](docs/plans/heldendokument.md) beschreibt Vorlagenabgleich,
tintensparende A4-Bögen, Datenbedarf, PDF/Vorschau/Druck und Abnahme.
DOC-001 liefert den geprüften Vorlagenabgleich, die private Feldmatrix und
[neutrale Muster-PDF-Renderer](prototypes/hero-document/README.md).
[ADR 0025](docs/adr/0025-heldendokument-rendererprobe.md) wählt Typst 0.15.1.
DOC-002 liefert die abgenommene reine Rust-Druckprojektion und generierte Verträge;
[ADR 0026](docs/adr/0026-rust-druckprojektion.md) beschreibt Werte und Datenlücken.
DOC-003 ergänzt den [A4-PDF-Dienst](crates/hero-pdf/README.md) mit Typst und
separaten PDF-Optionen. DOC-004 ergänzt derzeit die eigene Druckvorschau,
PDF-Speicherung und nativen Windows-Druck; die vollständige Abnahme steht noch aus.
[ADR 0028](docs/adr/0028-ausgabesitzung-und-windows-druck.md) beschreibt die
unveränderliche Ausgabesitzung und die geplante Begleiter-Erweiterung von M7.

Der abgenommene Referenzschnitt führt einen nichtmagischen Helden über alle zwölf
Erstellungsschritte, validiert ihn und speichert ihn als versionierte JSON-Datei.
Der festgelegte Referenzpfad lautet:

`mittellaender` → `mittellaendische-staedte` → `handwerker-handwerkerin`

Der historische begrenzte Novadi-Geländekunde-Kontext verwendet das Arbeitsregelpaket
`0.2.0-alpha.13` im bestehenden Schema 14. `RKP-Novadi starten.bat` öffnet diesen
Prüfstand. Die feste Wüstenkunde benötigt einen eigenen Aufenthaltsbeleg; beide
belegten Geschlechtskontexte und ihre Oasenvarianten nutzen denselben Kulturplatz.
Die damals offenen Novadi-Profile und weitere Berufsregeln wurden in den
Folgepaketen ergänzt. Einzelheiten und aktuelle Restgrenzen stehen in der
[TODO-Liste](TODO.md).

## Technischer Rahmen

- Tauri als Desktop-Shell
- React, Vite und TypeScript für die Oberfläche
- Rust als alleinige Quelle für Domänenmodell, Regeln, Speicherung und Import
- `pnpm` und ein Cargo-Workspace für Build und Tests
- YAML als Pflegeformat der privaten Regeldaten; deterministisch erzeugtes JSON
  als Laufzeitformat

Die Architekturentscheidungen sind unter [docs/adr](docs/adr) dokumentiert.

Der historische CORE-005-Referenzprüfstand verwendet den ausdrücklich gewählten Beruf
Schreiner/Tischler und das separate Arbeitsregelpaket `0.2.0-alpha.9`.
`Handwerker-Referenz starten.bat` startet diesen Prüfstand; der normale
Entwicklungsstart und historische Paketbindungen bleiben davon getrennt.
Haupt-/Hilfstalente, Waffenwahl, Ortskenntnis und Aufenthaltsbelege sind
explizite Eingaben. Die noch offene allgemeine RKP-Abnahme wird dadurch
nicht ersetzt. Einzelheiten stehen in [ADR 0033](docs/adr/0033-handwerker-referenzpfad-und-schema-v11.md).

Die quelllokalen Ersetzungen und Entfernungen der 18 betroffenen RKP-Pakete
stehen separat in `0.2.0-alpha.10` bereit.
`RKP-Ersetzungen starten.bat` startet diesen Arbeitsstand. Schema 12 ergänzt
die gezielten Quellenänderungen; bisherige Pakete bleiben lesbar. In diesem
Schema-12-Stand bleibt die passende Geländeart des Hirten ungeklärt. Einzelheiten stehen in
[ADR 0035](docs/adr/0035-quelllokale-paket-sf-aenderungen.md).

## KI-Steuerung über MCP

Im Erstellungsassistenten „KI-Steuerung“ aufklappen und „KI-Steuerung aktivieren“
wählen. Die angezeigten Verbindungseinstellungen in die MCP-Konfiguration der
KI-Anwendung übernehmen. Benötigt wird Node.js 24 im Suchpfad. Der lokale
MCP-Adapter wird beim Start im Entwicklungsmodus und beim Desktop-Build
automatisch gebündelt und als Anwendungsressource bereitgestellt.

Die drei Werkzeuge arbeiten am gerade geöffneten Helden:

| Werkzeug                | Wirkung                                                                                                                        |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| `held_lesen`            | Aktueller Snapshot mit `sitzungsrevision`, Formularoptionen und Regelmeldungen.                                                |
| `aenderung_pruefen`     | Vollständige Schrittänderung samt `basisrevision` auswerten; liefert Vorschau und `pruefung_id`, ohne den Helden zu verändern. |
| `aenderung_uebernehmen` | Genau diese einmalige `pruefung_id` am unveränderten Bearbeitungsstand übernehmen.                                             |

Beispiel für `aenderung_pruefen` nach `held_lesen` (Revision aus der echten
Antwort einsetzen, unveränderte Felder des Schritts beibehalten):

```json
{
  "basisrevision": "1",
  "aenderung": {
    "schritt": "konzept",
    "rolle": "Reisender Handwerker",
    "notizen": null,
    "geschlecht": "divers"
  }
}
```

Danach `aenderung_uebernehmen` mit `{ "pruefung_id": "ID aus der Prüfung" }`
aufrufen. Bei einem Revisionskonflikt erneut lesen und prüfen. `bereit` bedeutet
eine ausgeführte Aktion; die fachlichen Prüfmeldungen und der Heldenstatus
bleiben maßgeblich. Die KI verwendet nur bereits implementierte Fachfunktionen.

Übernommene Änderungen erscheinen im Fenster und bleiben bis zum normalen
Speichern ungespeichert. Offene Formulareingaben bleiben bei KI-Änderungen
erhalten; veraltete Eingaben müssen vor einer Übernahme abgeglichen werden.
Dateiwechsel, „KI-Verbindung trennen“ und Programmende beenden den Zugang.
Die Verbindungseinstellungen enthalten ein nur für diese Aktivierung gültiges
Zugangstoken. Nach erneutem Aktivieren die neuen Einstellungen verwenden.

Entwicklungsprüfungen: `pnpm mcp:build`, `pnpm test:mcp` und
`cargo test --locked -p heldenprogramm --lib mcp`. Die
[Windows-Abnahme](docs/qa/mcp-steuerung.md) prüft den vollständigen Weg durch die
Anwendung; [ADR 0036](docs/adr/0036-lokale-mcp-steuerung.md) beschreibt die Grenzen.

## Voraussetzungen

- Windows 10 oder neuer mit Microsoft Edge WebView2
- Microsoft C++ Build Tools mit „Desktopentwicklung mit C++“
- Node.js 24.22 LTS (siehe `.node-version`)
- pnpm 11.19
- Rust 1.94.1 für `x86_64-pc-windows-msvc`

Node-, pnpm- und Rust-Versionen sind im Repository festgeschrieben. Eine
Node-Version außerhalb von 24.22.x wird wegen `engine-strict` abgelehnt.

## Workspace

```text
apps/desktop/          React-/Vite-Oberfläche und Tauri-Anwendung
crates/domain/         plattformunabhängiges Rust-Domänenmodell
crates/contracts/      öffentliche DTOs und TypeScript-Export
crates/rule-data/      typisierte Regeldatenverträge und Schemaexport
crates/rule-engine/    reine, deterministische Regelauswertung
crates/hero-document/  rendererunabhängige Druckprojektion und Auswertungsnachweis
crates/hero-pdf/       lokaler PDF-Dienst und geprüfte Typst-Ressourcen
crates/hero-file/      Heldendateivertrag, Serialisierung und Migrationen
crates/hero-storage/   begrenztes Lesen und atomare lokale Speicherung
crates/hld-import/     sicherer ZIP/XML-Import und reiner Altbestandseditor
crates/wizard/         reine Formularprojektion und schrittweise Bearbeitung
packages/contracts/    generiertes privates TypeScript-Vertragspaket
Cargo.toml             gemeinsamer Cargo-Workspace
pnpm-workspace.yaml    gemeinsamer JavaScript-Workspace
```

Abhängigkeiten werden aus dem Wurzelverzeichnis installiert:

```powershell
pnpm install --frozen-lockfile
```

## Entwicklung und Build

Die Desktop-Anwendung benötigt das separat gebaute private Regelpaket. Für die
Entwicklung am aktuellen Alpha.112-Stand wird ausschließlich ein absoluter Pfad akzeptiert:

```powershell
$env:HELDENPROGRAMM_RULEPACK = (Resolve-Path "..\regelwerk\generated\dsa-4.1-wdh3-0.2.0-alpha.112.rulepack.json").Path
```

```powershell
# Desktop-Anwendung im Entwicklungsmodus starten
pnpm dev

# Nur React/TypeScript bauen
pnpm build:web

# Gesamten Rust-Workspace prüfen
pnpm cargo:check

# Optimierte Windows-EXE ohne Installer erzeugen
pnpm build:desktop
```

Die datenfreie Release-EXE entsteht unter `target/release/heldenprogramm.exe`.
Sie enthält kein privates Regelpaket und startet ohne konfigurierte
Umgebungsvariable im eingeschränkten Altbestandsmodus.

Unter Windows verwendet `Heldenprogramm starten.bat` vorrangig den Pfad aus
`HELDENPROGRAMM_RULEPACK`. Ohne Vorgabe wählt der Starter bei jedem Start aus
`../regelwerk/generated` das Paket `dsa-4.1-wdh3-<Version>.rulepack.json` mit der
höchsten Versionsnummer. Bei gleicher Haupt-, Neben- und Patchversion gilt
Alpha vor Beta vor RC vor der finalen Version, jeweils numerisch aufsteigend.
Das Änderungsdatum spielt keine Rolle.
`RKP-Alpha112 starten.bat` wählt ausdrücklich `0.2.0-alpha.112`.
`RKP-Alpha48 starten.bat` bleibt für den historischen Konsolidierungsstand erhalten.
Fehlt die EXE, nennt der normale Starter den Buildbefehl und beendet sich;
fehlt sein Regelpaket, startet er den eingeschränkten Altbestandsmodus.
Das Standardpaket entsteht im Regelwerk-Repository mit
`node scripts/build-rkp-abgleich.mjs`. Die Anwendung selbst lehnt relative
Pfade, Dateien über 64 MiB, ungültiges JSON, abweichende Prüfsummen und
inkonsistente Regeldaten mit einer deutschen Einrichtungsmeldung ab.

## Qualitätsprüfung

Der verbindliche Gesamtcheck verwendet exakt dieselben Schritte lokal und in
GitHub Actions:

```powershell
pnpm check
```

Der Befehl bricht beim ersten Fehler ab und prüft nacheinander Formatierung,
ESLint, TypeScript, Schemas, React- und Rust-Tests, Rustfmt, Clippy sowie Web- und
Desktop-Build. Für eine gezielte Fehlersuche stehen die Einzelgates bereit:

| Befehl                        | Prüfung                                   |
| ----------------------------- | ----------------------------------------- |
| `pnpm format:check`           | Prettier ohne Dateiänderungen             |
| `pnpm lint`                   | ESLint; Warnungen gelten als Fehler       |
| `pnpm typecheck`              | TypeScript ohne Ausgabe von Builddateien  |
| `pnpm contracts:check`        | Bytegenauer Rust→TypeScript-Vertrag       |
| `pnpm rules:schema:check`     | Bytegenauer Rust→JSON-Schema-Vertrag      |
| `pnpm schema:check`           | JSON-Schemas und ihre JSON-/YAML-Fixtures |
| `pnpm test:web`               | React-Unit-Tests mit Vitest               |
| `pnpm test:invariants`        | 256 deterministische Fälle je Invariante  |
| `pnpm hld:fixtures:check`     | HLD-Korpus, Datenschutz und Fehlermatrix  |
| `pnpm rust:fmt`               | Rust-Formatierung                         |
| `pnpm rust:clippy`            | Clippy für alle Targets und Features      |
| `pnpm test:rust`              | Rust-Unit-Tests                           |
| `pnpm e2e:boundary:check`     | Ausschluss der E2E-Instrumentierung       |
| `pnpm release:versions:check` | Einheitliche App-Version `0.2.0-beta.2`   |
| `pnpm release:boundary:check` | Datenfreier normaler Produktionsbuild     |

## Private Windows-Auslieferung

Die vollständige private Ausgabe wird ausschließlich aus dem privaten
Regelwerk-Repository gebaut. Dessen `pnpm release:check` erzeugt temporär ein
zweimal bytegleich geprüftes Regelpaket, baut die Anwendung mit dem isolierten
Cargo-Feature `private-release` und verifiziert NSIS-Installer sowie portable
ZIP-Datei. Der normale Befehl `pnpm build:desktop` aktiviert dieses Feature
niemals.

Nur der private Build darf ohne `HELDENPROGRAMM_RULEPACK` auf die eingebettete
Ressource zurückfallen. Ist die Variable gesetzt, besitzt ihr Wert immer
Vorrang; ein fehlerhafter Override wird sichtbar abgelehnt und nicht durch das
eingebettete Paket verdeckt. Das Code-Repository enthält weder das private
Staging noch erzeugte Release-Dateien.

Der Installer verwendet NSIS, installiert ohne Administratorrechte nur für den
aktuellen Benutzer und bringt die vollständige WebView2-Offline-Laufzeit mit.
MSI, Updater und Codesignatur gehören nicht zu v0.1. Das private
Release-Handbuch und die Prüfsummen liegen zusammen mit den Binärdateien im
privaten Regelwerk. Für die freigegebene Testausgabe werden ausschließlich
die vier geprüften Release-Dateien im öffentlichen Code-Repository angeboten.

Die private Windows-Abnahme wird aus dem Regel-Repository gestartet. Sie baut
ein temporäres Regelpaket sowie eine ausschließlich für den Test
instrumentierte Release-EXE und führt sieben serielle Desktop-Szenarien aus:

```powershell
cd ..\regelwerk
pnpm qa:acceptance
```

Für eine gezielte Diagnose können im Code-Repository `pnpm e2e:build` und – mit
`HELDENPROGRAMM_E2E_SPEC`, `HELDENPROGRAMM_RULEPACK` und
`HELDENPROGRAMM_E2E_TEMP` – `pnpm e2e:run` getrennt ausgeführt werden. Die
gelegentliche Diagnose des eingebetteten Dienstes, dass `tauri-driver` fehlt,
ist in dieser Konfiguration erwartbar: QA-002 verwendet absichtlich den
eingebetteten Treiber.

Öffentliche Datenschemas liegen unter `schemas` und verwenden JSON Schema Draft
2020-12. Zu jedem `name.schema.json` gehören mindestens ein gültiges und ein
ungültiges Beispiel unter `schemas/fixtures/name/valid` beziehungsweise
`schemas/fixtures/name/invalid`.

## Domänen- und TypeScript-Verträge

Rust ist die alleinige Quelle für den Heldenentwurf und öffentliche DTOs. Die
Oberfläche importiert diese Typen aus `@heldenprogramm/contracts`. Nach einer
Änderung an einem öffentlichen Rust-Typ werden die versionierten Bindings neu
erzeugt:

```powershell
pnpm contracts:generate
```

`pnpm contracts:check` erzeugt denselben Bestand in einem temporären Verzeichnis
und meldet geänderte, fehlende oder zusätzliche Dateien. Die generierten Dateien
werden nicht manuell bearbeitet.

## Regeldatenschemas

`heldenprogramm-rule-data` ist die kanonische Quelle für die YAML-Verträge der
22 formalisierten Katalogarten und ihrer Referenzen. Der Vertrag umfasst neben
Rassen, Kulturen, Professionen, Merkmalen und Sonderfertigkeiten auch
Fertigkeiten, Zauber, Repräsentationen, Liturgien, Rituale, Traditionen, Weihen,
Altersgrundgruppen, Ausrüstung und Tierdaten. Die 21 Draft-2020-12-Schemas und ihr
Prüfsummenmanifest werden erzeugt mit:

```powershell
pnpm rules:schema:generate
```

Der aktuelle Vertrag verwendet `schema_version: 78`. Der Reader akzeptiert
die Versionen 7 bis 78. Jede YAML-Datei enthält genau einen Eintrag mit
`katalogart` und `eintrag`. Bedingungen, Berechnungen und Paketoperationen sind
diskriminierte Typen; noch nicht formalisierte Angaben bleiben ausdrücklich
`ausstehend`. Das Repository enthält auch die historischen Schema-Snapshots v1
bis v77. Der aktuelle v78-Snapshot im privaten Regel-Repository ist
bytegleich und durch Prüfsummen gesichert. Für den fallbezogenen DATA-004-Ausschnitt ergänzte v2 typisierte Varianten- und
Punktewahlgruppen, Kombinationsprioritäten, aktive Zielbedingungen,
mehrstufige Würfelauswertungen sowie geschlossene Ersetzungsoperationen für
Aussehen, Größe, Gewicht und Katalogsammlungen. Schema v3 modelliert weltliche
Talente als geschlossene Union mit Gruppe, Aktivierung, Probe, Behinderung,
Maximalwert, Voraussetzungen, Ersatzfertigkeiten, Spezialisierung und
Abhängigkeiten. Schema v4 ergänzt den vollständigen Zaubervertrag: Probe,
Technik, eigene Zaubermerkmale, Verbreitung nach Tradition und tatsächlicher
Repräsentation, Anwendungswerte, Wirkung, Varianten und Gegenzauber. Formeln
sind ausdrücklich nicht ausführbare Kurzregeln mit Quellenbeleg. Einzelne
quellenbedingt fehlende Angaben bleiben nachvollziehbar dokumentiert und werden
im privaten Inventar einzeln freigegeben; sie erhalten keine erfundenen Werte.
Details stehen in [ADR 0022](docs/adr/0022-vollstaendiger-zauberkatalog.md).
Schema v5 ergänzt Liturgien und Kultprofile mit Herkunft, Erlernbarkeit,
Erwerb, typisierten Anwendungswerten, permanenten Kostenanteilen, Varianten
und Aufstufungen. Quellenbelegte Kurzregeln bleiben von automatischer Ausführung
getrennt; Details stehen in
[ADR 0023](docs/adr/0023-vollstaendiger-liturgiekatalog.md).
Schema v6 ergänzt Rituale mit getrennten Anwendungsphasen, Mehrfachzugang,
Ritualkenntnissen, Objekt- und Zeichenregeln sowie separat adressierbaren
Varianten. Details stehen in
[ADR 0024](docs/adr/0024-vollstaendiger-ritualkatalog.md).
Schema v7 ergänzt Tierprofile, Ausbildungen, Tierfähigkeiten, Vertrautenprofile
und gemeinsame Tierregeln. Startwerte, Maxima, Einheiten und Kostenträger bleiben
getrennt. Details stehen in [ADR 0029](docs/adr/0029-tierkatalog-und-schema-v7.md).
Echte Regeldaten verbleiben im
privaten Schwester-Repository; der deterministische JSON-Paketbau gehört zu
`DATA-003`.

Schema v8 ergänzt die RKP-Auswahlmetadaten. Schema v9 ergänzt typisierte
Sonderfertigkeitswirkungen, Erwerbsstaffeln, Aufenthaltsvoraussetzungen und
Merkmalsaufwertungen. Die Engine prüft transitive Einsetzbarkeit und tatsächliche
Paketverbilligungen; situative Proben werden über explizite Kontextabfragen
ausgewertet. Quellenbelegte Kurzregeln bleiben beschreibend. Einzelheiten und
die damaligen Anwendungsgrenzen stehen in
[ADR 0031](docs/adr/0031-sonderfertigkeiten-und-schema-v9.md).
Schema v10 bindet automatische und verbilligte parametrisierte SF an stabile
Vergabe-IDs des konkreten RKP-Ursprungs. Feste Varianten, eingeschränkte Auswahl
und ergänzende Gelände lassen sich damit getrennt auswerten. Mehrere Quellen
bleiben nachweisbar; gleicher Geländebesitz zählt für Wirkung und Erwerbsstaffel
einmal. Heldendateiformat 6 bleibt unverändert: Variante und Lernbeleg werden
anhand der Vergabe-ID erhalten. Alte Zustände ohne eindeutigen Paketursprung
bleiben mit ihren Eingaben als Konflikt sichtbar. Details stehen in
[ADR 0032](docs/adr/0032-variantenbindung-fuer-paketsonderfertigkeiten.md).
Der Referenzindex bewahrt die Schemaversion der Quelldokumente getrennt von
der Paketversion. So bleibt die belegte historische Alterszuordnung älterer
Rassen auch im gemischten Schema-9-Paket erhalten. Neue Einträge ohne
ausdrückliche Zuordnung oder Herkunftsnachweis erhalten keine angenommene Altersgruppe.

Schema v24 ergänzt kontextgebundene Grundausrüstung, freiwillige Einzelwahlen
und Besitzwahl-Ersetzungen durch Berufsvarianten. Schema v25 erlaubt bei
entsprechend belegten Altersgrundgruppen eine freie Alterswahl ohne feste
Obergrenze. Schema v26 bindet eine übertragbare SF-Verbilligung an ausdrücklich
geprüfte Ersatzziele. Schema v27 ergänzt ausdrücklich gewählte Ausprägungen
dieser Ziele und exklusive Varianten einer einzelnen SF-Kenntnis.
[ADR 0044](docs/adr/0044-exklusive-sf-varianten-und-ersatzwahl.md) beschreibt
Bindung, Erwerb und Kompatibilität. Schema v28 ergänzt typisierte waffenlose
Stilboni mit explizitem Talentbezug und Wirkungen der gewählten SF-Variante.
[ADR 0045](docs/adr/0045-waffenlose-stilboni-und-variantenwirkungen.md) beschreibt
die gemeinsame Berechnung und die unveränderten historischen Snapshots.
Schema v29 ergänzt Talentwahlen aktiver Kulturvarianten mit eigenem Ursprung.
[ADR 0046](docs/adr/0046-kulturvarianten-talentwahlen.md) beschreibt gültige
Entscheidungen, Variantenverlust und historische Paketbindungen.
Schema v30 ergänzt Einzelbegabung und ersetzende Rassenvarianten.
[ADR 0047](docs/adr/0047-einzelbegabung-und-rassenvarianten.md) beschreibt
Lernregeln, Kulturzugänge, automatische Merkmale und historische Grenzen.
Schema v31 ergänzt die paketgebundene Viertelzauberer-Grundlage und getrennte
Begabungsoptionen. [ADR 0048](docs/adr/0048-viertelzauberer-grundlage.md)
beschreibt Lebenszyklus, AsP und die Abgrenzung zu regulären Zaubern.
Schema v32 ergänzt [Ersetzungen von Kulturwahlen](docs/adr/0049-kulturwahl-ersetzungen.md).
Schema v33 überträgt [Sprachprofile und Lehrsprachen](docs/adr/0050-sprachprofile-und-lehrsprachen.md).
Schema v34 ergänzt [Merkmalskenntnisse und gekoppelte Wahlgruppen](docs/adr/0051-merkmalskenntnisse.md).
Schema v35 ergänzt [magische Ausbildung und Erwerbsbelege](docs/adr/0052-magische-ausbildung.md).
Schema v36 ordnet [einzelnen Startzaubern eine fremde Repräsentation](docs/adr/0053-fremde-startzauber.md) zu.
Schema v44 enthält die [gemeinsamen Lehrregeln](docs/adr/0061-akademielehre.md).
Schema v61 grenzt [ungeeignete Vorurteile auf benannte Gruppen](docs/adr/0079-vorurteilsgruppen.md) ein.
Schema v62 ergänzt die [Wahl der Verpflichtung und des Meisterhandwerks](docs/adr/0080-verpflichtungswahl.md)
sowie die empfohlenen Bereiche für Weltfremd.
Schema v63 trennt den [Gastunterricht](docs/adr/0081-gastunterricht.md)
vom regulären Lehrplan und ergänzt Hinweise zu Vor- und Nachteilen.
Schema v78 ergänzt [Wahre Namen und Bannkreise](docs/adr/0096-wahre-namen-und-bannkreise.md).
Schema v77 ergänzt [Gildenwechsel, Kampfstile und Nachteile](docs/adr/0095-gildenwechsel-und-nachteile.md).
Schema v76 unterstützt den [Tausch einer Merkmalskenntnis gegen Start-AP](docs/adr/0094-alternative-merkmalskenntnis.md).
Schema v75 ergänzt [Punktvorteile und Kampfsonderfertigkeiten](docs/adr/0093-punktvorteile-und-kampfsonderfertigkeiten.md).
Schema v74 unterstützt [Besitz und Unterricht in Pflichtprofilen](docs/adr/0092-pflichtprofile-und-lernkosten.md).
Schema v73 erlaubt eine [persönliche Aufnahmefrage](docs/adr/0091-persoenliche-aufnahmefrage.md).
Schema v72 prüft [Bindung und Voraussetzungen von Objektritualen](docs/adr/0090-ritual-mit-bindung.md).
Schema v71 erlaubt [Ritualunterricht ohne Verpflichtung](docs/adr/0089-ritualunterricht-ohne-verpflichtung.md).
Schema v70 verknüpft [Tiergestalt und Zauberwahl](docs/adr/0088-tiergestalt-und-gastunterricht.md)
und erlaubt eine gemeinsame Obergrenze für mehrere Gastlehrer.
Schema v69 unterstützt [unterschiedliche Talentboni und Fremdunterricht](docs/adr/0087-talentwahl-und-fremdunterricht.md).
Schema v68 trennt [Schulkleidung und Aufnahmebedingungen](docs/adr/0086-schulkleidung.md).
Schema v67 ergänzt [zwei Fremdsprachen und Gastunterricht](docs/adr/0085-zwei-fremdsprachen-und-gastunterricht.md).
Schema v66 erlaubt [Kulturvarianten als Zugang und begrenzten Unterricht](docs/adr/0084-kulturvarianten-und-lehrliste.md).
Schema v65 kombiniert [Bekenntnis und Verpflichtungswahl](docs/adr/0083-aufnahme-und-verpflichtungen.md).
Der Assistent zeigt verbindliche Ausschlüsse getrennt an.
Schema v64 verknüpft [Sprachen und Schriften](docs/adr/0082-schriftwahl-und-startgeld.md)
und rechnet Geld aus festen Ausrüstungspaketen zum Startkapital.
Schema v60 ergänzt [früheren Unterricht und Fremdsprachenwahl](docs/adr/0078-frueherer-unterricht.md).
Schema v59 ergänzt [Aufnahmeprüfung und jahrgangsabhängige Lehre](docs/adr/0077-lehrplan.md).
Schema v58 ordnet [Fremdunterricht und Selbststudium](docs/adr/0076-fremdunterricht.md) einzelnen Formeln zu.
Schema v57 trennt den regulären Unterricht von der [Einzelfreigabe seltener Lehrformeln](docs/adr/0075-lehrfreigabe.md).
Schema v56 ergänzt die [verbindliche Lehrliste, den Schulkodex und die einzelne Tiergestalt](docs/adr/0074-lehrliste-und-tiergestalt.md).
Schema v55 unterstützt ein [Bekenntnis ohne weitere Bindung](docs/adr/0073-aufnahme-und-ausruestungsbudget.md) und ein zweckgebundenes Ausrüstungsbudget.
Schema v54 ergänzt den [Bordunterricht](docs/adr/0072-bordunterricht.md) mit erstem Abschlussjahr, Fremdsprachenwahl und zusätzlichen Formeln des Schulschiffs.
Schema v53 erlaubt eine [Lernerschwernis nach Zaubermerkmal](docs/adr/0071-lernerschwernis.md) mit Ausnahmen. Eine reguläre Schule kann ohne zusätzliche Verpflichtung auskommen.
Schema v52 ergänzt die [Aufnahmeordnung](docs/adr/0070-aufnahmeordnung.md) für Schulen mit Glaubensvoraussetzung, zusätzlicher Verpflichtung und bedingtem Unterricht.
Schema v51 verbindet die [reguläre Lehre](docs/adr/0069-regulaere-lehre.md) mit dem Ausbildungszweig und unterstützt Zuschläge zur Wundschwelle.
Schema v50 bildet [doppelte Lernkosten](docs/adr/0067-doppelte-lernkosten.md) eines Nachteils für ausgewählte magische Sonderfertigkeiten ab.
Schema v49 verknüpft den [Unterricht in Bann- und Schutzkreisen](docs/adr/0066-kreisunterricht.md) mit dem Kauf im Assistenten.
Schema v48 ergänzt die [Ordnung der Schmerzschule und vereinbarte GP](docs/adr/0065-schmerzschulordnung.md).
Schema v47 ergänzt die [Ordnung der Wandelschule](docs/adr/0064-wandelschulordnung.md).
Schema v46 ergänzt die [Schulordnung und den Gildenwechsel](docs/adr/0063-schulordnung.md).
Schema v45 ergänzt [Grenzen für Eigenschaften und Talentsteigerungen](docs/adr/0062-erschaffungsgrenzen.md).
Schema v43 ergänzt [Ritualunterricht und magische Merkmale](docs/adr/0060-ritualunterricht.md).
Schema v42 ergänzt die [Konzilslehre](docs/adr/0059-konzilslehre.md) mit zusätzlicher Lehrzeit und wählbarer Hexalogieregel.
Schema v41 ergänzt [Selbststudium und Unterricht nach dem Umsturz](docs/adr/0058-elementarschule.md).
Schema v40 ergänzt die [gemeinsame Lehre in Rashdul](docs/adr/0057-gemeinsame-lehre.md).
Schema v39 ergänzt die [beiden Abschlusswege in Elburum](docs/adr/0056-schmerzschule.md).
Schema v38 ergänzt die [Wandelschule](docs/adr/0055-wandelschule.md) mit getrennten Zauberwerten und Lernkosten.
Schema v37 erfasst die [historische Ausbildung und das Lehrangebot](docs/adr/0054-historische-ausbildung.md).

Der öffentliche Vertrag für ein erzeugtes Regelpaket gehört ebenfalls zu diesem
Crate. Paketformat v2 beschreibt Manifest, alle 22 Katalogmaps, Referenzindex und die
eingebettete SHA-256-Prüfsumme. Der private YAML→JSON-Builder liegt dagegen im
Regel-Repository; erzeugte `*.rulepack.json`-Dateien werden nicht versioniert.
`pruefe_regelpaket_bytes` stellt die identische RFC-8785-/SHA-256-Prüfung für
die Laufzeit bereit und führt anschließend die typisierte Regeldatenprüfung aus.

## Wizard-Shell

`initialisiere_wizard` lädt beim ersten erfolgreichen Aufruf das konfigurierte
Regelpaket, erzeugt einen leeren Heldenentwurf und wertet ihn mit der echten
Regel-Engine aus. Der Snapshot bleibt bis zum Schließen stabil. Ein Fehler kann
nach Korrektur von Pfad oder Paket über „Erneut versuchen“ neu geprüft werden.

Die Oberfläche zeigt alle zwölf Erstellungsschritte, GP-/AP-Salden und nach
Schritt zugeordnete Prüfergebnisse. `heldenprogramm-wizard` projiziert dafür
ausschließlich zulässige Optionen, Eingabebereiche und Würfelanforderungen aus
dem privaten Regelpaket. React enthält keine Regellogik und erhält auch nicht
das vollständige Regelpaket.

Jeder Schritt besitzt einen lokalen Formularentwurf. `Übernehmen` sendet den
vollständigen Schritt transaktional an Rust, gleicht abhängige Folgeentscheidungen
ab und wertet den Helden kanonisch neu aus. `Übernehmen und weiter` führt dieselbe
Transaktion aus und navigiert danach. Beim Verlassen offener Eingaben kann der
Entwurf übernommen, verworfen oder weiter bearbeitet werden. Aussehens- und
Alterswürfe lassen sich einzeln eingeben oder lokal mit WebCrypto erzeugen; die
Regel-Engine selbst bleibt zufallsfrei.

Im Schritt „Persönlichkeit“ bietet der **Namensgenerator** vier frei erfundene
Vorschläge zur Auswahl. Der Generator wählt den Stil zuerst nach der Kultur,
dann nach der Herkunft. Ohne Zuordnung startet er mit dem Mittelreich.
Namensstil und Vornamen lassen sich unabhängig vom Helden ändern. „Nur Vorname“
kürzt die aktuellen Vorschläge, „Neu würfeln“ erzeugt vier weitere. Erst ein
Klick auf einen Namen setzt ihn in den bearbeitbaren Entwurf ein. Der Generator
arbeitet offline und gibt keine verbindlichen Namensregeln vor.

UI-002 begrenzt die Auswahl bewusst auf den Referenzpfad Mittelländer,
Mittelländische Städte und Handwerker/Handwerkerin. Weitere Erstellungswege,
freie AP-Ausgaben und zusätzliche Ausrüstungskäufe folgen später.

Die Darstellung bietet `System`, `Hell` und `Dunkel`. Eine manuelle Wahl wird
lokal unter `heldenprogramm.theme` gespeichert; Systemmodus entfernt diese
Überschreibung. Quellen aus WdH3, WdS2 und LC2 können über URL-genau freigegebene
F-Shop-Verweise im Standardbrowser geöffnet werden. Unbekannte Quellen bleiben
ohne erfundenen Link sichtbar. Es werden keine externen Schriften, Bilder,
Flufftexte oder Webinhalte innerhalb der Anwendung geladen.

## Heldendateien

`heldenprogramm-hero-file` definiert das eigene Format `*.held.json`. Das
aktuelle Format v6 unterscheidet zwei geschlossene Inhaltsarten: normale
Heldenentwürfe binden sich an Regel-, Paket-, Schema- und Paketformatversion
sowie die SHA-256-Prüfsumme des verwendeten Regelpakets; importierte
HLD-Altbestände besitzen bewusst keine fachlich falsche Regelpaketbindung.
`lade_heldendatei` liest ausschließlich UTF-8-JSON, prüft alle Felder strikt und
migriert v0 bis v5 sequenziell nach v6. Neben Geschlecht und AP-Zweckbindungen
ergänzt die v3-Migration leere Mehrfachprofessionen und Paketwahlen sowie
`aussehen: null`; ein historischer Alterswert wird verlustfrei als freie
Alterswahl übernommen. Das Ergebnis
enthält das aktuelle Dokument und die ausgeführten Migrationsschritte.
Version 5 bindet Spielleiterfreigaben an ihren konkreten Anlass. Version 6
ergänzt den ausdrücklich optionalen SF-Lernbeleg. Historische Dateien erhalten
`lernbeleg: null`; Aufenthalt und Anerkennung werden niemals erfunden. Die
ursprüngliche Regelpaketbindung und die Reihenfolge eigener SF-Käufe bleiben erhalten.

`serialisiere_heldendatei` erzeugt deterministisches, eingerücktes JSON mit LF
und abschließendem Zeilenumbruch. Beide Funktionen arbeiten weiterhin nur im
Speicher. `heldenprogramm-hero-storage` ergänzt ein Größenlimit von 16 MiB,
SHA-256-Fingerabdrücke gegen externe Änderungen und atomare Dateisystemzugriffe.

Die Wizard-Kopfzeile bietet `Neu`, `Öffnen`, `Speichern` und `Speichern unter`.
Beim Überschreiben einer gültigen Datei entsteht genau eine bytegleiche
Sicherung `<name>.held.json.bak`. Beschädigte oder fremde Ziele werden nie
überschrieben. Ist eine Hauptdatei beschädigt, kann eine gültige Sicherung
bewusst als ungebundener Rettungsstand geöffnet und anschließend nur unter einem
neuen Namen gespeichert werden.

## HLD-Import und Altbestände

„HLD importieren“ analysiert ein lokales `*.hld`-Archiv ausschließlich lesend
und vollständig im Speicher. Nach einer Suche wird genau ein Held ausgewählt
und als neuer, ungebundener Altbestand übernommen. Das Quellarchiv wird weder
extrahiert noch umbenannt oder überschrieben. Archivname, XML-Eintrag,
Legacy-Key, erkannte Regelsysteme sowie SHA-256-Prüfsummen von Archiv und Eintrag
bleiben als unveränderliche Herkunft im v4-Dokument erhalten.

Der Import begrenzt Archiv- und Eintragsgrößen, Anzahl und Namen der ZIP-Einträge,
Kompressionsverhältnis, XML-Tiefe, Knoten, Attribute und Textwerte. Verzeichnisse,
Pfadtraversal, Verschlüsselung, unbekannte Kompressionsarten, DTDs und unbekannte
Entitäten werden abgelehnt. XML-Signaturen werden weder geprüft noch ausgeführt;
der Signaturblock und `held.xml.tree` werden nicht übernommen. Ein beschädigter
XML-Held verdeckt andere gültige Einträge im Archiv nicht.

DSA-4.1-, Myranor- und unbekannte Bestände bleiben im eigenständigen
Altbestandseditor vollständig editierbar. Verständliche Bereiche ergänzen den
vollständigen technischen XML-Baum; unbekannte Werte bleiben typisiert erhalten
und erscheinen mit Pfad und Quellwert im Importbericht. Die DSA-4.1-Regel-Engine
berechnet diesen Zweig niemals neu. Ohne Regelpaket startet die Anwendung im
eingeschränkten Modus, in dem Import, Öffnen, Bearbeiten und atomisches
„Speichern unter“ weiterhin verfügbar sind. Ein Rückexport nach HLD ist nicht
vorgesehen.

QA-003 versioniert unter `crates/hld-import/tests/fixtures` sechs kleine,
vollständig synthetische HLD-Archive zusammen mit ihren lesbaren XML-Quellen
und einem SHA-256-Manifest. Der Korpus enthält bekannte DSA-4.1- und
Myranor-Formate, einen generisch erhaltenen unbekannten Bestand, ein teilweise
beschädigtes Mehrheldenarchiv und ein beschädigtes ZIP. Persönliche Archive und
die Beispiele der historischen Helden-Software sind keine Fixture-Quellen.

```powershell
pnpm hld:fixtures:check
pnpm hld:fixtures:generate
```

`hld:fixtures:check` rekonstruiert jedes Archiv bytegleich, prüft alle
Nutzdaten gegen die neutrale Werte-Allowlist und führt die Import- sowie
Speicherintegrationstests aus. `hld:fixtures:generate` wird nur nach einer
bewussten Änderung der lesbaren Quellen oder des Manifests ausgeführt. Neue
`.hld`-Dateien sind außerhalb dieses Verzeichnisses weiterhin durch
Repositoryschutz und `.gitignore` ausgeschlossen. Große Größen-, Mengen- und
XML-Grenzfälle entstehen ausschließlich im Arbeitsspeicher der Tests.

Migrierte Dateien und kanonisch neu berechnete Zustände werden als
`Ungespeichert` gekennzeichnet. Die ursprüngliche Datei ändert sich erst nach
bewusstem Speichern; ihre vorherigen Bytes landen dabei in der Sicherung. Vor
`Neu`, `Öffnen` oder dem Schließen schützt ein Dialog mit `Speichern`,
`Verwerfen` und `Abbrechen` ungespeicherte Änderungen. Persönliche
`*.held.json`-Dateien, Sicherungen und Temporärdateien bleiben durch `.gitignore`
außerhalb des Repositorys.

Bei `extern geändert` wurde eine geöffnete Datei nachträglich von einem anderen
Programm verändert. Verwende `Speichern unter`, um keine der beiden Fassungen zu
verlieren. Bei `Speicherziel geschützt` muss ein anderer Dateiname gewählt oder
die vorhandene fremde Datei außerhalb der Anwendung gesichert werden.

## Regel-Engine

`heldenprogramm-rule-engine` stellt mit `werte_heldenentwurf_aus` die reine
fachliche Auswertung bereit. Die Funktion verändert weder Heldenentwurf noch
Regelpaket, verwirft alte berechnete Werte und erzeugt einen kanonischen neuen
Entwurf mit GP-/AP-Buchungen, Berechnungen, Prüfergebnissen und abgeleitetem
Status. Widersprüchliche Regelversionen und intern inkonsistente Pakete sind
Systemfehler; unvollständige oder fachlich falsche Eingaben bleiben als
Prüfergebnisse im lesbaren Entwurf erhalten.

Vor der Auswertung prüft `pruefe_regeldaten` katalogübergreifende Invarianten,
unter anderem vollständige und überschneidungsfreie Würfeltabellen sowie
widerspruchsfreie Paketoperationen. Die Probleme besitzen stabile Codes,
JSON-Pfade, Quellen und deterministische deutsche Meldungen.

QA-001 führt die 172 benannten Fachfälle gegen das private, deterministisch
gebaute Regelpaket aus. Das Code-Repository bleibt davon unabhängig und prüft
Engine sowie Validator mit neutralen Paketen.

`gleiche_heldenentwurf_nach_aenderung_ab` ergänzt die Auswertung für Rücksprünge
im Erstellungsablauf. Die Funktion erhält den bearbeiteten Entwurf, das
unveränderliche Regelpaket und den geänderten Schritt. Weiterhin gültige
Folgeeingaben bleiben erhalten; strukturell verwaiste Varianten, Paketwahlen,
Kampfwerte und SL-Entscheidungen werden entfernt. Das Ergebnis enthält den neu
ausgewerteten Entwurf sowie einen geordneten Bericht. Jede Entfernung wird bis
zur nächsten Änderung zusätzlich mit `FOLGEENTSCHEIDUNG_VERWORFEN` als Hinweis
erklärt. Fachlich falsche, aber weiterhin zugeordnete Eingaben bleiben zur
Korrektur lesbar.

Der private Workflow `Quality / windows` läuft bei Änderungen an `main`, bei
Pull Requests aus demselben Repository und manuell. Er nutzt einen lokalen
Windows-Runner mit den Labels `self-hosted`, `Windows`, `X64`, `helden-windows`
und einem Zeitlimit von 90 Minuten. Der Runner verwendet einen eigenen Checkout
und persistente Build-Caches außerhalb der Entwicklungsverzeichnisse.
Einrichtung, Voraussetzungen, Start und Stopp stehen im
[Windows-Runner-Handbuch](docs/windows-runner.md).
Der Workflow liest ausschließlich dieses Code-Repository und lädt weder die
erzeugte EXE noch private Regeldaten als Artefakt hoch. Bei einem Fehler sollte
zuerst das im Workflow genannte Einzelgate lokal mit Node 24.22 und den
festgeschriebenen Lockfiles wiederholt werden.

## Repository-Grenzen

Dieses Repository enthält ausschließlich öffentlichkeitsfähigen Anwendungscode,
Verträge und Projektdokumentation. Die aus Publikationen abgeleiteten Regeldaten
liegen getrennt im privaten Schwester-Repository `..\regelwerk`. Regelwerks-PDFs,
historische Java-Projekte und persönliche Heldendateien gehören in keines der
beiden Repositories.

Es gibt derzeit bewusst keine öffentliche Lizenz oder Distribution. Eine
Community-Veröffentlichung bleibt bis zur Rechteprüfung gesperrt.

## Aktueller Funktionsumfang

Alpha.67 berücksichtigt fremde Repräsentationen bei den Startzaubern von
13 Magierausbildungen. Bei der Spruchwahl zeigt der Assistent Startwert,
Repräsentation, Hauszauberstatus und Lernspalte. Bei einem Wechsel von
einem älteren Paket die neuen Wahlen und eigene Steigerungen prüfen.

**Ysilia ab Alpha.68** ist mit Mittelländischer Landbevölkerung,
Mittelländischen Städten oder Bornland bis zur regelkonformen Heldendatei
geprüft. Im Schritt „Profession“ nach „Ysilia“ suchen und die Bannakademie
unter Standardmagier wählen. Drei Handwerke und zwei Sprüche festlegen,
Abschlussjahr und Spielbeginn angeben. Bei einem Abschluss 1020 BF ist die
Lage zum Fall der Akademie erforderlich. Zusätzliche gildenmagische Formeln
kosten Start-AP. Seltene Lehre erfordert eine Bestätigung der Spielleitung.
Im Druckabschnitt „Talente“ erscheinen Hauszauber und weitere aktive
Formeln mit Repräsentation, Probe, Lernspalte und Wert.

**Bannakademie Ysilia ab Alpha.77** ist als erstes Unterprofil der
Standardmagier einzeln freigegeben. Der [Leitfaden](docs/plans/historische-magierschulen.md)
zeigt die drei Kulturen, das Abschlussjahr, die Reiseausstattung und den
optionalen Kauf des Rituals Bannschwert mit 75 Start-AP oder 2 GP.

**Tuzak, einzeln freigegeben ab Alpha.78**, kostet 24 GP. Unter „Profession“ nach „Tuzak“
suchen und die Schule des Wandelbaren wählen. Geprüft sind Maraskan und
Mittelländische Städte. Abschlussjahr von 987 bis 1020 BF, Spielbeginn,
Haltung und Glaubensangaben eintragen. Im Schließungsjahr den Abschluss
vor der Besetzung am 1. Tsa bestätigen. Einen der zwei Schulnachteile und
drei verschiedene zulässige Tierarten wählen. Nur die erste Gestalt ist
Hauszauber. Im Schritt für Start-AP lassen sich die Gestalten getrennt
steigern. Der [Leitfaden](docs/plans/historische-magierschulen.md#tuzak-im-assistenten)
erläutert die verbotenen Arten und die Grenzen des persönlichen Unterrichts.

**Elburum, einzeln freigegeben ab Alpha.79**, kostet 30 GP. Im Schritt „Profession“ nach
„Elburum“ suchen und die Schule der Schmerzen auswählen. Geprüft sind
Mittelländer aus Mittelländischen Städten und Tulamiden aus Aranien
(Grundkultur). Wer zuvor Privatunterricht hatte, kann den Abschluss
während des Schulbetriebs angeben. Wer die Ausbildung nach der Flucht
beendete, gibt an, bei der Flucht schon fast fertig gewesen zu sein,
und nennt die mitgeflohene Lehrperson. 1028 BF den Abschluss zeitlich
zum Überfall einordnen. Danach die drei Fragen zur Eignung beantworten
und einen der beiden Wahlzauber festlegen. Der [Leitfaden](docs/plans/historische-magierschulen.md#elburum-im-assistenten)
erläutert die Zeitgrenzen, die freiwilligen Merkmale und die
Vereinbarung eines Stigmas mit der Spielleitung.

**Rashdul, historischer dämonischer Zweig, einzeln freigegeben ab Alpha.80** kostet 29 GP. Für eine historische Ausbildung
unter „Profession“ die Pentagramm-Akademie und den dämonischen Zweig
wählen. Geprüft sind Tulamiden aus Mhanadistan und den Tulamidischen
Stadtstaaten. Im Jahr 1021 BF muss der Abschluss vor dem Umsturz liegen.
Eine Domäne sowie Stein Wandle oder Totes Handle wählen. Der Spielbeginn
kann später liegen. Für die Spezialisierung Dämonologie lässt sich
Magiekunde im Schritt „Start-AP, Fertigkeiten, Zauber & Alter“ von 6 auf 7
steigern. Der Bann- und Schutzkreis gegen niedere Dämonen ist enthalten.
Der Kreis gegen gehörnte Dämonen kostet 19 AP, mit Gutem Gedächtnis
14 AP, alternativ 1 GP. Die [Anleitung](docs/plans/historische-magierschulen.md#rashdul-im-assistenten)
beschreibt die Ausbildungszeit und den Kauf.

**Rashdul, elementarer Zweig, einzeln freigegeben ab Alpha.81** kostet ebenfalls 29 GP. Für
einen Abschluss 1021 BF „Nach dem Umsturz“ wählen oder ein späteres
Abschlussjahr eintragen. Das Element der Merkmalskenntnis, die Wand als
Hauszauber und das Elementpaar für den Aura-Rabatt sind frei kombinierbar.
Zusatzzauber lassen sich unter „Profession“ aktivieren. Der Schritt
„Start-AP, Fertigkeiten, Zauber & Alter“ zeigt Lernspalten und Preise
und erlaubt auch die Rücknahme einzelner Steigerungen. Für einen früheren
elementaren Abschluss fehlt der Beleg für den damaligen Lehrplan.

Der freiwillige Nachteil **Astraler Block** gibt einem Magier 10 GP.
In Rashdul kostet Regeneration I oder II damit jeweils 75 AP oder 2 GP
statt 38 AP oder 1 GP, sofern keine weiteren Rabatte wirken. Der Block
schließt den Vorteil Astrale Regeneration und den Kauf einer
Elementarharmonisierten Aura aus. Die [Anleitung für den elementaren Zweig](docs/plans/historische-magierschulen.md#elementarer-zweig-nach-dem-umsturz)
erklärt die Wahl des Elementpaars und den Rabatt.

**Stubenhocker ab Alpha.76** ist frei wählbar und gehört in beiden
Puniner Zweigen zur Ausbildung. Der [Leitfaden](docs/plans/stubenhocker.md)
erklärt die Eigenschaftsgrenzen und die gemeinsame Auswahl der Körper-
und Kampftalente im Schritt **Start-AP, Fertigkeiten, Zauber & Alter**.

**Standardmagier ab Alpha.75** benötigt eine konkrete Ausbildung.
Der [Leitfaden](docs/plans/standardmagier.md) erklärt die Lernkosten,
die vier persönlichen Lehrmeister und die Wahl von Vor- und Nachteilen.
Der Einzelbeleg gilt für die gemeinsame Basis aller 55 Ausbildungswege.

**Drakonia, einzeln freigegeben ab Alpha.82**, bietet alle sechs Elemente für jeweils 31 GP.
Im Schritt **Profession** nach Drakonia suchen und genau einen Zweig
wählen. Unter **Ausbildung am Konzil** gelten üblicherweise fünf
zusätzliche Lehrjahre, mindestens drei. Eine vollständige Figur mit
0 GP Rest beschreibt die [Anleitung für Drakonia](docs/plans/drakonia.md).
In Alpha.74 kannst du die neun freiwilligen Merkmale der Schule wählen,
Sumpfstrudel aktivieren und im Feuerzweig Flammenschwert verbilligt erwerben.
Ein zweites Beispiel zeigt, wie die Ritualkenntnis den Kauf wirksam macht.
Im Erzzweig wählst du Steinmetz oder Hüttenkunde mit +2. Gesteinskunde +5
deckt die Voraussetzung für Steinmetz. Die [Talentprüfung](docs/adr/0068-talentvoraussetzungen.md)
berücksichtigt auch die Grundlagen aus anderen Paketen und den Start-AP.
Für Alpha.82 bleibt Regeldatenschema 50 gültig.

**[Punin ab Alpha.83](docs/plans/punin.md)** bietet die Invocatoren
(Punin I, 28 GP) und die Observatoren (Punin II, 30 GP). Wähle genau einen
Zweig. Beide kommen ohne Abschlussjahr aus. Der Leitfaden erklärt die
Merkmalskenntnisse, die zusätzlichen Lehrzauber und den vergünstigten
Ritualkauf. Die acht geprüften Abschlüsse verteilen sich auf Mittelländische
Städte, Almada, Horasreich und Tulamidische Stadtstaaten.

**[Perricum ab Alpha.84](docs/plans/perricum.md)** kostet 29 GP. Die
Schule prüft den Zwölfgötterglauben und schließt Totenangst aus. Du wählst
Blick aufs Wesen oder Sensibar und kannst dich zusätzlich den Noioniten
verpflichten. Der Assistent zeigt die Bedingungen für weitere Lehrzauber.

**[Khunchom ab Alpha.85](docs/plans/khunchom.md)** kostet 29 GP. Die
Drachenei-Akademie steht Figuren aus den Tulamidischen Stadtstaaten, aus
Mhanadistan und aus Aranien offen. Du wählst Wissen, Handwerk und einen
Zauber. Im Schritt für Start-AP kannst du fehlende Talentgrundlagen nachholen.

**[Sulman Al-Nassori ab Alpha.86](docs/plans/sulman.md)** ist eine eigene
Ausbildung für 29 GP. Der erste Jahrgang schließt 1029 BF ab. Neben einer
Fremdsprache und einem Zauber wählst du eine verbilligte Merkmalskenntnis.
Die Weihe der Schale und eine gebundene Alchimistenschale sind enthalten.

**[Halle der Antimagie zu Kuslik ab Alpha.87](docs/plans/kuslik-antimagie.md)** kostet
31 GP. Für die drei üblichen Kulturen Horasreich, Almada und Mittelländische
Städte sind beide Wahlzauber geprüft. Die Akademie verlangt das Bekenntnis
zu den Zwölfgöttern und schließt ungeeignete Vor- und Nachteile aus.

**[Halle der Metamorphosen zu Kuslik ab Alpha.88](docs/plans/kuslik-metamorphosen.md)**
kostet 23 GP. Die sechs Beispiele decken die drei üblichen Kulturen mit
und ohne Stubenhocker ab. Für Adlerschwinge wählst du eine Tierart.
Die Bibliothek der Hesinde-Kirche ermöglicht die Einsicht in weitere
Formeln. Im Assistenten stehen die tatsächlich gelehrten Zauber zur Wahl.

**[Halle der Macht zu Lowangen ab Alpha.89](docs/plans/lowangen-macht.md)**
kostet 29 GP. Neun Beispiele verbinden die drei üblichen Kulturen mit
den Schwerpunkten Isdira, Rogolan und Ologhaijan. Die Schule schließt
Ängste und Jähzorn aus. Ab Mag 5 ist der Unterricht regulär möglich.
Für Mag 3 und 4 sowie den seltenen gildenmagischen Bösen Blick
entscheidet die Spielleitung für jede Formel einzeln.

**[Akademie der Verformungen zu Lowangen ab Alpha.90](docs/plans/lowangen-verformungen.md)**
kostet 25 GP. Du wählst Form oder Eigenschaften und erhältst die andere
Merkmalskenntnis verbilligt. Lege für Adlerschwinge die Tierart fest.
Vier elfische Formeln sind regulär verfügbar. Der Assistent berücksichtigt
die Lernkosten auch beim Steigern und zeigt an, wann eine Lehrperson
oder eine Zustimmung der Spielleitung nötig ist.

**[Akademie des Magischen Wissens zu Methumis ab Alpha.91](docs/plans/methumis.md)**
kostet 24 GP. Wähle drei weitere Wissenstalente und je eine Formel aus
zwei Paaren. Als Horasier legst du fest, welche gleich teure Sonderfertigkeit
die frei werdende Verbilligung erhält. Ab dem Abschlussjahr 1033 BF kannst
du Xenographus mit Start-AP lernen.

**[Zauberschule des Kalifen zu Mherwed ab Alpha.92](docs/plans/mherwed.md)**
kostet 23 GP. Wähle im Kulturschritt den Rastullah-Glauben. Für den
Abschluss legst du ein Element und entweder Analys oder Gardianum fest.
Die Anleitung erklärt die Speisegebote und die vier zusätzlichen Lehrformeln.

**[Schule der variablen Form zu Mirham ab Alpha.93](docs/plans/mirham.md)**
kostet 24 GP. Südaventurien ist die übliche Kultur. Wähle je eine
Formel aus zwei Paaren. Die Anleitung erklärt, wann die Herkunft aus
Mirham Etikette erhöht und wie viel der schelmische Zagibu kostet.

**[Schule der Beherrschung zu Neersand ab Alpha.94](docs/plans/neersand.md)**
kostet 22 GP. Bornland und Mittelländische Städte sind üblich. Die
Anleitung erklärt die zusätzliche Fremdsprache, den Wechsel im elfischen
Unterricht und die Mehrkosten für Schadenszauber.

Die **[Halle des Lebens zu Norburg ab Alpha.95](docs/plans/norburg.md)**
kostet 23 GP. Die Anleitung erklärt die Aufnahme aus dem Bornland und
aus Svellttal und Nordlande, die zusätzliche Sprache und den Zugang zu
Adlerauge und Hexenspeichel.

Die **[Akademie von Licht und Dunkelheit zu Nostria ab Alpha.96](docs/plans/nostria.md)**
kostet 25 GP. Wähle den Empfänger der Verpflichtung, zwei verschiedene
Berufe, eine Fremdsprache und einen Zauber. Die Anleitung erläutert
auch Schulden bei SO 6, Meisterhandwerk und den Zusatzunterricht.

Die **[Halle des Windes zu Olport ab Alpha.97](docs/plans/olport.md)**
kostet 29 GP. Die Anleitung führt durch die drei Schulwahlen und
zeigt, wie du Runenkunde erwirbst, beide Fassungen des Mahlstroms
lernst und Gastunterricht aus Thorwal belegst.

Das **[Informations-Institut zu Rommilys ab Alpha.99](docs/plans/rommilys.md)**
kostet 29 GP. Die Anleitung erklärt die Aufnahme, die beiden möglichen
Verpflichtungen und die Wahl von Fremdsprache, Schrift und Zaubern.

Das **[Stoerrebrandt-Kolleg zu Riva ab Alpha.98](docs/plans/riva.md)**
bildet magische Berater für 23 GP und magische Leibwächter für 25 GP aus.
Die Anleitung zeigt die Sprach- und Zauberwahl beider Wege und erklärt
die zusätzlichen 10 Dukaten im Geldbeutel.

In **[Brabak ab Alpha.112](docs/plans/brabak.md)** kostet die Ausbildung
30 GP. Wähle einen Bannkreis, eine Merkmalskenntnis und drei Startzauber.
Verteile die Qualität der Wahren Namen und lege den Bonus von
Invocatio Integra fest. Die kurze Klinge gehört zur Startausrüstung.

In **[Bethana ab Alpha.111](docs/plans/bethana.md)** kostet die Ausbildung
27 GP. Wähle eine Waffe, Höllenpein oder Motoricus und den Rabatt für
Mercenario oder Unauer Schule. Die Gilde beim Abschluss richtet sich
nach dem Abschlussjahr und in zwei Jahren nach dem genauen Zeitpunkt.

In **[Belhanka ab Alpha.110](docs/plans/belhanka.md)** kostet die
Ausbildung 25 GP. Zur weiteren Fremdsprache gehört eine passende Schrift.
Mit Zustimmung der Spielleitung kannst du Telekinese für 100 Start-AP
durch Eigenschaften ersetzen.

Das **[Kampfseminar Andergast ab Alpha.109](docs/plans/andergast.md)**
kostet 28 GP. Die Anleitung zeigt, wie du die Ausbildung mit allen
drei üblichen Kulturen abschließt, wie du das Waldjahr belegst und
wann du die verbilligte Meisterparade einsetzen kannst.

An der **[Universität von Al’Anfa ab Alpha.108](docs/plans/alanfa.md)**
wählst du den Leibmagier-Zweig für 25 GP oder den Seekriegs-Zweig für
26 GP. Die Anleitung erklärt die Verpflichtungen, die Zauber beider
Zweige, die Kosten des Unterrichts aus Mirham und den Besonderen Besitz.

Der **[Schüler des Rafim Bey ab Alpha.107](docs/plans/rafim.md)**
kommt aus Mhanadistan oder den Tulamidischen Stadtstaaten. Die Anleitung
zeigt, wie die Aufnahme in den Familienkreis, die gekoppelten Zauber
und die Verpflichtung gegenüber dem Bey und der Familie funktionieren.

Der **[Schüler der Sevastana Gevendar ab Alpha.106](docs/plans/sevastana.md)**
wird in Port Corrad und an Bord eines Handelsschiffs ausgebildet. Die
Anleitung zeigt, wie du das erste Bordjahr für Meereskundig belegst und
wann du die Ausbildungsschulden ablösen musst.

Die **[Schülerin der Magistra Kiranya von Kutaki ab Alpha.105](docs/plans/kiranya.md)**
erlernt auf den Zyklopeninseln 19 Zauber. Die Anleitung erklärt die
beiden Sprachfolgen, den Zugang zum Landadel und die verbilligte
Bindung der Kugel.

Der **[Kreis der Einfühlung ab Alpha.104](docs/plans/einfuehlung.md)**
bildet in den nördlichen Salamandersteinen aus. Die Anleitung erklärt
den Zugang für Menschen und Halbelfen, die Handwerkswahl, beide
Lehrsprachen und den Unterricht bei Elfen, Druiden und Hexen.

Die **[Schule des Seienden Scheins zu Zorgan ab Alpha.103](docs/plans/zorgan.md)**
kostet 25 GP. Die Anleitung erklärt die beiden Lehrsprachen, die Wahl
zwischen Singen und Musizieren und den Zugang zu den seltenen Illusionen.

Die **[Anatomische Akademie zu Vinsalt ab Alpha.102](docs/plans/vinsalt.md)**
kostet 22 GP. Die Anleitung erklärt die Aufnahmebedingungen, die
Horasreich-Varianten und die Entscheidung über Transmutare.

Die **[Schule der Hellsicht zu Thorwal ab Alpha.101](docs/plans/thorwal.md)**
kostet 26 GP. Die Anleitung zeigt, wie du die zwei Fremdsprachen
auswählst, Unterricht bei Gästen bestätigst und die Bindung der Kugel
verbilligt erlernst.

Die **[Schule der Vierfachen Verwandlung zu Sinoda ab Alpha.100](docs/plans/sinoda.md)**
bildet ab 1022 BF für 27 GP aus. Die Anleitung erklärt die maraskanischen
Herkunftswege, die Tiergestalt und den Unterschied zwischen fester
und verbilligter Merkmalskenntnis.

Die [Anleitung zu früheren Magierschulen](docs/plans/historische-magierschulen.md)
beschreibt Zusatzunterricht und Grenzen.

Alpha.66 ergänzt die magischen Sonderfertigkeiten der Magier. Unter
„Profession“ erscheinen die enthaltenen Vergaben. Im elementaren Zweig von Rashdul ist für die
Elementarharmonisierte Aura ein Rabatt für genau ein Elementpaar zu wählen.
Unter „Vor-/Nachteile & Sonderfertigkeiten“ lassen sich die zugeordneten
Angebote mit GP oder Start-AP erwerben und wieder abwählen. Die Hinweise
erklären, welche Werte oder Lernbelege fehlen. Ruhende Käufe kosten bereits
Punkte und werden wirksam, sobald die Voraussetzungen erfüllt sind.
Beim Wechsel von einem früheren Paket die neuen Entscheidungen sowie
die Lernspalten und Preise prüfen.

Alpha.65 berechnet die Merkmalskenntnisse der 55 Magierausbildungen.
Im Schritt „Profession“ die angebotenen Kenntnisse und gegebenenfalls den
Rabatt auswählen. Die Paketwirkungen zeigen die enthaltenen Kenntnisse
und die angebotenen Preise. Im Schritt „Vor-/Nachteile & Sonderfertigkeiten“
kann eine verbilligte Kenntnis mit GP oder Start-AP erworben werden.
Ein ungenutzter Rabatt verändert die Lernspalten der Zauber nicht.
Beim Wechsel von einem früheren Regelpaket die neu hinzugekommenen
Wahlen und die Kosten vorhandener Zaubersteigerungen prüfen.

Alpha.64 berechnet die Lehrsprachen aus der wirksamen Klugheit und den
Sprachkenntnissen vor der Profession. In der Kultur die angebotenen
Sprachrollen jeweils verschieden belegen. Bei einer Ausbildung mit Wahl
genau eine Lehrsprache angeben und die Änderung übernehmen. Die
Paketwirkungen zeigen je Lehrsprache den bisherigen Wert, die Änderung
und den neuen Startwert. Beim Wechsel der Kultur oder Schule werden die
Werte neu berechnet. Ältere Alchimie-Entwürfe mit einer fälschlich
zugeordneten Ausbildung in Methumis erfordern eine erneute Auswahl des
Ausbildungswegs. Details stehen im [RKP-Plan](docs/plans/freie-rkp-auswahl.md).

Alpha.63 ergänzt im Schritt „Vor-/Nachteile & Sonderfertigkeiten“ die
Abschnitte „Weitere Vorteile“ und „Weitere Nachteile“. Hier können Punkte,
konkrete Angaben und Startzauber gewählt und wieder entfernt werden.
Nach der Übernahme erscheinen die berechneten GP und gegebenenfalls
die Felder für eine Entscheidung der Spielleitung. Eine geänderte Bedingung
erfordert eine neue Entscheidung. Automatische Paketvergaben bleiben getrennt.

Alpha.62 ergänzte den Standardmagier mit 62 Varianten.
Der Fachkern trägt feste und gültig gewählte Startzauber mit eigener
Repräsentation ein. Eine vollständige Freigabe der Akademien steht noch aus.
Der reguläre Stand alpha.60 umfasst die nachfolgend beschriebenen
Ausbauschritte sowie die Hirten- und Novadi-Profile, Beni Dervez, die zusätzliche
Ausbildung der Novadischen Sharisad und die Wüstenkrieger-/Achmad’Sunni-Regeln.
Für die sechs geprüften Wüstenkrieger-/Achmad’Sunni-Pfade sind Startalter,
Pflichtwahlen, Ausrüstung, Besonderer Besitz und Ersatzverbilligung bis zur
wieder geöffneten Heldendatei unter Alpha.48 abgenommen (2026-11-24). Dies ist keine
Vollständigkeitsfreigabe sämtlicher RKP-Pakete. Die historischen Paketnummern
unten bezeichnen jeweils den Zeitpunkt der Einführung; aktuelle Prüfstände
und verbleibende Regellücken stehen in [TODO.md](TODO.md).

Alpha.53 ergänzt außerdem den generischen Lebenszyklus merkmalgebundener
Gaben: Ihre Kenntnis wird aus dem aktuellen Vorteil neu abgeleitet. Entfällt
dieser, bleiben eigene Steigerungen als inaktive Eingaben ohne AP-Buchung
erhalten; mit Rückkehr des Vorteils werden sie erneut ausgewertet. Mehrere
Quellen derselben Gabe vervielfachen ihren Startwert nicht. Freie
Aktivierungsbuchungen sind unzulässig; das Maximum folgt der höchsten
Probeeigenschaft plus 3. Historische Gaben ohne Merkmalsbindung bleiben
erhalten. Der Wizard besitzt weiterhin keinen eigenen Gaben-Steigerungseditor.
Schema 28, Heldendatei 6, Paketformat 2 und Druckvertrag 1 bleiben unverändert.

DOC-004 ergänzt die Druckvorschau mit Abschnittsauswahl, Seitenansicht, Zoom,
PDF-Speicherung und Windows-Druck. Optionen gelten pro geöffnetem Helden nur
während der Sitzung. Änderungen sperren die Ausgabe bis zur Aktualisierung.
Die [Ausgabeprüfung](docs/qa/doc004-ausgabe.md) dokumentiert Nachweise und die
noch offene native Dialogabnahme. Tierbegleiter sind im
[M7-Folgeplan](docs/plans/tierbegleiter.md) verbindlich eingeplant.

Der Desktop-Workspace, der typisierte Heldenentwurf, das versionierte
Heldendateiformat, generierte TypeScript-Verträge und die reine Regel-Engine sind
vorhanden. Der bearbeitbare Wizard führt den Referenzhelden durch alle zwölf
Schritte, zeigt Neuberechnung und entfernte Folgeentscheidungen unmittelbar und
kann Entwürfe atomar speichern, öffnen und aus einer geprüften Sicherung retten.

Der begrenzte Fernhändler-/Kauffahrer-Teilauftrag **Neugier 5 oder Goldgier 5**
verwendet Schema 16 / alpha.15. Automatische und freiwillige Punkte werden getrennt
geführt; 5 automatisch plus 3 eigene Punkte ergeben 8 und nur 3 zusätzliche GP.
Wizard und Verlustabgleich sind in [ADR 0040](docs/adr/0040-quellgebundene-punktmerkmale.md)
beschrieben. `RKP-Nachteilswahl starten.bat` startet diesen Arbeitsstand;
der aktuelle Prüfstand steht in der TODO-Liste.

Der anschließende Teilauftrag **Fremdsprachen und Schriften** ergänzt Schema 17 /
alpha.16: vier verschiedene Fremdsprachen, eine ausdrücklich gewählte
Mutterschrift und eine passende Schrift. Rust prüft Zuordnungen, additive Boni,
Komplexitätsgrenzen und entfallene Entscheidungen; Kauffahrer erbt die Wahl.
[ADR 0041](docs/adr/0041-sprach-und-schriftgebundene-paketwahl.md) beschreibt
den neutralen Vertrag. `RKP-Sprachen und Schriften starten.bat` startet diesen
Arbeitsstand. Die allgemeine RKP-Freigabe bleibt offen.

Die **Grundausrüstung einschließlich Kauffahrer** verwendet Schema 18 und
das private Arbeitsregelpaket `0.2.0-alpha.17`. Der Wizard zeigt feste
Mengen, Mantelwahl und Waffenangebot nach Kampftalent. Eigene Käufe bleiben
beim Neubewerten erhalten. [ADR 0042](docs/adr/0042-grundausruestung-mit-mengen-und-wahlen.md)
beschreibt den neutralen Vertrag.

**Besonderer Besitz einschließlich Kauffahrer** ergänzt in Schema 19 /
alpha.18 eine gemeinsame Besitzwahl aus Basis und Variante. Der Vorteil
schaltet das Angebot im Schritt Ausrüstung frei. [ADR 0043](docs/adr/0043-besitzwahl-mit-vorteil.md)
beschreibt Datenbindung und Freigabe höherer Stufen.

**Merkmalshinweise für Fernhändler und Kauffahrer** schließen zehn
Quellenstellen in Schema 20 / alpha.19. Der Wizard zeigt beide Hinweiskategorien
und die freiwillige Begabung für Sprachen und Schriften. Die Rust-Auswertung
berechnet ihren GP-Preis und die günstigere AP-Spalte.

Das private Arbeitsregelpaket `0.2.0-alpha.34` schließt die offenen
Berufsregeln beider Peraine-Noviziate. Der Wizard zeigt enthaltene und
verbilligte Liturgien sowie automatische Berufs-Sonderfertigkeiten.
Beide Referenzpfade sind bis zur wieder geöffneten Heldendatei abgenommen.
