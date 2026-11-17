# Freie Auswahl von Rasse, Kultur und Profession

Stand: 2026-11-16; Umsetzung begonnen am 2026-10-21, vollständige Abnahme offen.

## Aktueller Abgleich

Der Handwerker-Referenzpfad Schreiner/Tischler ist einschließlich Pflichtwahlen,
Aufenthaltsbelegen, Talentkampfaufteilung, Abschluss, Speicherung/Wiederöffnung
und PDF-Ausgabe abgenommen. Die fünf weiter unten dokumentierten alpha.6-Fehler
sind historische Befunde und seit dieser Referenzabnahme behoben. Zur
Handwerkerabnahme bestanden beide Gesamtchecks und die private Konformität mit
244 Prüfungen. Die abgeschlossenen Folgeschritte für feste Paketbelege und quelllokale
Ersetzungen/Entfernungen sind unten gesondert beschrieben.

Das bedeutet noch keine vollständige freie RKP-Auswahl:

| Bereich            | Vorhanden                                                                                                                                                      | Noch offen                                                                                                                                                                                                           |
| ------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Quellen und Pakete | 33 Rassen-, 153 Kultur- und 538 Professionspakete; zusätzlich der technische Schreiner-Teilpfad                                                                | Vollständige Einzelprüfung aller Inhalte, Varianten und transitiven Referenzen. Das strenge Gate meldet 0 fehlende und 724 nicht vollständig freigegebene Quellpakete.                                               |
| Fachkern           | Allgemeine Paketauflösung, quelllokale SF-Änderungen und belegte Kontextauswahl sowie alternative SF-Angebote in Schema 14, Pflichtwahlen und Konfliktabgleich | Weitere Sonderwahlformen, noch nicht belegte Gelände-Kontexte und offene Wirkungen der vorhandenen Pakete.                                                                                                           |
| Oberfläche         | Suchlisten, Vorschau, revisionsgeprüfte Übernahme, Freigaben und Paketwechsel                                                                                  | Sämtliche tatsächlich erforderlichen Eingaben für jeden weiteren Paketpfad; feste Aufenthaltsbelege und bestätigte Verluste beim Quellenwechsel sind umgesetzt.                                                      |
| Abnahme            | Alle 539 technischen Professionspfade werden ausgewertet; vollständiger Handwerker-Datei-/PDF-/Windows-Rundlauf                                                | Vollständig gewählte Helden je eigenständig wählbarem Profil sowie negative Kombinationen und die erweiterte Windows-Matrix. Der alte Verweis auf sechs Gruppen benennt noch keine sechs konkret belegten Szenarien. |

Die 539 technischen Pfade umfassen die 538 Quellprofile und den zusätzlichen
Schreiner-Teilpfad. Eine erfolgreiche Auswertung ist keine Vollständigkeitsfreigabe
eines Helden mit allen notwendigen Entscheidungen.

## Begrenzter Novadi-Geländekundekontext, alpha.13

WdH3 S.54–55 gewährt beiden belegten Geschlechtskontexten automatisch
Wüstenkunde; die Oasenvarianten ändern diese SF nicht. Eine separate aufgelöste
Kulturregel bindet deshalb genau einen festen Platz an diese Kontexte.
Die bisherigen drei Vollprofilregeln bleiben ausstehend. Die Zuordnung eines
vollständigen historischen Profils unabhängig vom Geschlecht ist weiterhin offen.

Schema 14 reicht aus: zwölf Monate Aufenthalt, Unterbrechungsentscheidung und
Begründung werden über den bestehenden Wizard eingegeben, niemals angenommen.
Kontextverlust entfernt nur einen rein automatisch erzeugten Eintrag; ein eigener
Beleg bleibt als unwirksamer Konflikt erhalten. Bereichsgrenzen, Fremdherkunft,
Kostenstaffel, historische Quellversion und Dateiroundtrip sind in 20 privaten
Fällen registriert. Die Windows-Matrix ergänzt einen Novadi-/Oasen-Rundlauf.
Aktueller Abschluss- und Prüfstand: [TODO](../../TODO.md).

## Begrenztes Kommerzielles Interesse, alpha.14

