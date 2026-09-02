# ADR 0020: Private Windows-Auslieferung

**Status:** akzeptiert

## Kontext

Die Anwendung benötigt für den vollständigen DSA-4.1-Wizard das private
Regelpaket. Dieses darf weder in das Code-Repository noch in einen normalen oder
öffentlichkeitsfähigen Build gelangen. Für die private v0.1 werden zugleich
eine offline installierbare und eine portable Windows-Ausgabe benötigt. Ein
Codesignaturzertifikat steht nicht zur Verfügung.

## Entscheidung

Die App-Version lautet in Cargo, Tauri und allen pnpm-Paketen einheitlich
`0.1.0`. Ein automatisches Gate verhindert Versionsabweichungen. Das
Regelpaketformat bleibt v2 und das private Paket behält die unabhängige Version
`0.1.0-alpha.1`.

Der normale Produktionsbuild bleibt ungebündelt und datenfrei. Nur das leere
Cargo-Feature `private-release` aktiviert den Laufzeit-Fallback auf eine
Tauri-Ressource. `HELDENPROGRAMM_RULEPACK` bleibt vorrangig. Ist die Variable
gesetzt, wird ihr Wert geprüft und ein Fehler niemals still durch das
eingebettete Paket ersetzt.

Eine separate Tauri-Konfiguration erzeugt ausschließlich einen deutschen
NSIS-Installer im Modus `currentUser`. Die vollständige WebView2-Laufzeit wird
für eine Installation ohne Netzwerk eingebettet. MSI, Updater und Signierung
sind nicht konfiguriert. Dieselben geprüften Regelpaketbytes liegen als
Tauri-Ressource im Installer und neben der EXE im portablen ZIP.

Paketierung und Veröffentlichung gehören in das private Regelwerk-Repository.
Ein manueller Windows-Workflow prüft zuerst dessen private Sichtbarkeit, baut
gegen einen vollständigen festgeschriebenen Code-Commit und veröffentlicht vier
Artefakte in einem privaten GitHub-Release: Installer, portables ZIP,
Provenienzmanifest und SHA-256-Liste. Das Release entsteht zunächst als Entwurf
und wird erst nach erfolgreichem Upload veröffentlicht.

Das Manifest hält beide Commit-SHAs, Toolchains, Größen, Prüfsummen und den
unsignierten Status fest. Es dient der nachvollziehbaren Reproduktion aus
unveränderlichen Eingaben. Bytegleichheit von PE- und NSIS-Dateien wird wegen
Buildmetadaten dieser Formate nicht zugesichert.

## Folgen

- Der normale Checkout und `pnpm build:desktop` bleiben frei von privaten
  Regeldaten und Release-Staging.
- Installer und portable Ausgabe funktionieren ohne Umgebungsvariable und ohne
  Netzwerkzugriff auf WebView2.
- Windows kann wegen der fehlenden Authenticode-Signatur eine SmartScreen-Warnung
  anzeigen. Prüfsummen und Provenienz ermöglichen die manuelle Prüfung.
- Die Binärdateien dürfen ausschließlich im privaten Regelwerk-Repository
  bereitgestellt werden. Öffentliche Verteilung bleibt bis REL-002 gesperrt.
