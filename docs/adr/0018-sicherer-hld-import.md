# ADR 0018: Sicherer HLD-Import und eigenständiger Altbestand

**Status:** akzeptiert

## Kontext

Historische Archive der Helden-Software enthalten ZIP- und XML-Strukturen aus
mehreren Programmversionen und Regelsystemen. Eine erzwungene Abbildung auf den
DSA-4.1-Erstellungsentwurf würde unbekannte Werte verlieren oder durch eine
fachlich unpassende Regel-Engine verändern. Die Quellen enthalten außerdem
personenbezogene Daten und dürfen nicht in Git, Logs oder CI-Ausgaben gelangen.

## Entscheidung

Heldendateiformat v4 besitzt zwei strikt getrennte Inhaltszweige. Der bisherige
`heldenentwurf` bleibt an den vollständigen Regelpaketfingerabdruck gebunden.
`hld-altbestand` speichert dagegen unveränderliche Herkunft, einen sicheren
typisierten Baum des ursprünglichen `<held>`-Elements und einen dauerhaften
Importbericht ohne Regelpaketbindung.

Der Importkern arbeitet rein im Speicher. Er erlaubt nur Stored und Deflate,
prüft feste Größen-, Mengen-, Verhältnis- und XML-Strukturgrenzen und lehnt
unsichere Namen, Verschlüsselung, DTDs sowie unbekannte Entitäten ab. Analyse
und Import sind getrennt; Archiv- und Eintragsprüfsumme verhindern Änderungen
zwischen Vorschau und Übernahme. XML-Signaturen werden nicht ausgeführt oder
als Vertrauensnachweis behandelt.

Der Editor ändert ausschließlich eine Kopie des typisierten Baums.
Knoten- und Attributänderungen sind transaktional; Wurzel, Herkunft und
ursprünglicher Bericht bleiben unveränderlich. DSA 4.1, Myranor und unbekannte
Regelsysteme werden nicht automatisch konvertiert oder fachlich neu berechnet.
Der eingeschränkte Startmodus hält diese Funktionen ohne Regelpaket verfügbar.

## Folgen

- Alte und unbekannte Werte bleiben nachvollziehbar und editierbar.
- Atomare Speicherung, Sicherung und Konflikterkennung gelten unverändert für
  beide v4-Inhaltsarten.
- Ein HLD-Rückexport, Stapelimport und eine automatische Regelkonvertierung sind
  ausgeschlossen.
- Echte persönliche HLD-Dateien dürfen ausschließlich lokal zur manuellen,
  prüfsummengestützten Abnahme verwendet werden.