WdH3 S.124–125 bindet die Fernhändlerwahl an 25 Talente: vier verschiedene
Talente mit +4/+2/+1/+1. Die ursprünglichen Boni Hauswirtschaft +2 sowie beim
Kauffahrer Fischen/Angeln +1 und Seefahrt +2 werden bei Überschneidung jeweils
vollständig auf genau ein anderes Listentalent übertragen. Hauptziele dürfen
zugleich Transferziele sein; mehrere Transfers dürfen dasselbe Ziel haben.
Ein gemeinsamer Ausgangssnapshot verhindert Kaskaden. Fremde Boni und eigene
Steigerungen werden nicht verschoben. Unvollständige Eingaben vergeben keine
Teilboni. Bestehende Paketwahl-IDs tragen die Entscheidung auch nach dem
Speichern; der Wizard meldet entfallene Transfers beim Varianten-/Hauptwechsel.

[ADR 0039](../adr/0039-talentwahl-und-quellbonus-umverteilung.md) beschreibt den
neutralen Schema-15-Vertrag. Quellen, 27 private Fachfälle und eine echte
Windows-Abnahme stehen im privaten Schwester-Repository. Historische
Schema-Snapshots und Novadi-/Fernhändler-Nachweise bleiben unverändert.
Nachfolgend wurde Neugier/Goldgier umgesetzt; Begabungsempfehlung, Sprache/Schrift, Ausrüstung und Besitz
sowie die allgemeine RKP-Freigabe bleiben offen. Prüfstand: [TODO](../../TODO.md).

## Abgeschlossene Quellenabgrenzung der Fernhändler-Restregeln

Die private Quellenmatrix `qa/fernhaendler-restregeln.md` / `.json` grenzt im
alpha.14-Stand alle 32 offenen Stellen von Fernhändler und Kauffahrer ab.
13 vollständige Originalseiten wurden visuell geprüft; Quellen, Datenstand und
Pfadzuordnung sind mit Hashes festgehalten. Begabung (Sprachen) ist lediglich
empfohlen. Die Kauffahrer-Schiffsbeteiligung gehört zur Besitzwahl und Meeresangst
zu den ungeeigneten Nachteilen; ihre noch offenen SF-Zuordnungen sind Transferfehler.

Die ausdrückliche automatische Wahl **Neugier 5 oder Goldgier 5** einschließlich
Kauffahrer ist in Schema 16 / alpha.15 implementiert. Die beiden neuen
Merkmaldefinitionen und die quellgebundene Punktevergabe unterscheiden
Paketanteile von freiwilligen Erhöhungen. Wizard, Verlustabgleich, Datei und
Druckprojektion verwenden dieselbe Rust-Auswertung; die 21 Fälle sind konkreten
Rust- und Windows-Tests zugeordnet. [ADR 0040](../adr/0040-quellgebundene-punktmerkmale.md)
erklärt den neutralen Vertrag; [TODO](../../TODO.md) nennt den aktuellen Prüfstand.

Als Nächstes folgen Sprache/Schrift, danach Grundausrüstung, Besonderer Besitz
und empfohlene/ungeeignete Merkmale als getrennte Aufträge. Die allgemeine
SE-Ersatzwahl und vollständige Freigabe der Profile bleiben offen.

## Abgeschlossener Folgeschritt: feste Paketbelege

Feste belegpflichtige Paket-Sonderfertigkeiten erhalten denselben ausdrücklichen
Nachweisweg wie wählbare Vergaben. Betroffen sind im aktuellen alpha.9-Paket 47
feste automatische Geländekunden in 44 Profilen. Die feste Ausprägung bleibt
vorgegeben; Aufenthaltsmonate und Angaben zu Unterbrechungen werden eingegeben,
geprüft und unter der jeweiligen Quellvergabe gespeichert. Es gibt keinen
automatischen Aufenthaltsbeleg. Ein Orts-/Variantenwechsel darf einen vorhandenen
Beleg nicht stillschweigend auf die neue Ausprägung übertragen.

