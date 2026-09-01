# ADR 0019: Synthetischer und reproduzierbarer HLD-Fixture-Korpus

**Status:** akzeptiert

## Kontext

Der sichere HLD-Import benötigt dauerhaft reproduzierbare Beispiele für alte,
unbekannte und beschädigte Archive. Echte Bestände können Namen, Biografien,
Kontaktangaben oder andere persönliche Inhalte enthalten. Eine nachträgliche
Anonymisierung bliebe fehleranfällig und könnte unbeabsichtigt Quellwerte oder
Archivmetadaten erhalten.

## Entscheidung

QA-003 verwendet ausschließlich von Grund auf erstellte neutrale XML-Quellen.
Kleine Stored-ZIP-Archive, die Quellen und ein Manifest mit SHA-256-Werten und
erwarteten Importergebnissen werden gemeinsam versioniert. Feste ZIP-Zeitwerte,
ordinale Eintragsreihenfolge und fehlende Extra-Felder machen die Erzeugung
bytegleich reproduzierbar.

Das Fixture-Gate erzeugt die Archive temporär neu und vergleicht sie mit dem
versionierten Bestand. Sämtliche textuellen XML-Werte müssen numerisch oder in
einer kurzen neutralen Allowlist enthalten sein. Zusätzliche ZIP-Nutzdaten,
E-Mail-Adressen, absolute Benutzerpfade, UUIDs und Datumsangaben werden
abgelehnt. Persönliche Archive und die mit der historischen Anwendung
gelieferten Beispielhelden sind ausdrücklich keine Eingaben des Generators.

Große Archiv-, Entpack-, Knoten-, Attribut- und Textgrenzen werden zur
Testlaufzeit erzeugt. Dadurch werden alle stabilen Importfehler geprüft, ohne
große Binärdateien in Git abzulegen. Ein zentraler Fehlercode pro
`HldImportfehler` hält Analyse, Tauri-Schicht und Tests konsistent.

## Folgen

- Der eingecheckte Korpus enthält technische Formatstrukturen, aber keine
  persönlichen Helden, Regeltexte, Biografien oder realen Katalogwerte.
- Änderungen an Quellen oder Rezepten erfordern eine bewusste Neugenerierung
  und aktualisierte Prüfsummen.
- `.hld` bleibt global ignoriert und wird nur für den festgelegten
  Fixture-Unterbaum freigegeben.
- Reale lokale Archive bleiben auf eine manuelle, rein lesende Prüfung mit
  unverändertem SHA-256-Nachweis beschränkt.