Die gezielte Windows-Abnahme verwendet Thorwaler → Fjarninger mit unabhängigen
Eis-/Gebirgsbelegen. Andere offene Fjarninger-Inhalte bleiben als solche sichtbar;
dieser Teilauftrag erklärt keinen weiteren vollständigen Heldenpfad für abgenommen.
Schema 11, Heldendatei 6 und vorhandene Regelpakete reichen dafür aus.

Dieser Folgeschritt ist implementiert und gezielt abgenommen: 64 Engine-,
14 Wizard- und 57 Oberflächentests sowie vier neue private Fälle mit echten
Fjarninger-/Seefahrerprofilen bestehen. Der bestehende vollständige
Handwerker-Datei-/Lade-/Druckrundlauf bleibt stabil. Der neue Windows-Fall besteht
mit festen Eis-/Gebirgsfeldern, leeren Anfangsbelegen, 0/11/12 Monaten,
Unterbrechungsanerkennung und unverändertem Speichern/Wiederöffnen des partiellen
Entwurfs. Ein dabei gefundener Speicherfehler ist behoben: Unveränderte leere
Folgeformulare blockieren Dateiaktionen nicht; geänderte ungültige Eingaben
werden weiterhin geprüft.
Beide technischen Gesamtchecks bestehen einschließlich normalem Windows-Build;
Regelpaket und Dateiformate bleiben unverändert.

## Abgeschlossener Folgeschritt: quelllokale SF-Änderungen

Schema 12 ergänzt gezielte Ersetzung und Entfernung einer konkreten
Sonderfertigkeitsvergabe aus einem Vorfahren desselben Paketpfads. Das separate
Arbeitsregelpaket alpha.10 aktiviert die 18 quellengeprüften Basis-/Variantenpakete.
Andere Paketquellen und eigene Käufe bleiben erhalten. Konkurrierende Eingriffe
in dieselbe Quellvergabe blockieren die Auswahl; es entscheidet keine zufällige
Reihenfolge. Quellenbelegte Wahlmöglichkeiten bleiben ausdrücklich ungewählt.

Der Abgleich nennt entfallende unbezahlte Wahlen und Lernbelege vor der Übernahme.
Abbrechen erhält auch lokal geänderte Formulareingaben. Ein neuer Quellslot erhält
keinen alten Lernbeleg. Bezahlte alte Erwerbe bleiben als sichtbarer Konflikt mit
ihren ursprünglichen Nachweisen erhalten. Rückwechsel und Heldendatei-Rundlauf
werden für alle 18 Paketpfade geprüft; gleichnamige fremde Quellen und eigene
Erwerbe sind dabei ausdrücklich abgedeckt. [ADR 0035](../adr/0035-quelllokale-paket-sf-aenderungen.md)
beschreibt Modell und Grenzen.

Im Schema-12-Stand blieb die kontextabhängig passende Hirten-Geländeart offen.
Sein benannter offener Vergabeslot lässt sich beim Kleintierzüchter gezielt
entfernen, ohne eine beliebige Geländeart zu erfinden. Dieser Mechanikabschluss
ist keine Vollständigkeitsfreigabe der Hirtenprofession.

Gezielt bestehen 75 Engine-, 76 Regeldaten-, 15 Wizard- und 59
Oberflächenprüfungen sowie 21 neue private Fachfälle. Der neue Windows-Test
Andergast Basis → Gebirge → Küste → Basis besteht einschließlich
Verlustabbruch/-bestätigung, Erhalt eines lokal geänderten 18-Monats-Belegs,
vier gespeicherten Dateien und Wiederöffnung des Rückwechselstands. Alle
57 privaten PDF-Seiten sind geprüft: 50 pixelgleich, sieben ausschließlich
mit aktualisiertem Dokumentstand alpha.10. Die Fachwerte des Handwerkers
bleiben unverändert.

Beide technischen Gesamtchecks bestehen einschließlich des normalen
Windows-Builds. Der offizielle private Gesamtrunner besteht mit 269/269
Prüfungen ohne ignorierte Fälle, einschließlich aller 539 Professionspfade
und des vollständigen Handwerker-Abschluss-/Datei-/Lade-/Druckrundlaufs.
Der gesonderte Starter `RKP-Ersetzungen starten.bat` verwendet alpha.10;
der bisherige Handwerker-Starter bleibt bei alpha.9.

## Nächste gemeinsame Regellücke

Der begrenzte Hirten-Teilauftrag ist mit Schema 13 / alpha.11 umgesetzt:
quellengebundene Kontextangebote, getrennte Lernbelege, Rust-Auswertung,
Wizard sowie private Quellen-/Fallmatrix mit 16 Fachfällen. Auch eine einzelne
Kontextoption erfordert eine ausdrückliche Wahl. Nicht belegte Zuordnungen und
andere offene Hirtenregeln bleiben ungeklärt. [ADR 0037](../adr/0037-kontextgebundene-paket-sf-auswahl.md)
beschreibt den Vertrag; eine allgemeine Professionsfreigabe folgt daraus nicht.

Die begrenzte Fernhändler-Alternative Geländekunde/Ortskenntnis ist mit
Schema 14 / alpha.12 umgesetzt: genau ein Rabattplatz, getrennte Ausprägung,
Aufenthalts- oder zugelassene Reisebelege, Kauffahrer-Vererbung und eigene
Quellen-/Fallmatrix. Der folgende Teilauftrag Kommerzielles Interesse ist mit
Schema 15 / alpha.14 umgesetzt; weitere Fernhändlerregeln bleiben offen. [ADR 0038](../adr/0038-alternative-paket-sf-und-benannte-auspraegungen.md)
beschreibt den Vertrag. Der anschließende Novadi-Geländekunde-Kontext ist mit
alpha.13 umgesetzt; sein begrenzter Umfang ist oben beschrieben.
Weitere Hirtenkontexte bleiben separat abzugleichen. Beim Novadi fehlt weiterhin
die vollständige Formalisierung seines historischen Schema-7-Kulturprofils;
die allgemeine Auswertung freigegebener Kultur-Kontextregeln ist seit Schema 11 vorhanden.
Alte Kontextblöcke werden durch einen neuen Paketcontainer nicht aktiviert.
Die historischen Einzelberichte bleiben erhalten; aktuelle Fortschritte werden
ergänzt, statt frühere Prüfstände umzudeuten.

## Verbindlicher Umfang

Vollständiges WdH3-Angebot einschließlich Varianten, Pflichtprofilen, Paketwahlen,
Magie und Weihen. Freie Zusatzkäufe, AP-Steigerungen und weitere Professionen
folgen separat. Die Schritte Rasse, Kultur und Profession erhalten Suchlisten
mit Kategorien, Details, Quellen und Kosten. Passende sowie freigabepflichtige
Einträge erscheinen zuerst; „Alle anzeigen“ zeigt auch gesperrte Einträge mit
Gründen. Bestehende, inzwischen unpassende Auswahlen bleiben sichtbar.

Die Vorschau verändert den gespeicherten Entwurf nicht. Übernehmen prüft die
Sitzungsrevision und erklärt entfernte Folgeentscheidungen vor der Bestätigung.
Pflichtwahlen werden nicht vorentschieden. Neue Eigenschaftswerte beginnen bei
den benötigten Mindestwerten (Basis 8–14, Summe höchstens 100); vorhandene
Eingaben bleiben unverändert. Die Regelprüfung erfolgt nach Rasse und Kultur,
vor Professionsmodifikationen. Freigaben benötigen konkreten Anlass, Auswahl,
Begründung, Person und Zeitpunkt; Hausregeln sind ausgeschlossen.

## Umsetzung und Abnahme

- [ ] Unabhängiges Quelleninventar und vollständige private RKP-Regeldaten samt
      transitiven Referenzen; keine fehlenden WdH-Werte als vollständig ausgeben.
- [ ] Allgemeine Paketauflösung, Voraussetzungstypen, Pflichtwahlen, Kosten,
      Startwerte, Altersgruppen und Abgleich abhängiger Entscheidungen.
- [ ] Generierte Verträge, Rust-Vorschau, revisionsgeprüfte Übernahme und
      tastaturbedienbare Suchlisten mit Detailformularen.
- [ ] Anlassgebundene Freigaben und Migration; passende frühere Regelpakete
      öffnen, bewusster Paketwechsel mit Vergleich und Speicherung als Kopie.
- [ ] Vollständigkeits- und Kostenprüfungen, Auswahlpfad je eigenständig
      auswählbarem Eintrag, negative Kombinationsfälle und Migrationstests.
- [ ] Beide Gesamtchecks, private Fachprüfung und Windows-Abnahme einschließlich
      bisherigem Referenzhelden, Schließen und Eigenschaftsbedienung.

Die vorhandenen YAML-Daten umfassen alle bekannten Pakete, sind jedoch innerhalb
der Einträge noch unvollständig. Ein bloßes Auflisten vorhandener IDs erfüllt diesen
Plan nicht. Fehlende Daten und offene Abnahmen bleiben sichtbar dokumentiert.

## Historischer Implementierungsstand (2026-10-21)

- RKP-Listen mit Suche, Kategorien, Quellen, Kosten, Status und Detailformularen;
  Standardfilter und ausdrücklich einblendbare gesperrte Einträge.
- Paketwahlen und Punktbudgets ohne automatische Pflichtauswahl; eigenständig
  angebotene Professionsvarianten speichern ihren vollständigen Basispfad.
- Rust-Vorschau ohne Sitzungsänderung, Übernahme gegen die Sitzungsrevision,
  Bestätigung strukturell entfallender Folgeentscheidungen.
- Typisierte Professionsvoraussetzungen, Kulturzugangsbedingungen und explizite
  Ausschlüsse; spätere Eigenschafts- und SO-Anforderungen bleiben vorläufig offen.
- Basiswerte 8–14, Summe 100, Auswertung vor Professionsmodifikationen und Erhalt
  vorhandener Einzelwerte; Aussehenswürfe aus dem tatsächlich wirksamen Paket.
- Topologische Reihenfolge verschachtelter Professionsvarianten; Gesamtpreise
  ersetzen die Preise ihrer Vorfahren, Aufschläge und Null-GP-Wahlen bleiben erhalten.
- Anlassgebundene Freigaben, Migration auf Heldendateiformat 5 mit erneuter
  Bestätigung alter Freigaben; Öffnen mit dem exakt gebundenen älteren Regelpaket
  aus dem konfigurierten Paketverzeichnis.
- Ausdrücklicher Regelpaketwechsel mit Vergleich von Werten, Kosten, Prüfungen
  und entfallenden Eingaben. Übernahme prüft Sitzungsrevision und Paketfingerabdruck
  erneut und speichert ausschließlich eine neue Datei. Historische Freigaben
  bleiben im Protokoll und werden für das neue Paket deaktiviert.
- Zu einer eigenständig gewählten Variante gehörende Basisprofile werden in der
  Vorschau als gebunden angezeigt. Freie Pflichtwahlen bleiben ungewählt.
- Regeldatenschema 8 und generierte TypeScript-Verträge; Schema-7-Pakete bleiben
  lesbar und werden als unvollständiger Katalogausschnitt kenntlich gemacht.
- Privates, aus der Original-PDF gewonnenes Seiteninventar und ein gesondertes
  RKP-Vollständigkeitsgate, das fehlende oder ungeprüfte Pakete abweist.

## Noch nicht umgesetzt oder vollständig abgenommen

Das Spezifikationsinventar umfasst jetzt 33 Rassenpakete, 153 Kulturpakete und 538
Professionspakete. Alle 724 Einträge sind als Laufzeitdatensätze vorhanden;
kein Eintrag ist als vollständig geprüft freigegeben. Neben den zuletzt fehlenden
652 Paketen wurden elf weitere Einträge aus dem Quellenabgleich ergänzt.
Das extrahierte PDF-Seiteninventar ersetzt keinen unabhängigen Abgleich jedes
einzelnen Kastens und seiner eingebetteten Varianten.

Offen bleiben insbesondere die vollständige Formalisierung samt transitiven
WdH-Referenzen, alle Spezialisierungs- und Sonderwahlformen, die vollständige
Vererbung und Konfliktprüfung sämtlicher Profile, die Ablösung verbleibender
historischer Sonderfälle und die vollständige Darstellung aller Paketwirkungen.
Die bisherigen Referenzpfad-Änderungsbefehle bleiben für Regressionen verfügbar.

Offen sind Auswahlpfade für jeden Eintrag und die erweiterte Windows-Abnahme der
sechs geforderten Gruppen. Der Paketwechsel bietet geprüfte Pakete aus dem
eingerichteten Paketverzeichnis an; diese Dateien bleiben dort unverändert.
Start-BAT und privater Release bleiben beim bisherigen
Standardpaket; ein unvollständiger Datenbestand wird nicht zum vollständigen
WdH3-Standardpaket erklärt. CORE-005 bleibt daher `in-progress`.

## Historischer Prüfnachweis vor der Datenübertragung (2026-10-21)

- `pnpm check` im Code-Repository einschließlich Desktop-Build erfolgreich.
- `pnpm check` im Regelwerk-Repository erfolgreich; dies prüft weiterhin den
  bisherigen Datenumfang, nicht die noch fehlenden RKP-Pakete.
- `pnpm qa:conformance`: alle 172 bestehenden Fachfälle sowie die zusätzlichen
  Tier-, Projektions-, Magie-, Ritual- und Referenzheldenprüfungen erfolgreich.
- 43 Oberflächentests erfolgreich; gezielte Rust-Nachprüfung mit 17 Desktop-,
  36 Engine- und sieben Speichertests erfolgreich. Vier Wizardtests bestanden
  im Gesamtcheck. Clippy, TypeScript, Lint und
  Formatprüfung erfolgreich.
- Während einer laufenden Neuberechnung bleiben die Eingabefelder des gleichen
  Pakets eingeblendet. Ein Regressionstest prüft den Erhalt von Würfelwerten,
  DOM-Feldern und Fokus bei noch ausstehender Vorschauantwort.
- Die veränderte PDF-Hinweisseite wurde mit Poppler neu gerendert und visuell
  geprüft; sechs weitere Seiten sind pixelgleich zum vorhandenen Nachweis.
- Alle zehn Windows-Szenarien bestanden, einschließlich Vergleichsabbruch,
  Speicherabbruch, Speicherung als neue Datei und Wiederöffnung des ursprünglichen
  Pakets. Die ursprüngliche Heldendatei und das Paket blieben bytegleich erhalten.
  Referenzheld, Formularschutz, Dateikonflikt, Wiederherstellung, Darstellung,
  HLD-Import sowie beide PDF-Ausgabefälle bestanden ebenfalls.
- `rules:rkp:coverage` schlug zu diesem Zwischenstand mit 665 fehlenden und 48
  ungeprüften Einträgen fehl. Die Gesamt-RKP-Abnahme war damit nicht bestanden.

## Historischer Stand nach der Rassenübertragung, alpha.5 (2026-10-21)

Der private Arbeitsbestand enthält inzwischen alle 713 Quellpakete, darunter die
ursprünglich 665 fehlenden, mit Spezifikations- oder Indexbeleg, Prüfsumme, PDF-Seitenbelegen
und einzeln erfassten Feldern. Eindeutig lesbare Werte und einfache Talentwahlen
sind typisiert; nicht unterstützte Semantik bleibt vollständig als offener Text
erhalten. Eingebettete Varianten erben keine ungeprüften Elternabschnitte.

Im Laufzeitkatalog sind die 13 fehlenden Rassenpakete ergänzt. Alle 33 Rassen-IDs
sind vorhanden. Korrigiert wurden unter anderem GP-Preise,
Farbtabellen, Talentmodifikatoren, der Zholochai-Wurf
und die zugehörigen Farbintervalle sowie fehlende halbelfische Variantenwirkungen.
Nicht darstellbare Pflichtwahlen bleiben ausstehend und erhalten keine Vorauswahl.
Die Rassenseiten 25–38 wurden als gerenderte Originalseiten geprüft. Die
vollständige Rassenformalisation einschließlich abhängiger Merkmale, SF und
Kulturzugänge ist weiterhin offen.

Der private Bestandsbericht erfasst die ursprünglichen 48 Pakete mit gesichertem
Ausgangsbestand und aktuellen Einzelbefunden. Inhaltliche Befunde sind an den
geprüften YAML- und Spezifikationsstand gebunden; veränderte Daten erfordern
erneuten Abgleich. Der Bericht ersetzt noch keine vollständige
fachliche Einzelprüfung. Das Gate meldet 652 fehlende Laufzeitpakete und 61 ohne
Vollständigkeitsfreigabe. Der Datenstand baut als `0.2.0-alpha.5`; das bisherige
Standardpaket `0.2.0-alpha.4` bleibt erhalten. CORE-005 bleibt `in-progress`.

Der private Gesamtcheck und alle 189 Rust-Prüfungen sind bestanden, darunter
die 172 bisherigen Fachfälle und ein zusätzlicher Test aller 33 Rassenpreise
im Fachkern. Bestehende fachlich falsche Erwartungen sind im privaten Bericht
gesondert erfasst; bestandene Regressionstests sind keine vollständige Freigabe.
Sieben PDF-Profile wurden reproduzierbar erzeugt. Von 58 gerenderten Seiten
waren 51 pixelgleich; die sieben geänderten Seiten (sechs unterschiedliche
Inhalte) wurden visuell geprüft. Die DOC-002-Projektionsänderungen beschränken
sich auf Paketversion und Prüfsumme. Die Windows-Gesamtabnahme des vollständigen
RKP-Angebots bleibt offen.

## Kultur- und Professionsübertragung, alpha.6 (2026-10-21)

Alle 724 katalogisierten Pakete sind jetzt im privaten Laufzeitkatalog vorhanden:
33 Rassen-, 153 Kultur- und 538 Professionspakete. Die zuletzt fehlenden 652 Pakete
und elf zusätzlich im Original gefundene Einträge sind übertragen. Der gesicherte
Ausgangsbestand von 48 Paketen wurde erneut mit den Originalquellen abgeglichen.
Die privaten Einzelberichte dokumentieren bestätigte Werte, Korrekturen und
verbleibende Anforderungen; Daten, Spezifikationsabschnitte und Prüfberichte sind
über Prüfsummen gebunden.

Korrigiert wurden insbesondere Paketgrenzen, eigenständige und verschachtelte
Profile, Gesamtpreise und Aufschläge, geschlechtsabhängige Kulturpakete sowie
unbelegte automatische Talent-, Zauber- und Kulturkundevergaben. Nicht umgesetzte
Entscheidungen und Regelwirkungen bleiben sichtbar offen.

Alle 538 Professionspakete besitzen geprüfte azyklische Basispfade und werden im
Fachkern ausgewertet. Gezielte Kultur-/Professionskosten, sämtliche 33 Rassenpreise
und die Reihenfolge kombinierter halbelfischer Varianten sind geprüft. Diese
Prüfungen ersetzen keine vollständigen Auswahlpfade mit sämtlichen Pflichtwahlen.
Beide technischen Gesamtchecks sind bestanden, einschließlich Desktop-Build und
230 privater Node-Tests. Der Regelpaketbau ist bytegleich reproduzierbar.

Von 193 privaten Rust-Prüfungen bestehen 188. Fünf Abschluss-, Referenzhelden-
und Dokumentprüfungen bleiben offen:
Der bisherige Referenzheld erreicht mit den korrigierten Paketen den erwarteten
Abschlussstatus nicht, und die bisherige Druckprojektion passt nicht zum neuen
Datenstand. Diese Erwartungen werden nicht abgeschwächt; PDF-Nachweise werden
erst nach fachlicher Korrektur und Sichtprüfung ersetzt. Die erweiterte Windows-
Abnahme ist für diesen Kandidaten noch nicht erfolgt.

Das Vollständigkeitsgate meldet null fehlende Pakete und 724 Pakete ohne
Vollständigkeitsfreigabe. Offen bleiben die Formalisierung der dokumentierten
Regeln und Pflichtentscheidungen, die verbleibenden Referenzen und alle dafür
vorgesehenen Fach- und Windows-Abnahmen. Alpha.6 bleibt ein Prüfkandidat; BAT und
privater Release verwenden weiter alpha.4. `CORE-005` bleibt `in-progress`.
