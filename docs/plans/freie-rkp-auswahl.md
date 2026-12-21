# Freie Auswahl von Rasse, Kultur und Profession

Dokumentationsstand 2026-12-20 · Schema 78 / alpha.112. Umsetzung begonnen am
2026-10-21. Vollständige RKP-Abnahme offen.

## Aktueller Abgleich

Der aktuelle Arbeitsstand ist `0.2.0-alpha.112` mit Regeldatenschema 78.
Der Reader akzeptiert die Versionen 7 bis 78. Gladiatorenstil verbindet die
ausdrückliche Talentfestlegung Raufen/Ringen mit einem wirksamen AT-/PA-Stilbonus
für die erworbene, einsetzbare Kenntnis. Unauer Schule und Hammerfaust liefern
ihre festen Talentboni über denselben Berechnungsweg. Alpha.52 ergänzt
Bornländisch auf Ringen sowie Hruruzat und Mercenario auf Raufen mit jeweils
+1 AT und +1 PA. Damit sind die AT-/PA-Boni aller sechs waffenlosen Stile
im bestehenden WdH3-Profil erfasst. Alpha.53 ergänzt die Pflichtgrundlagen
der Dschungelstämme einschließlich Varianten und enger Professionswege.
Die bisherige Hruruzat-Drucklücke wird bei vollständigen Eingaben durch
formalisierte Daten geschlossen; fehlende Pflichtwahlen bleiben unbekannt.
Der kleine generische Gaben-Lebenszyklus benötigt keine Vertragsänderung.
Zur Alpha.53-Abnahme sind alle 49 privaten Fachfälle, vier Originalpaket-Gegentests und beide
Gesamtchecks bestanden. Die drei gezielten Windows-Fälle einschließlich
Dateirundlauf und PDF-Export sind abgenommen; drei Kampfansichten und alle
sechs PDF-Seiten wurden visuell geprüft. Alpha.54 bindet Hammerfaust einmal
als Kulturrabatt an Thorwal, einschließlich Binnenland. Alpha.55 ergänzt
die Pflichtgrundlagen, Professionszugänge und zwei ausdrücklich gewählte
Binnenland-Handwerke sowie Jähzorn 6 der Rasse Thorwaler. Bei vollständigen
Pflichtangaben erscheinen die Kampfendwerte auch im Druck. Fehlende Wahlen
bleiben unbekannt; weitere freiwillige Merkmalsdefinitionen bleiben offen.
Alpha.56 ergänzt die vier Hruruzat-Kulturangebote von Darna, Miniwatu,
Tocamuyac und den Verlorenen Stämmen samt Chirakah und Shokubunga. Die
Miniwatu-Pflichtgrundlagen werden in Alpha.57 durch enthaltene Merkmale,
Kulturkunde, Professionszugänge und die ausdrückliche Sprachwahl Garethi oder
Tulamidya +4 ergänzt. Damit liefert dieser Pfad bestimmte Hruruzat-Druckwerte
bei vollständigen Angaben. Alpha.58 ergänzt Tocamuyac samt Rassenvariante und
Fischergrundlagen. Schema 30 bindet Einzelbegabung, ersetzende Kulturzugänge
und automatische binäre Rassenmerkmale. Alpha.59 ergänzt die Darna-Pflichtgrundlagen und die paketgebundene
Viertelzauberer-Grundlage. Garethi oder Tulamidya +3 und Ackerbau oder
Steinschneider/Juwelier +2 werden ausdrücklich gewählt. Die enthaltenen
Punktnachteile, Kulturkunde und Berufszuordnungen sind gebunden. Bei vollständigen
Angaben erscheinen AsP und die erworbenen Hruruzat-Endwerte auch im Druck.
Schema 31 bindet die magische Grundlage und 45 mögliche Übernatürliche Begabungen,
ohne Zauber oder Zusatzvorteile automatisch zu vergeben. Alpha.60 ergänzt die Pflichtgrundlagen der Verlorenen Stämme, Chirakah und
Shokubunga bis zur Hruruzat-Druckausgabe. Freier Viertelzauberer-Erwerb, magische
Zusatzvorteile und vollständige schamanische Berufsregeln bleiben offen.
Die historische Fach- und Windows-Abnahme von Alpha.48
vom 2026-11-24 bestätigt alle sechs geprüften Wüstenkrieger-/Achmad’Sunni-Pfade
mit regelkonformem Abschluss, Speicherung und Wiederöffnung. Die beiden
Gesamtchecks und 618 privaten Rust-Konformitätsfälle sind für diesen
Abnahmestand dokumentiert. Spätere Konsolidierungsprüfungen stehen getrennt
in [TODO.md](../../TODO.md).

`RKP-Alpha112 starten.bat` öffnet gezielt diesen Arbeitsstand nach Programm-
und privatem Regelpaketbau. Dazu im Verzeichnis `regelwerk` den Befehl
`node scripts/build-rkp-abgleich.mjs` ausführen. Die früheren Stände bleiben
über `--alpha61`, `--alpha62`, `--alpha63`, `--alpha64`, `--alpha65`, `--alpha66`, `--alpha67`, `--alpha68`, `--alpha69`, `--alpha70`, `--alpha71`, `--alpha72`, `--alpha73`, `--alpha74`, `--alpha75`, `--alpha76`, `--alpha77`, `--alpha78`, `--alpha79`, `--alpha80`, `--alpha81`, `--alpha82`, `--alpha83`, `--alpha84`, `--alpha85`, `--alpha86`, `--alpha87`, `--alpha88`, `--alpha89`, `--alpha90`, `--alpha91`, `--alpha92`, `--alpha93` und `--alpha94` verfügbar. Der normale Starter bleibt bei alpha.4.
Die zusätzlichen Kampfoptionen und die vollständige Bindung der Stilvergaben
in allen RKP-Paketen sind weiterhin gesondert auszuwerten und abzunehmen. Weitere offene
Merkmalsdefinitionen und Pfadregeln bleiben in den privaten Abnahmematrizen
nachvollziehbar. Die folgenden Paketabschnitte dokumentieren die Einführung
der jeweiligen Funktionen und die damaligen Restgrenzen.

Der Handwerker-Referenzpfad Schreiner/Tischler ist einschließlich Pflichtwahlen,
Aufenthaltsbelegen, Talentkampfaufteilung, Abschluss, Speicherung/Wiederöffnung
und PDF-Ausgabe abgenommen. Die fünf weiter unten dokumentierten alpha.6-Fehler
sind historische Befunde und seit dieser Referenzabnahme behoben. Zur
Handwerkerabnahme bestanden beide Gesamtchecks und die private Konformität mit
244 Prüfungen. Die abgeschlossenen Folgeschritte für feste Paketbelege und quelllokale
Ersetzungen/Entfernungen sind unten gesondert beschrieben.

Das bedeutet noch keine vollständige freie RKP-Auswahl:

| Bereich            | Vorhanden                                                                                                                                                                                                                                                                                                         | Noch offen                                                                                                                                                                                                                            |
| ------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Quellen und Pakete | 33 Rassen-, 153 Kultur- und 538 Professionspakete; zusätzlich der technische Schreiner-Teilpfad                                                                                                                                                                                                                   | Vollständige Einzelprüfung aller Inhalte, Varianten und transitiven Referenzen. Das strenge Gate meldet 0 fehlende und 724 nicht vollständig freigegebene Quellpakete.                                                                |
| Fachkern           | Paketauflösung, quellgebundene SF und Punktmerkmale, Pflichtwahlen, Ausrüstung, Besitz, Merkmalshinweise, Alterswahl und Ersatzverbilligung mit exklusiver Variantenwahl sowie Stilboni, Kulturvarianten-Talentwahlen, Einzelbegabung und ersetzende Rassenvarianten sowie Viertelzauberer-Grundlage in Schema 31 | Weitere RKP-Stilvergaben und Kampfoptionen, weitere Sonderwahlformen, noch nicht belegte Gelände-Kontexte und offene Wirkungen der vorhandenen Pakete.                                                                                |
| Oberfläche         | Suchlisten, Vorschau, revisionsgeprüfte Übernahme, Freigaben und Paketwechsel                                                                                                                                                                                                                                     | Sämtliche tatsächlich erforderlichen Eingaben für jeden weiteren Paketpfad; feste Aufenthaltsbelege und bestätigte Verluste beim Quellenwechsel sind umgesetzt.                                                                       |
| Abnahme            | Technische Professionspfade sowie vollständige Referenzprüfungen für Handwerker, Fernhändler/Kauffahrer, beide Peraine-Noviziate und sechs Wüstenkrieger-/Achmad’Sunni-Pfade                                                                                                                                      | Vollständig gewählte Helden je eigenständig wählbarem Profil sowie negative Kombinationen und die erweiterte Windows-Matrix. Die sechs Wüstenkrieger-/Achmad’Sunni-Pfade ersetzen nicht die sechs geforderten übergreifenden Gruppen. |

Die historischen 539 technischen Pfade umfassten die 538 Quellprofile und den
zusätzlichen Schreiner-Teilpfad. Der Arbeitskatalog enthält inzwischen außerdem
den eigenständigen Stammeskrieger der Beni Dervez. Eine erfolgreiche Auswertung
ist keine Vollständigkeitsfreigabe eines Helden mit allen notwendigen Entscheidungen.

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
Nachfolgend wurden Neugier/Goldgier und Sprache/Schrift umgesetzt; Begabungsempfehlung, Ausrüstung und Besitz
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

Die allgemeine SE-Ersatzwahl und vollständige Freigabe der Profile bleiben
offen.

## Begrenzte Fremdsprachen- und Schriftwahl, alpha.16

Der Teilauftrag `fh-rest-02` ersetzt vier offene Fernhändler-Klauseln durch
eine typisierte Schema-17-Operation. Kauffahrer erbt die Basiswahl genau einmal.
Vier verschiedene Fremdsprachen erhalten zweimal +6 und zweimal +2; die
Muttersprache ist ausgeschlossen. Mutterschrift +6 und passende Schrift +4
werden ausdrücklich gewählt. Einzelsprachliche Quellenbindungen bestimmen die
Optionen; Schriftlosigkeit und ungeklärte Zuordnungen erzeugen keinen Ersatzbonus.
Dieselbe passende Schrift darf beide Boni erhalten. Kulturboni und eigene
Steigerungen bleiben erhalten; Überschreitungen der Komplexität sind Fehler.

Der Rust-Kern projiziert die Wizard-Optionen und vergibt den vollständigen
Bonusblock atomar. Änderungen an Kultur oder Sprachen melden entfallene
Entscheidungen vor der Übernahme. Die bestehende Heldendatei speichert alle
Wahlen ohne Formatmigration. Quellenmatrix und 32 Abnahmefälle stehen unter
`qa/fernhaendler-sprachen*` im privaten Regelwerk; Vertrag und Prüfstand in
[ADR 0041](../adr/0041-sprach-und-schriftgebundene-paketwahl.md) und
[TODO](../../TODO.md).

Allgemeine Sprachlernregeln und die vollständige RKP-Freigabe bleiben separat.

## Begrenzte Grundausrüstung, alpha.17

Der Teilauftrag `fh-rest-03` schließt 15 Fernhändler-/Kauffahrer-Pfade.
Schema 18 bindet den festen Bestand mit Mengen, eine Mantelwahl und die
vom Kampftalent abhängige Waffenwahl an die Basisprofession. Kauffahrer erbt
den Bestand einmal. Eigene Käufe und Startkapital sind getrennt vom
Paketbestand. Die bestehende Heldendatei 6 trägt die Wahl-IDs und den Bestand.
Wizard und Druck zeigen die zusammengefasste Papiermenge.

[ADR 0042](../adr/0042-grundausruestung-mit-mengen-und-wahlen.md) beschreibt
den Vertrag. Die private Quellen- und Fallmatrix steht unter
`qa/fernhaendler-ausruestung*`. Aktueller Prüfstand: [TODO](../../TODO.md).
Auf die Grundausrüstung folgte die Besitzwahl.

## Begrenzter Besonderer Besitz, alpha.18

`fh-rest-04` schließt zwei Fernhändler-/Kauffahrer-Pfade. Eine gemeinsame
Besitzwahl wird durch den Vorteil aktiviert und um die Kauffahrer-Option
erweitert. Die Freigabe höherer Stufen trägt die konkrete Wahl.
[ADR 0043](../adr/0043-besitzwahl-mit-vorteil.md) beschreibt den Vertrag.

## Begrenzte Merkmalshinweise, alpha.19

`fh-rest-05` macht die sechs Empfehlungen und die ungeeigneten Merkmale
für Fernhändler und Kauffahrer sichtbar. Der Kauffahrer ergänzt Meeresangst.
Die Begabung für Sprachen und Schriften wird freiwillig für 10 GP gewählt.
Sie verbilligt Aktivierung und Steigerung der betroffenen Fertigkeiten,
unter Beachtung ihrer Komplexität und der beteiligten Eigenschaften.
Die private Quellen- und Fallmatrix steht unter `qa/fernhaendler-merkmale*`.

## Referenzabnahme für Fernhändler und Kauffahrer

Beide Pfade sind mit demselben Schema-20-Paket über Mittelländer und
Mittelländische Landbevölkerung geprüft. Die Entscheidungen greifen bis zur
Abschlussprüfung und zum Dateirundlauf ineinander. Der Status beider
Entwürfe lautet `pruefbar`. Die verbleibenden 21 Abschlussmeldungen stammen
aus dem gemeinsamen Kulturpaket. Die acht beziehungsweise neun offenen
Hinweisreferenzen der Professionen wirken sich auf diesen Abschluss nicht
aus. Quelle, Lückenpfade und ausführbare Fälle stehen im privaten
`qa/fernhaendler-referenz.md`.

## Handwerkswahlen der Mittelländischen Landbevölkerung, alpha.20

Aus derselben Liste von 13 Handwerken werden zwei verschiedene gewählt.
Die Kultur gibt +2 und +1. Der Wizard zeigt beide Bonusstufen und sperrt
das gewählte Handwerk in der jeweils anderen Gruppe. Die Auswahl und
gleichzeitige Professionsboni sind in beiden Referenzpfaden geprüft.
Vierzehn offene Handwerksfragmente entfallen. Quellen- und Fallmatrix
stehen im privaten `qa/landbevoelkerung-handwerkswahlen.md`.

## Kulturkunde der Heimatregion, alpha.21

WdH3 Buchseiten 39, 41–42 und 276 binden die kostenlose Kulturkunde
an die Heimat. Die Regionalvarianten Weiden und Greifenfurt, Jilaskan
und borbaradianisch besetzte Gebiete legen sie fest. In den übrigen
Fällen gibt die Person ihre Heimatregion im Kulturschritt an. Die
verfügbare Kulturkunde wird in Rust vergeben. Quellen- und Fallmatrix
stehen im privaten `qa/landbevoelkerung-kulturkunde.md`.

## Reisende Professionen der Mittelländischen Landbevölkerung, alpha.22

WdH3 Buchseite 41 erlaubt die gemeinsame Gruppe der reisenden und
Wildnis-Professionen. Der Kulturdatensatz erfasst 18 Grundprofessionen.
Ihre 41 Varianten und Pflichtprofile erben den Zugang, einschließlich
Kauffahrer über Fernhändler. Die gemeinsame Rust-Auswertung zeigt ihn
im Wizard und weist bei einer Auswahl aus einer anderen Gruppe auf die
offene Formalisierung hin. Beide Referenzpfade sind nach den
Pflichtwahlen regelkonform.

Quellen- und Fallmatrix stehen im privaten `qa/landbevoelkerung-reisende.md`.

## Kriegerische Professionen der Mittelländischen Landbevölkerung, alpha.23

Die Klausel auf WdH3 Buchseite 41 bestätigt 16 kriegerische
Grundprofessionen. Ihre 55 Varianten und Pflichtprofile erben den
Zugang. Die drei benannten Ausnahmen sperren zwölf Grundprofessionen
und ihre 17 abgeleiteten Pfade. Dazu gehören Schaukämpfer über die
Gladiatorenbasis und Novadische Wüstenkrieger über den Abschnitt
Stammeskrieger. Der Wizard und die Prüfung gespeicherter Haupt- und
Zusatzprofessionen verwenden dieselbe Rust-Auswertung.

Quellen- und Fallmatrix stehen im privaten `qa/landbevoelkerung-kriegerisch.md`.

## Gesellschaftliche Professionen der Mittelländischen Landbevölkerung, alpha.24

Die Klausel auf WdH3 Buchseite 41 erfasst 18 Grundprofessionen und
ihre 34 Varianten und Pflichtprofile. Bettler, Einbrecher, Spitzel
und Taugenichts sind mit ihren abgeleiteten Pfaden ausgeschlossen.
Hofkünstler, Höfling, Schriftsteller und Privatlehrer setzen die
ausdrücklich gewählte Kulturangabe **Adelshof (Berufsumfeld)** voraus.
Sie kostet 0 GP. Die Rust-Auswertung prüft den Zugang auch bei
Zusatzprofessionen und nach dem Öffnen einer Heldendatei.

Quellen- und Fallmatrix stehen im privaten `qa/landbevoelkerung-gesellschaftlich.md`.

## Handwerkliche Professionen der Mittelländischen Landbevölkerung, alpha.25

Neun Grundprofessionen und ihre 37 abgeleiteten Pfade erhalten Zugang
nach WdH3 S. 41 und 144–154. Gelehrte, Edelhandwerker und ihre 18
abgeleiteten Profile sind ausgeschlossen. Domestik und seine sechs
Pflichtprofile verwenden dieselbe kostenfreie **Adelshof (Berufsumfeld)**-Angabe
wie die gesellschaftlichen Hofberufe. Die Rust-Wertung erfasst Haupt- und
Zusatzprofessionen. Nach Abwahl des Adelshofs bleibt der Berufsweg
ausgewählt und der Wizard meldet den Konflikt.

Quellen- und Fallmatrix stehen im privaten `qa/landbevoelkerung-handwerklich.md`.
Dort ist die Kataloglücke beim Mawdli und die für die Landbevölkerung
noch ausstehende Ausarbeitung des Schreinerprofils dokumentiert.

## Magische Professionen der Mittelländischen Landbevölkerung, alpha.26

Die sechs Gruppen aus WdH3 S. 41 entsprechen sieben Grundprofessionen
und 104 kulturell zugänglichen Varianten und Pflichtprofilen. Der
Konzilsdruide hat einen eigenen Basiseintrag. `druide-sumupriester`
ist am Druidenpfad als Ausschluss eingetragen. Zwölf weitere
Grundprofessionen des Magiekapitels und 31 abgeleitete Pfade sind
ausgeschlossen.

Quellen- und Fallmatrix stehen im privaten `qa/landbevoelkerung-magisch.md`.

## Priesterliche Professionen der Mittelländischen Landbevölkerung, alpha.27

WdH3 S. 41 erlaubt Geweihte des Zwölfgötterkults. 15 Grundprofessionen
und 31 abgeleitete Profile erfüllen die Klausel. Bannstrahler und
Golgariten benötigen das jeweilige geweihte Pflichtprofil. Für alle
135 Grundprofessionen gibt es damit eine kulturelle Zuordnung.

Rust prüft erfasste Bedingungen und Ausschlüsse für Breitgefächerte
Bildung und Veteran auch bei geschlossenen Gruppen. Ältere Pakete mit
lückenhaften Listen behalten ihre Behandlung unzugeordneter Zusatzpfade.
Die Wizard-Projektion meldet erfüllte Zugänge auch nach der letzten
Gruppenauflösung.

Quellen- und Fallmatrix stehen im privaten `qa/landbevoelkerung-priesterlich.md`.

## Referenzpfad Peraine mit ländlichem Noviziat, alpha.27

Mittelländische Landbevölkerung, Peraine, ländliches Noviziat und
Viehzucht sind bis zur Abschlussprüfung und zur wieder geöffneten
Heldendatei abgenommen. Der Entwurf hat bei 0 GP den Status
`pruefbar` mit 63 blockierenden Berufsmeldungen. Die falsche
Zuordnung von Therbûniten- und Ingerimm-Abschnitten betrifft auch
bereits berechnete Werte, darunter die Karmaenergie.

Die Befunde und Abnahmefälle stehen im privaten `qa/peraine-referenz.md`.

## Quellenkorrektur für Peraine mit ländlichem Noviziat, alpha.28

Die Basis und das ländliche Profil sind auf WdH3 S. 222 begrenzt. Die
Basis prüft CH 12, vergibt 24 KaP und MR +1 und verwendet SO 7–11.
Das Pflichtprofil vergibt die eigenen Talentboni und kostet 11 GP.
Die korrigierten Startwerte und 31 offene Berufsmeldungen sind in der
fortgeschriebenen Referenzabnahme festgehalten.

## Peraine-Weihe und automatische Merkmale, alpha.29

Die Grundprofession bindet die Katalogweihe Peraine mit Geweiht,
Moralkodex 6 und Verpflichtungen. Beide Noviziate erben die Vergabe.
Der Wizard zeigt die Einträge im Schritt für Vor- und Nachteile an.
Das Dateiformat 6 erhält die Professionswahl und die Merkmale. Die
Weiheanzeige wird aus der gespeicherten Auswahl erneut abgeleitet.
Die Quellen- und Fallmatrix steht in `regelwerk/qa/peraine-weihe.md`.

## Berufsgebundene Fremdsprache und Mutterschrift, alpha.30

Beide Peraine-Noviziate erben zwei eigene Wahlgruppen aus der Basis.
Rust ermittelt die regionalen Fremdsprachen aus dem belegten kulturellen
Kontext und die Schrift aus der kulturgebundenen Muttersprache. Der Wizard
nutzt dieselbe Optionsberechnung und speichert die Entscheidungen als
Paketwahlen im Format 6. Die Quellen- und Fallmatrix unter
`regelwerk/qa/peraine-sprachen.md` führt den belegten Referenzpfad und
offene Regionalbindungen auf.

## Peraine-Handwerkswahl, alpha.31

Die Peraine-Basis führt eine Pflichtwahl aus Fahrzeug Lenken,
Lederarbeiten, Schneidern und Töpfern. Der ausgewählte Fertigkeitswert
erhält +2. Beide Noviziate verwenden denselben Paketursprung. Im
ländlichen Profil wird weiterhin separat Viehzucht oder Winzer gewählt.
Die Quellen- und Fallmatrix steht in `regelwerk/qa/peraine-handwerk.md`.

## Zusätzliche Sprachboni des städtischen Noviziats, alpha.32

Die städtische Variante bietet eine zweite Fremdsprache +3 an, sobald
die erste Fremdsprache gültig gewählt ist. Der Mutterschriftbonus +2
gehört zur bereits gewählten Schrift. Die Heldendatei speichert nur
die zweite Sprache als neue Variantenwahl. Beim Profilwechsel bleiben
die Wahlen der Grundprofession erhalten. Die Quellen- und Fallmatrix
steht in `regelwerk/qa/peraine-stadtsprachen.md`.

## Peraine-Merkmalshinweise, alpha.33

Beide Noviziate zeigen die acht empfohlenen und zwölf ungeeigneten
Merkmale aus der Grundprofession. Vier Hinweise verweisen auf
Katalogeinträge. Die übrigen 16 erscheinen mit dem Quellenbeleg und
dem Vermerk, dass die Regeldaten fehlen. Die Quellen- und Fallmatrix
steht in `regelwerk/qa/peraine-merkmale.md`.

## Berufsregeln der Peraine-Noviziate, alpha.34

Karmalqueste, Liturgiekenntnis Peraine 7, Basisliturgien und
Verbilligungen, Grundausrüstung und die Wahl bei Besonderem Besitz
gelten für beide Pflichtprofile. Land und Stadt erhalten ihre
eigenen Liturgien. Stadt erhält zusätzlich eine Liturgieverbilligung
und die Sonderfertigkeit Kochen (Tränke). Alle sieben offenen
Berufsmeldungen im Land-Noviziat und alle neun im Stadt-Noviziat
sind formalisiert. Die Quellen- und Fallmatrix steht in
`regelwerk/qa/peraine-berufsabschluss.md`.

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

## Weitere RKP-Teilschritte bis alpha.58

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
Alpha.35 ergänzt den belegten Sumpfeinsatz des Wasserbüffelhirten als
ausdrücklich wählbaren Kontext für Sumpfkundig. Die Quellen- und Fallmatrix
steht in `regelwerk/qa/hirtenkontexte.md`. Alpha.36 ergänzt die enthaltene
Ortskenntnis für einen passenden Weidegrund nach Wahl einschließlich aller
sechs Hirtenvarianten. Der Wizard erfasst den Ortsnamen und seinen Lernbeleg.
Der Nachweis steht in `regelwerk/qa/hirten-ortskenntnis.md`. Alpha.37
formalisiert die Kleidung, freiwillige Fellweste und Waffenwahl im
Hirten-Grundbestand sowie die Besitzangebote aller Profile. Die Abnahme
steht in `regelwerk/qa/hirten-ausruestung.md`. Alpha.38 setzt die Novadi-Profile
aus WdH3 S. 54–55 und den frühen Achmad’Sunni-Pfad aus S. 120 um.
Die Quellen- und Fallmatrix in `regelwerk/qa/novadi-kulturprofile.md`
führt die Werte, die Professionsliste und die berufsspezifischen Restfälle auf.
Alpha.39 ergänzt den Stammeskrieger der Beni Dervez als eigenständigen
Beruf aus WdH3 S. 233. Die Matrix in `regelwerk/qa/beni-dervez.md` führt
die Kulturen, die ausdrückliche Bekenntniswahl und die Berufsregeln auf.
Alpha.40 setzt die zusätzliche Ausbildung zur Zaubertänzerin für das
Novadi-Pflichtprofil um. `regelwerk/qa/novadische-sharisad-zaubertaenzerin.md`
dokumentiert den Aufpreis, die zusätzlichen Voraussetzungen und die fünf
enthaltenen Tänze nach WdH3 S. 205.
Alpha.41 ergänzt die automatische Wahl Arroganz 5 oder Rachsucht 5 des
Novadischen Wüstenkriegers einschließlich Achmad’Sunni. Die Matrix in
`regelwerk/qa/wuestenkrieger-nachteilswahl.md` dokumentiert die eigene
Berufswahl und ihr Zusammenspiel mit der Novadi-Kultur.
Alpha.42 ergänzt Reiterkampf und Unauer Schule als enthaltene
Berufs-Sonderfertigkeiten sowie Berittener Schütze, Kampfreflexe und
Kriegsreiterei als verbilligte Angebote. Die Matrix in
`regelwerk/qa/wuestenkrieger-sonderfertigkeiten.md` führt die Vererbung
an Achmad’Sunni und die noch offene Ersatzwahl bei gleichzeitigem
Kulturrabatt auf.
Alpha.43 bindet die sechs festen Ausrüstungspositionen des
Wüstenkriegers und die Wahl zwischen Khunchomer und Säbel an das
Berufspaket. `regelwerk/qa/wuestenkrieger-grundausruestung.md`
dokumentiert den Rüstungstyp, die Vererbung und den Dateirundlauf.
Alpha.44 ergänzt das erfahrene Shadif-Pferd mit Sattel und Zaumzeug
als Besitzwahl mit Vorteil für Wüstenkrieger und Achmad’Sunni. Die
Matrix in `regelwerk/qa/wuestenkrieger-besonderer-besitz.md` hält die
Berufsbindung, die Stufenfreigabe und den Dateirundlauf fest.
Alpha.45 ergänzt die empfohlenen und ungeeigneten Merkmale des
Wüstenkriegers einschließlich Achmad’Sunni. Die Matrix in
`regelwerk/qa/wuestenkrieger-merkmalshinweise.md` führt die beiden
benannten Vorurteile und den Abgleich mit den Kulturhinweisen auf.
Alpha.46 überträgt den Berufsbonus +1 auf Fesseln/Entfesseln für
Wüstenkrieger und Achmad’Sunni. Der Professionsschritt zeigt die
Änderung der Talentstartwerte aus dem ausgewerteten Paket.
`regelwerk/qa/wuestenkrieger-fesseln-entfesseln.md` dokumentiert
Vererbung, Addition und Dateirundlauf.

Alpha.47 ergänzt mit Schema 25 die Altersgrundgruppe der Tulamiden:
15 + W3 oder frei gewähltes Grundalter ab 16 ohne feste Obergrenze.
Die sechs Wüstenkrieger-/Achmad’Sunni-Pfade werden mit Alter gespeichert
und wieder geöffnet; beide Frauenwerte-Pfade erreichen damit den
regelkonformen Abschluss. Quellen, Grenzen und Prüffälle stehen in
`regelwerk/qa/tulamiden-startalter.md`.

Alpha.48 ergänzt mit Schema 26 die ausdrückliche Ersatzwahl für die
Novadi-Kulturverbilligung der bereits im Beruf enthaltenen Unauer Schule.
Hammerfaust ist das erste geprüfte Ersatzziel. Die Wahl und ein späterer
Erwerb bleiben getrennte Entscheidungen. Damit schließen auch die vier
geprüften Pfade mit Männerwerten regelkonform ab. Die Abnahme vom
2026-11-24 einschließlich aller sechs Dateirundläufe steht in
`regelwerk/qa/wuestenkrieger-ersatzverbilligung.md`.

Alpha.49 ergänzt mit Schema 27 Gladiatorenstil als weiteres gleichpreisiges
Ziel. Der Nutzer legt Raufen oder Ringen ausdrücklich fest; der Rabatt gilt
nur für diese Ausprägung. Ein neues optionales Datenmerkmal bindet beide
Varianten an eine einzelne SF-Kenntnis. Unvollständige Wahlen bleiben offen,
Rücknahme und Quellenwechsel entziehen nur die nicht mehr belegte Vergünstigung.
Eigene Käufe und historische Alpha.48-Entscheidungen bleiben erhalten.
Vertrag und Abnahme stehen in ADR 0044 und `regelwerk/qa/gladiatorenstil.md`.
Alpha.50 ergänzt in Schema 28 die direkte AT-/PA-Wirkung des gewählten
Gladiatorenstils. Talentwert, Verteilungsanteile und Basiswerte bleiben dabei
unverändert. Wizard, erneute Auswertung und Druck verwenden dieselbe
Berechnung. Ungekaufte, ruhende oder unvollständig festgelegte Kenntnisse
erzeugen keinen Stilbonus. In Alpha.50 bleiben die übrigen Stile beschreibend.
Alpha.51 ergänzt im unveränderten Schema 28 die festen Stilboni von Unauer Schule
und Hammerfaust. Ihre Kombination mit Gladiatorenstil verwendet den vorhandenen
Deckel je Talent. Die Voraussetzungen folgen dem bestehenden WdH3-Regelprofil;
abweichende WdS-Angaben und weitere Kampfoptionen sind gesondert dokumentiert.
Alpha.52 ergänzt Bornländisch, Hruruzat und Mercenario als eigene
Regeldateneinträge mit festen AT-/PA-Stilboni. Der gemeinsame Berechnungsweg
und die Verträge bleiben unverändert. Die zusätzlichen Manöverwirkungen und
die vollständige Abnahme ihrer Kultur-/Professionsbindungen bleiben offen.
CORE-005 bleibt `in-progress`; die allgemeine RKP-Freigabe ist weiterhin offen.

### Dschungelstämme-Pflichtgrundlagen und Gaben, alpha.53

Die bisher offenen automatischen Kulturmerkmale, die Gabe, Kulturkunde und
Professionslisten sind im bestehenden Schema 28 gebunden. Die zehn
Professionszugänge erhalten ihre tatsächlich erlaubten Varianten und
Pflichtprofile. Bergstämme, Haipu und Tschopukikuha ändern ausschließlich die
belegten Kulturbeiträge und Talent-/Grundwertdeltas. Die Hitzeresistenz aus
Utulu-Rasse bleibt trotz entfallenen Kulturbeitrags erhalten. Empfehlungen
sind keine zusätzlichen Pflichtmerkmale, andere zugängliche Berufe bleiben
mit ihren eigenen offenen Regeln sichtbar.

Für merkmalgebundene Gaben baut der Fachkern Kenntnis und Startwert aus der
aktuellen Bindung neu auf. Eigene Steigerungen bleiben nach deren Verlust
als inaktive Eingaben ohne AP-Buchung erhalten und werden bei Rückkehr des
Vorteils erneut ausgewertet. Mehrere Quellen derselben Gabe geben nur einen
Startwert. Eine freie Aktivierungsbuchung ist unzulässig. Das Maximum folgt
der höchsten beteiligten Probeeigenschaft plus 3. Historische ungebundene
Gaben werden nicht nachträglich an einen Vorteil gebunden. Der Wizard hat
keinen eigenen Gaben-Steigerungseditor; aktive Gaben erscheinen bereits in
der Dokumentprojektion mit Wert, Probe und Spalte.

Alle 49 aktuellen privaten Fachfälle sind bestanden, darunter vier neue
Dschungelstämme-Fälle sowie die bestehenden 45 Stil-/SF-Fälle. Vier getrennte
Gegentests gegen die unveränderten Originalpakete Alpha.49/50/51/52 bestehen;
der originale Alpha.52-Held behält seine unbekannten Druckwerte. Der
vollständige Code-Gesamtcheck besteht mit 370 Rust- und 80 Oberflächentests,
550 Schemas, 1.076 gültigen und 1.653 ungültigen Prüfdokumenten sowie normalem
Windows-Produktionsbuild.

Der Regelwerk-Gesamtcheck besteht mit 407 Node-Tests, 39 Dokumenten und
629 Links, 2.525 YAML-Einträgen, 172 ursprünglichen Spezifikationsfällen
und zwei bytegleichen Paketbuilds. Die drei gezielten Windows-Fälle
`hruruzat`, `hruruzat-unvollstaendig` und `ringen-dreifach` bestehen
einschließlich Dateirundlauf und PDF-Export. Alle drei Kampfansichten und
sechs PDF-Seiten sind visuell geprüft; die positiven Druckwerte, die
Unvollständigkeitskontrolle und der Stilbonusdeckel stimmen. Der normale
Produktionsbuild ist nach dem E2E-Lauf wiederhergestellt und durch
`pnpm e2e:boundary:check` ohne WDIO-Instrumentierung bestätigt. Die zugehörige
Codebindung ist im privaten Nachweis und in dessen damaliger
`qa/upstream-code.json` festgehalten. Heldendatei 6,
Paketformat 2 und Druckvertrag 1 bleiben wie Schema 28 unverändert.

### Hammerfaust-Kulturrabatt für Thorwal, alpha.54

Die aufgelöste Referenz der Basiskultur gewährt genau ein verbilligtes Angebot;
Binnenland erbt es unverändert. Die bereits vorhandene Geländekunde-Ersetzung
betrifft nur ihre ausdrücklich benannte Vergabestelle. Der Kauf kostet mit
diesem Rabatt 75 AP beziehungsweise 2 GP. Er kann vor Erreichen von Raufen 7
getätigt werden, bleibt dann aber ohne wirksamen AT-/PA-Stilbonus.

Fachkern und Oberfläche benötigen keine Erweiterung. Preis, Einsetzbarkeit,
Kulturwechsel, Dateirundlauf und historische Paketbindung sind gegen die
echten Pakete geprüft. Eine vollständige Thorwal-Freigabe oder bestimmte
Druckendwerte folgen daraus wegen der übrigen offenen Kulturregeln nicht.
Der private Nachweis steht in `regelwerk/qa/thorwal-hammerfaust.md`;
der aktuelle Prüfstatus in [TODO.md](../../TODO.md).

### Thorwal-Pflichtgrundlagen und Binnenland-Talentwahl, alpha.55

WdH3 S.26, 39, 58–59 und 276 belegen Aberglaube 5, die eigene Kulturkunde,
die bedingten Professionszugänge, Binnenlands zwei verschiedene Handwerke
mit jeweils +1 und den enthaltenen Jähzorn 6 der Rasse Thorwaler. Bestehende
Variantenänderungen, Geländekunde-Ersetzung und ausdrücklicher Hammerfaust-
Erwerb bleiben erhalten. Die neun Handwerksoptionen werden nicht vorgewählt.

Schema 29 ergänzt dafür `Kulturvariante.wahlgruppen` mit eigenem Ursprung.
Fachkern, Wizard und Abgleich verwenden die vorhandene Talentwahlauswertung;
bei Variantenverlust entfällt der Beitrag samt Folgeentscheidung. Historische
Pakete behalten ihre Werte bis zum ausdrücklichen Wechsel. Der Reader liest
Schema 7–29; Heldendatei 6, Paketformat 2 und Druckvertrag 1 bleiben erhalten.

Die Drucklücke wird durch formalisierte Pflichtregeln geschlossen. Fehlende,
doppelte oder ungültige Handwerkswahlen liefern keine Teilboni und sperren
weiterhin bestimmte Druckendwerte. Der private Nachweis steht in
`regelwerk/qa/thorwal-grundlagen.md`; aktuelle Prüfungen in [TODO.md](../../TODO.md).
Dies ist keine Abnahme aller zwölf Erstellungsschritte jedes Thorwal-Profils
oder eine Vollfreigabe der noch offenen RKP-Pakete.

### Hruruzat-Kulturzuordnungen, alpha.56

WdH3 S.63 und 66 belegen ein verbilligtes Hruruzat-Angebot für Darna,
Miniwatu, Tocamuyac und die Verlorenen Stämme. Chirakah und Shokubunga
ändern dieses Angebot nicht. Die drei fehlerhaft unter automatischen SF
importierten offenen Plätze werden berichtigt. Bestehende Werte und
übrige offene Regeln bleiben erhalten.

Die vorhandene Preislogik berechnet 100 AP / 2 GP beziehungsweise mit
Schlangenmensch 50 AP / 1 GP. Erwerb und Anwendung bleiben getrennt;
Raufen 10 und Ringen 7 sind für den Raufen-Bonus +1 AT / +1 PA nötig.
Kulturwechsel und ausdrücklicher Paketwechsel bewahren den eigenen Erwerb.
Die Abnahme umfasst alle sechs Kulturpfade, beide Währungen und getrennte
Voraussetzungsgrenzen, Wizard und Dateirundlauf. Der private Nachweis steht
in `regelwerk/qa/hruruzat-kulturen.md`. Die übrigen Pflichtgrundlagen und
vollständigen Referenzhelden bleiben offen. Es gibt keine Schemaänderung.

### Miniwatu-Pflichtgrundlagen, alpha.57

WdH3 S.66 bindet Entfernungssinn, Hitzeresistenz, Aberglaube 5, Eitelkeit 5,
Neugier 5, Kulturkunde (Waldmenschen), elf Professionszugänge und genau eine
Sprachwahl Garethi (südlicher Dialekt) oder Tulamidya +4. Empfohlene und
ungeeignete Merkmale werden getrennt; freiwillige Kataloglücken bleiben offen.
Die vorhandenen Talentwerte und die Wahl der Fernkampfwaffe bleiben erhalten.

Hruruzat erfordert weiterhin einen eigenen Kauf und Raufen 10/Ringen 7 für
den Raufen-Bonus. Der Miniwatu-Druckpfad liefert bei vollständigen Pflichtangaben
bestimmte Endwerte; fehlende oder ungültige Wahlen bleiben unbekannt.
Entfernungssinn ist enthalten und als Probenhilfe beschrieben; eine automatische
Auswertung seiner situativen Proben gehört zu einem späteren Auftrag.
Der private Nachweis steht in `regelwerk/qa/miniwatu-grundlagen.md`.
Schema 29 und die Dateiformate bleiben unverändert. Als nächster begrenzter
Kulturpfad folgt Tocamuyac; Darna und Verlorene Stämme bleiben ebenfalls offen.

### Tocamuyac und Fischer, alpha.58

Die Kultur vergibt ihre enthaltenen Merkmale, Schwimmen +5 plus einen separaten
Begabungspunkt, Kulturkunde, Seefischerei und sechs Professionszugänge. Genau
Garethi oder Tulamidya +5 bleibt ausdrücklich zu wählen. Die Rassenvariante
ersetzt die Kulturzugänge und vergibt Kleinwüchsig. Der Fischer ergänzt die
zweite, verschiedene Nahkampfwahl +1, Kampf im Wasser, benannte Ortskenntnis
mit Lernbeleg, Startausrüstung und zwei Ausrüstungswahlen. Ein Boot setzt
weiterhin eigenen Besonderen Besitz voraus.

Schema 30 ergänzt die generische Einzelbegabung, ersetzende Kulturzugänge und
binäre automatische Rassenmerkmale. Vollständige Pflichtangaben liefern bestimmte
Hruruzat-Druckwerte; ohne Sprachwahl bleiben sie unbekannt. Der private Nachweis
steht in `regelwerk/qa/tocamuyac-grundlagen.md`. Vallusa benötigt weiterhin einen
regionalen Zugangsnachweis; Fischer-Untervarianten und situative Kampfregeln
sind nicht allgemein freigegeben. Darna ist der nächste begrenzte Kulturpfad.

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
Der normale Starter bleibt beim bisherigen Standardpaket alpha.4;
`RKP-Alpha112 starten.bat` wählt das Arbeitsregelpaket alpha.112 ausdrücklich.
Das historische private Release bleibt unverändert. Ein unvollständiger
Datenbestand wird nicht zum vollständigen WdH3-Standardpaket erklärt.
CORE-005 bleibt daher `in-progress`.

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

### Darna und Viertelzauberer-Grundlage, alpha.59

Alpha.59 ergänzt die Darna-Pflichtgrundlagen und die paketgebundene
Viertelzauberer-Grundlage. Garethi oder Tulamidya +3 und Ackerbau oder
Steinschneider/Juwelier +2 werden ausdrücklich gewählt. Die enthaltenen
Punktnachteile, Kulturkunde und Berufszuordnungen sind gebunden. Bei vollständigen
Angaben erscheinen AsP und die erworbenen Hruruzat-Endwerte auch im Druck.
Schema 31 bindet die magische Grundlage und 45 mögliche Übernatürliche Begabungen,
ohne Zauber oder Zusatzvorteile automatisch zu vergeben. Alpha.60 ergänzt die Pflichtgrundlagen der Verlorenen Stämme, Chirakah und
Shokubunga bis zur Hruruzat-Druckausgabe. Freier Viertelzauberer-Erwerb, magische
Zusatzvorteile und vollständige schamanische Berufsregeln bleiben offen.

Der Darna-Hirte dient als begrenzter Referenzfall. Quellen und Abnahme stehen
in `regelwerk/qa/darna-grundlagen.md`; der generische Vertrag in ADR 0048.
Die bekannte bzw. unentdeckte freie Begabung und die automatische Prüfung aller
Metallberufs-/Weiheverbote gehören zum weiteren Magieausbau.

## 2026-12-07 – Verlorene Stämme einschließlich Chirakah und Shokubunga

Alpha.60 ergänzt die Pflichtgrundlagen aller drei Kulturpfade. Gefahreninstinkt,
enthaltene Nachteile, Kulturkunde, Gelände- und Berufszuordnungen sind formalisiert.
Chirakah ersetzt die geerbte Waffenwahl, erhält eine ausdrückliche Handwerkswahl
und die belegten additiven Talent-/MR-Änderungen. Shokubunga nimmt die automatische
Kulturvergabe eines Vorteils aus; unabhängig erworbene Merkmale bleiben erhalten.

Schema 32 / Reader 7–32 ergänzt allgemeine Kulturwahl-Ersetzungen (ADR 0049).
Berechnung, Wizard und Auswahlabgleich verwenden dasselbe Angebot. Bestehende
Wahl-IDs und Ursprünge bleiben erhalten. Heldendatei 6 und Paketformat 2 bleiben
unverändert; Originalpakete und ältere Schema-Snapshots werden erhalten.

Die privaten Referenzentwürfe liefern bei vollständigen Pflichtangaben bestimmte
Hruruzat-Druckwerte. Fehlende oder ungültige Wahlen bleiben unbestimmt. Quellen,
Gegenprüfungen, Speicher- und Windows-/PDF-Abnahme dokumentiert das Schwesterrepo
in `qa/verlorene-staemme-grundlagen.md`. Die vollständige Freigabe sämtlicher
RKP-Pakete, freiwillige Merkmale und freie Kulturkunde-Erwerbsregeln bleiben offen.

Sieben private Fachfälle, 175 neutrale Fachkern- und 27 Wizard-Tests sowie alle
vier Windows-Fälle bestehen. Zwölf PDF-Seiten und vier Kampfansichten sind visuell
geprüft. Historische Verträge und die bisherigen Kulturpfade sind gegengeprüft;
der normale Desktop-Build ist wiederhergestellt. Beide Gesamtprüfumfänge bestehen
mit den im privaten Abnahmebericht dokumentierten Korrekturen und Fortsetzungen.

### Magierausbildung und Übernahme der Startzauber, Alpha.62

Der Abgleich erfasst die gemeinsame Profession, 44 direkte Ausbildungen und
18 nachgeordnete Zweige. Die 55 Endpfade werden separat von den Zwischenstufen
geprüft. Akademien und Privatlehrer unterscheiden sich bei Ausbildung und
Meditation. Voraussetzungen, Merkmale, Ausrüstung und Sonderfertigkeiten
werden entlang des gewählten Pfades ausgewertet.

Enthält ein Magiepaket ab Schema 32 eine ausdrückliche eigene Repräsentation
und Startwerte, übernimmt der Fachkern die fest vorgegebenen und gültig
gewählten Formeln. Eine Hauszaubermarkierung verschiebt die Steigerungsspalte
einmal. Die Markierung verdoppelt den Startwert nicht. Reine Lehrangebote
und offene fremde Repräsentationen führen zu keiner automatischen Vergabe.
Bereits vorhandene eigene Steigerungen bleiben bei Neuberechnung erhalten.
Es gilt weiterhin Heldendatei 6 mit Regelpaketformat 2.

Für 37 der 55 Ausbildungswege sind die Startzauber samt Komplexität aller
Optionen belegt. Bei 14 Wegen fehlen einzelne Vergaben, bei sieben die
Komplexität mindestens einer Formel. Drei Wege sind von beidem betroffen.
Bei fehlender Komplexität weist der Fachkern auf die betroffene Formel hin
und setzt keine geschätzte Steigerungsspalte ein.

Im privaten Regelwerk dokumentiert `qa/magier-abgleich.md` die Einzelfälle.
Damals offen waren unter anderem die Ermittlung der Lehrsprache, spezialisierte
Merkmalskenntnisse, einzelne Fremdrepräsentationen und die Abschlussprüfung
ganzer Helden. Der bisherige Abgleich bleibt als Alpha.61 reproduzierbar.

### Freie Merkmale des Magiergrundprofils, Alpha.63

Der Assistent übermittelt im bestehenden Schritt optional `freie_merkmale`.
Nur bearbeitete Einträge gehen an den Fachkern. Ein fehlender Schlüssel
bewahrt die Wahl, ein expliziter Nullwert entfernt den freien Anteil.
Automatische Vergaben werden dabei erhalten. Bei einem Paketwechsel
bleiben inzwischen unzulässige Thesen sichtbar und können entfernt werden.

Die zwölf bearbeitbaren Merkmale verwenden die vorhandenen Typen für
Wahrheitswerte, Punkte und Spezialisierungen. Die dreizehnte Definition
ist ausschließlich paketgebunden. Aussagen zur Eignung eines Merkmals
erteilen keine Ausnahme. Vor einer GP-Buchung prüft der Fachkern Form,
Voraussetzungen, Doppelungen und Ausschlüsse. Freigabepflichtige Eingaben
nutzen die bestehende Entscheidung mit Anlass und Quellenbezug.
Paketformat 2, Schema 32 und Heldendatei 6 bleiben bestehen.

Im Grundprofil sind bei den 137 verknüpften Katalogeinträgen keine
offen markierten Abhängigkeiten mehr nachgewiesen. Das gilt für die
Erstellung mit dem geprüften Paket. Der Nachweis eines vollständigen
Ausbildungswegs sowie Lehrsprachen und Merkmalskenntnisse standen damals aus.
Die private Dokumentation steht in `qa/magiermerkmale.md`.

### Sprachrollen in Kultur und Profession, Alpha.64

[ADR 0050](../adr/0050-sprachprofile-und-lehrsprachen.md) beschreibt den
Vertrag in Schema 33. Der Assistent verwendet die vorhandenen Paketwahlen.
Der Fachkern berechnet die Kulturwerte erst mit den wirksamen Eigenschaften.
Ein Sprachprofil der Variante kann das Grundprofil ersetzen. Ersetzte Boni
und Wahlen sind dann unwirksam. Unvollständige oder doppelte Rollen und
widersprüchliche Varianten verhindern eine Teilvergabe aus diesem Profil.

Für Lehrsprachen gilt der Paketwert vor der Profession. Eigene Steigerungen,
gespeicherte Rechenergebnisse und Zuschläge der Ausbildung zählen dafür
nicht mit. Die Professionsansicht zeigt die Rechnung pro Lehrsprache. Ein
Wahlwechsel ersetzt auch den zugehörigen Bonus für die andere Sprache.
Die zwei ausdrücklich genannten Lehrsprachen einer Schule werden getrennt
berechnet. Das Paketformat bleibt bei 2, die Heldendatei bei 6.

Alpha.64 schließt 46 der 345 zuletzt offenen Stellen im Magierzweig.
Die damals übrigen 299 betrafen unter anderem Merkmalskenntnisse, fremde
Repräsentationen sowie Sprach- und Schriftwahlen. Bei der Alchimie
wurden fünf falsche Zuordnungen zu Methumis korrigiert. In gespeicherten
Entwürfen mit dieser Zuordnung den Ausbildungsweg neu auswählen und
die Folgen für GP und Sprachen prüfen. Die fünf bisherigen Einzelfreigaben
bleiben bestehen. Einzelheiten stehen im privaten `qa/lehrsprachen.md`.

### Merkmalskenntnisse der Magier, Alpha.65

[ADR 0051](../adr/0051-merkmalskenntnisse.md) beschreibt den Vertrag
für Schema 34. Das Paketformat bleibt bei 2, die Heldendatei bei 6.
Erfasst sind feste und wählbare Kenntnisse auf 55 Ausbildungswegen.
Die 88 bisherigen Fundstellen verteilen sich auf 55 Vergabeklauseln und
33 Rabattklauseln. Nach Vererbung enthalten die Wege 64 Kenntnisse und
40 Rabattplätze. Im Magierzweig blieben 211 direkte Fundstellen offen.

Die Wahl der Kenntnis und des zugehörigen Rabattangebots erfolgt bei der
Profession. In vier Ausbildungen schließen sich dabei identische Ziele aus.
Die Vergünstigung kann später im Schritt „Vor-/Nachteile & Sonderfertigkeiten“
angenommen werden. Bei einem Wechsel des Ausbildungswegs die Angaben
erneut prüfen. Automatische Kenntnisse ohne ausreichende Klugheit ruhen.
Ein ungültig gewordener Kauf muss korrigiert oder abgewählt werden.

Die Lernspalte wird für die eigene Repräsentation aus der Komplexität
neu aufgebaut. Der Fachkern bezieht Hauszauber, mehrere passende Kenntnisse,
Gegenelemente und die bereits modellierten Erschwernisse ein. Der neue
Prüfstand korrigiert vier Einträge im privaten Zauberkatalog. Er deckt
keine allgemeine Freischaltung aller Sonderfertigkeiten, keine vollständige
Fremdrepräsentationslogik und keine vollständige Akademieabnahme ab.

Die fachlichen Belege stehen in `qa/magier-kenntnisse.md`, der
reproduzierbare Vergleich in `qa/merkmalskenntnisse.md` im privaten Repository.

### Magische Sonderfertigkeiten der Magier, Alpha.66

[ADR 0052](../adr/0052-magische-ausbildung.md) beschreibt Schema 35.
Der Prüfstand schließt 19 direkte Angaben in 14 Professionsprofilen.
Im Magierzweig verbleiben 192 offene Angaben. Vier davon betreffen
Kampfsonderfertigkeiten. Die drei Spezialisierungsangaben für Magiekunde
sind den jeweiligen Zweigen zugeordnet und erhöhen den allgemeinen
Talentwert nicht.

Der Assistent zeigt die enthaltenen Sonderfertigkeiten, Rabattangebote,
Kaufpreise und den aktuellen Einsatzstatus. Wer eine reguläre SF vor
Erreichen der benötigten Werte kauft, bezahlt den Preis sofort. Der
Fachkern berücksichtigt Vorstufen und Ermäßigungen anhand der wirksamen
Kenntnisse und Zauberwerte. Die Berechnung läuft nach einer Änderung
der Wahl oder dem erneuten Öffnen des Helden erneut.

Ein Beleg über die Lehre ist für einzelne Käufe erforderlich. Für eine
zweite Repräsentation oder eine Aura müssen zusätzlich die Mindestdauer
und die fachlichen Voraussetzungen erfüllt sein. In Rashdul gilt ein
einziger Rabatt für das gewählte Elementpaar. Die Auslegung setzt eine
zum Paar passende Kenntnis oder Begabung voraus. Die formale Prüfung
ersetzt keine Beurteilung der Begründung durch die Spielleitung.

Die Berechnung umfasst keine allgemeine Verwaltung von Lernzeiten,
keinen eigenen Zaubersteigerungseditor und keine vollständige Ausführung
späterer Spielsituationen. Die seinerzeit noch offenen
fremden Startformeln folgen in Alpha.67. Die Einzelfreigaben bleiben offen. Quellen, Fallgrenzen und
Wiederholungsbefehle stehen im privaten `qa/magier-sf.md`.

### Startzauber in fremden Repräsentationen, Alpha.67

[ADR 0053](../adr/0053-fremde-startzauber.md) beschreibt Schema 36.
Für 13 Ausbildungen sind 22 weitere Vergaben abgedeckt. Bei einer
gekoppelten Wahl erhält der eine Spruch den Hauszauberwert, der andere
den gewöhnlichen Startwert. Beide behalten ihre jeweilige Repräsentation.
Das Erlernen einer zweiten Repräsentation hebt bei den zugehörigen
Formeln den Fremdzuschlag und die Begrenzung auf die niedrigste
Probeneigenschaft auf. Der Assistent berechnet die Vorschau im Fachkern.
170 direkte Angaben im Magierzweig bleiben offen.

### Ehemalige Magierschulen, Alpha.68

[ADR 0054](../adr/0054-historische-ausbildung.md) beschreibt Schema 37.
Der Assistent findet Ausbildungsprofile über die Suche und führt
Abschlussjahr und Spielbeginn getrennt. Für Ysilia sind die regulären
Startwerte und drei vollständige Beispiele aus den üblichen Kulturen
geprüft. Gildenmagische Zusatzzauber werden nach Zugang und Kosten
ausgewertet. Die früheren Pakete behalten ihre ursprüngliche Prüfung.

### Schule des Wandelbaren, Alpha.69

[ADR 0055](../adr/0055-wandelschule.md) ergänzt getrennte Gestalten
mit eigenen AP-Kosten und die persönlichen Bedingungen in Tuzak.
Die beiden üblichen Kulturen und die Unterrichtsregeln sind im
[Umsetzungsplan](historische-magierschulen.md) beschrieben. Der Nachweis
steht in `qa/tuzak.md` im privaten Regelwerk.

### Schule der Schmerzen, Alpha.70

[ADR 0056](../adr/0056-schmerzschule.md) trennt den Abschluss an der
Schule von der Fertigstellung nach einer Flucht. Die zwei Zugänge,
persönlichen Voraussetzungen, Spruchwahl und zusätzlichen Lernmöglichkeiten
sind in der [Anleitung](historische-magierschulen.md) beschrieben.
Die Nachweise stehen in `qa/elburum.md` und `qa/elburum-kultur.md`.

### Pentagramm-Akademie von Rashdul, Alpha.71

[ADR 0057](../adr/0057-gemeinsame-lehre.md) bindet das Ende der gemeinsamen
Lehre an den dämonischen Zweig. Die [Anleitung](historische-magierschulen.md)
beschreibt die Wahl des Zweigs, die zwölf Domänen und die Spruchwahl.
Die beiden üblichen Kulturen, 24 Kombinationen, der Zweigwechsel und der
Ausdruck sind in `qa/rashdul.md` nachgewiesen. Der historische Lehrplan bleibt in Alpha.72 erhalten.

### Elementarer Zweig von Rashdul, Alpha.72

[ADR 0058](../adr/0058-elementarschule.md) beschreibt die Überschneidung
von festem Hauszauber und Selbststudium. Für Abschlüsse nach dem Umsturz
sind beide Kulturen und alle 108 Kombinationen von Kenntnis, Wand und
Aura-Rabatt geprüft. Der Assistent bietet die zusätzlichen Formeln an
und übernimmt aktive und enthaltene Zauber in den Start-AP-Schritt.
Der Dateirundlauf und die Druckdaten sind in `qa/rashdul-elementar.md`
beschrieben. Der frühere Lehrplan bleibt unbelegt.

### Konzil der Elemente zu Drakonia, Alpha.73

Die [Anleitung](drakonia.md) führt durch die Erschaffung. Der Assistent
unterscheidet sechs Pflichtzweige sowie die zusätzliche Wahl im Erzzweig.
Beide üblichen Kulturwege sind für jedes Element geprüft. Alle 126
Startzeilen haben berechenbare Lernspalten und Proben. Dazu kommen
je nach Zweig 79 bis 85 verfügbare Unterrichtsformeln. Die
[Entscheidung zur Konzilslehre](../adr/0059-konzilslehre.md) beschreibt
die optionale Vergünstigung in sechs Hexalogien. Der private Nachweis
steht in `qa/drakonia.md`. Die formale Freigabe einzelner Profile
erfordert weiterhin die Nachweise der verknüpften Einträge.

### Freiwillige Merkmale und Ritualunterricht, Alpha.74

Die [Erweiterung der Konzilslehre](../adr/0060-ritualunterricht.md) ergänzt
alle neun Empfehlungen und Ausnahmen, Ritualkenntnis mit Start-AP und
den verbilligten Erwerb von Flammenschwert im Feuerzweig. Sumpfstrudel
erhöht den Umfang auf 80 bis 86 zusätzliche Formeln je Zweig.
Der siebte Beispielfall verbindet diese Entscheidungen mit Speicherung
und Ausgabe. Der Fachnachweis steht in `qa/konzilslehre.md`.

### Gemeinsame Magierausbildung, Alpha.75

Die [Grundprofession](standardmagier.md) hat einen eigenen Nachweis für
44 direkte Ausbildungen, 18 weitere Zweige und 55 Endpfade. Ein Profil
bleibt Pflicht. [ADR 0061](../adr/0061-akademielehre.md) erklärt die
gemeinsame Lernregel und den Vorrang der konkreten Schule. Die Freigabe
deckt die Grundprofession ab. Die 62 Unterprofile werden separat geprüft.
Damit sind sechs von 725 Bestandsprofilen einzeln belegt. Im Magierzweig
bleiben 143 eigene Angaben zu klären. Der private Prüfbericht steht in
`qa/standardmagier.md`.

### Stubenhocker, Alpha.76

[ADR 0062](../adr/0062-erschaffungsgrenzen.md) beschreibt die Grenzen für
Eigenschaften und Talente. Die [Anleitung](stubenhocker.md) zeigt den
Ablauf im Assistenten. Der private Nachweis steht in `qa/stubenhocker.md`.
Der Nachteil war in 29 Unterprofilen der Magier direkt oder mittelbar
offen. Von 737 Profilen hatten 80 einen offenen Verweis auf den Nachteil.
Drei weitere behandelten ihn nur in einem Freitext. Beide Gruppen sind
jetzt erfasst. Die Nachweise für einzelne Schulen werden separat geführt.

### Einzelfreigabe Ysilia, Alpha.77

Die [Bannakademie](historische-magierschulen.md) ist für den belegten
Lehrplan von 1004 BF bis zum Fall 1020 BF einzeln geprüft. Die
[Schulordnung](../adr/0063-schulordnung.md) ordnet beide automatischen
Bindungen zu, trennt die Reisekleidung nach dem Abschlussjahr und
verknüpft die Ritualverbilligung mit einem rücknehmbaren Kauf.
Der private Nachweis in `qa/ysilia-freigabe.md` umfasst 336 Wahlkombinationen
und vier vollständige Figuren. Damit lagen sieben Einzelbelege vor.

### Einzelfreigabe Tuzak, Alpha.78

Der [Leitfaden für die Schule des Wandelbaren](historische-magierschulen.md#tuzak-im-assistenten)
unterscheidet das Ende der Lehre von der späteren Auflösung. Der Fachkern
prüft die ausgeschlossenen Tierarten und den frühestmöglichen persönlichen
Unterricht. Die [Ordnung der Wandelschule](../adr/0064-wandelschulordnung.md)
ordnet die Verpflichtungen und die konkrete Reisekleidung zu. Der private
Nachweis in `qa/tuzak-freigabe.md` umfasst drei vollständige Figuren,
darunter eine mit vier zusätzlichen Formeln und einer gesteigerten Gestalt.

### Einzelfreigabe Elburum, Alpha.79

Die [Schule der Schmerzen](historische-magierschulen.md#elburum-im-assistenten)
ist ein Profil mit zwei Abschlusswegen. Der Schulabschluss setzt private
Vorbildung voraus. Nach der Flucht kann die mitgeflohene Lehrperson die
bereits weit fortgeschrittene Ausbildung vollenden. Die [Ordnung der
Schmerzschule](../adr/0065-schmerzschulordnung.md) regelt die Zuordnung
der Reiseausstattung und die Prüfung widersprüchlicher Angaben.
Wer den empfohlenen Nachteil Stigma wählt, braucht eine Entscheidung der
Spielleitung über die konkrete Ausprägung und deren GP-Wert. Der private
Nachweis in `qa/elburum-freigabe.md` umfasst fünf vollständige Figuren.

### Pentagramm-Akademie und historischer dämonischer Zweig, Alpha.80

Die [Akademie in Rashdul](historische-magierschulen.md#rashdul-im-assistenten)
ist eine gemeinsame Basis. Erst ein Pflichtzweig bestimmt die Kosten.
Die beiden getrennten Nachweise gelten der Basis und der historischen
Ausbildung vor dem Umsturz. Die [Verknüpfung der beiden Kreise](../adr/0066-kreisunterricht.md)
ermöglicht den Kauf für AP oder GP. Vier vollständige Figuren, alle zwölf
Domänen mit beiden Wahlzaubern und Gegenproben zur zeitlichen Grenze
sind in `qa/rashdul-freigabe.md` belegt.

### Elementarer Zweig von Rashdul, Alpha.81

Der [Lehrplan nach dem Umsturz](historische-magierschulen.md#elementarer-zweig-nach-dem-umsturz)
ist für 1021 BF nach dem Machtwechsel und spätere Jahrgänge freigegeben.
Eine abweichende frühere Ausbildung bleibt unbelegt. Der freiwillige
Astrale Block schließt den Erwerb der Aura aus und
[verdoppelt die Lernkosten](../adr/0067-doppelte-lernkosten.md) für
Regeneration I, II und Meisterliche Regeneration. Der Nachweis in
`qa/rashdul-elementar-freigabe.md` umfasst 108 Kombinationen und acht
Figuren mit Speicherung, Wiederöffnung und Erstellungsbogen.

### Konzil der Elemente zu Drakonia, Alpha.82

Die [gemeinsame Grundlage und die sechs Zweige](drakonia.md) sind
einzeln freigegeben. Der Prüfnachweis `qa/drakonia-freigabe.md` umfasst
zwei übliche Kulturvarianten, sechs Startlisten und acht vollständige
Figuren. Er enthält beide Wahlmöglichkeiten des Erzzweigs und den
Feuerfall mit Flammenschwert und Sumpfstrudel. Die
[Talentvoraussetzungen](../adr/0068-talentvoraussetzungen.md) nutzen
den bestehenden Vertrag in Schema 50. Ein automatischer Paketwert
bleibt bei fehlender Grundlage erhalten und ruht.

### Akademie der Hohen Magie zu Punin, Alpha.83

Der [Leitfaden](punin.md) führt durch Punin I und Punin II. Die Schule
und beide Zweige bilden drei Profile und zwei mögliche Abschlüsse.
Der Unterricht ist nach [ADR 0069](../adr/0069-regulaere-lehre.md) ohne
Zeitangaben nutzbar. Die acht Referenzfiguren prüfen jeden Zweig mit
jeder üblichen Kultur. Der private Nachweis steht in
`regelwerk/qa/punin-freigabe.md`.

### Schule der Austreibung zu Perricum, Alpha.84

Der [Leitfaden](perricum.md) beschreibt den Zugang aus Mittelländischen
Städten. Die Schule ist ein direktes Profil des Standardmagiers. Die
[Aufnahmeordnung](../adr/0070-aufnahmeordnung.md) trennt die Pflichtangabe
zum Glauben von der freiwilligen Bindung an die Noioniten. Zwei Figuren
belegen die alternativen Zauber, das Reisegewand, den Rabatt und den Kauf
des Rituals. Den Einzelabgleich dokumentiert `regelwerk/qa/perricum-freigabe.md`.

### Drachenei-Akademie zu Khunchom, Alpha.85

Die [Anleitung](khunchom.md) beschreibt die drei Kulturen, 56 Kombinationen
je Kultur und den Kauf fehlender Grundlagen. Sechs Figuren belegen die beiden
Zauberwahlen und in Aranien beide Sprachfolgen. Die [Lernerschwernis](../adr/0071-lernerschwernis.md)
entfällt bei Antimagie. Den Einzelabgleich dokumentiert
`regelwerk/qa/khunchom-freigabe.md`.

### Magier der Sulman Al-Nassori, Alpha.86

Die [Anleitung zur Bordausbildung](sulman.md) beschreibt die drei Kulturen,
den Abschluss ab 1029 BF und die drei Pflichtwahlen. Sechs Figuren zeigen
beide Sprachfolgen in Aranien sowie einen sofortigen oder späteren Spielbeginn.
Die [Regeln für den Bordunterricht](../adr/0072-bordunterricht.md) erlauben
zusätzliche Formeln. Ab der zweiten Bordformel erscheint ein Zeithinweis.
Den Einzelabgleich dokumentiert `regelwerk/qa/sulman-freigabe.md`.

### Halle der Antimagie zu Kuslik, Alpha.87

Die [Anleitung](kuslik-antimagie.md) beschreibt die Aufnahme, den Unterricht,
die beiden Wahlzauber und die sechs Beispiele aus Horasreich, Almada und
Mittelländischen Städten. [Schema 55](../adr/0073-aufnahme-und-ausruestungsbudget.md)
trennt die Glaubensfrage von einer Ordensbindung. Das zweckgebundene
Budget aus dem Ausrüstungsvorteil erhöht nur die Kaufkraft für Gegenstände.
Den Regelabgleich dokumentiert `regelwerk/qa/kuslik-antimagie-freigabe.md`.

### Halle der Metamorphosen zu Kuslik, Alpha.88

Die [Anleitung](kuslik-metamorphosen.md) beschreibt die sechs Beispiele
aus Horasreich, Almada und Mittelländischen Städten mit und ohne
Stubenhocker. [Schema 56](../adr/0074-lehrliste-und-tiergestalt.md)
verknüpft die gewählte Tierart mit dem Hauszauber und die Prinzipientreue
mit den Geboten der Schule. Für die Aktivierung mit Start-AP sind die
zugelassenen Formeln des Lehrplans maßgeblich. Den Regelabgleich
dokumentiert `regelwerk/qa/kuslik-metamorphosen-freigabe.md`.

### Halle der Macht zu Lowangen, Alpha.89

Die [Anleitung](lowangen-macht.md) beschreibt neun Abschlüsse mit
den drei üblichen Kulturen und den Schwerpunkten Isdira, Rogolan und
Ologhaijan. [Schema 57](../adr/0075-lehrfreigabe.md) regelt die
Einzelentscheidungen für Mag 3 und 4 sowie die seltenen Formeln.
Den Abgleich der 20 Startzauber und 114 weiteren Lehrformeln dokumentiert
`regelwerk/qa/lowangen-macht-freigabe.md`.

### Akademie der Verformungen zu Lowangen, Alpha.90

Die [Anleitung](lowangen-verformungen.md) führt durch die drei üblichen Kulturen,
beide Merkmalswahlen und die Tierwahl für Adlerschwinge. Für 22 Startzauber
und 186 weitere Formeln gelten die schulischen Regeln. [Schema 58](../adr/0076-fremdunterricht.md)
trennt die Repräsentation von der Frage, ob die Spielleitung zustimmen muss.
Die Prüfungen der Sprachen, Vergünstigungen und Lernkosten stehen in
`regelwerk/qa/lowangen-verformungen-freigabe.md`.

### Akademie des Magischen Wissens zu Methumis, Alpha.91

Die [Anleitung](methumis.md) beschreibt den Zugang, die Verteilung der
Wissenspunkte, die übertragene Verbilligung und die beiden Zauberpaare.
[Schema 59](../adr/0077-lehrplan.md) berücksichtigt den Abschlussjahrgang für
die zusätzliche Lehre von Xenographus. Der private Nachweis steht in
`regelwerk/qa/methumis-freigabe.md`.

### Zauberschule des Kalifen zu Mherwed, Alpha.92

Die [Anleitung](mherwed.md) erklärt die Glaubenswahl für Novadi,
Tulamidische Stadtstaaten und Mhanadistan. Alle drei Kulturen sind üblich.
Sechs vollständige Figuren belegen die Wege durch den Assistenten. Der
Regeltest prüft alle 36 Kombinationen der drei Kulturen mit den sechs
Elementen und den beiden alternativen Zaubern. Der private Nachweis
steht in `regelwerk/qa/mherwed-freigabe.md`.

### Schule der variablen Form zu Mirham, Alpha.93

Die [Anleitung](mirham.md) zeigt die beiden Zauberwahlen und die
Ortswahl für die südlichen Stadtstaaten. Die Abnahme prüft den Abschluss
auch für Figuren, die außerhalb von Mirham aufgewachsen sind. Sie
vergleicht die Lernspalten und die tatsächlichen AP-Kosten und prüft
den Ausschluss von Geisterzaubern. Der private Nachweis steht in
`regelwerk/qa/mirham-freigabe.md`.

### Schule der Beherrschung zu Neersand, Alpha.94

Die [Anleitung](neersand.md) beschreibt beide Kulturen, die zusätzliche
Fremdsprache, die Handwerkswahl und das Buchstudium. Mit [Schema 60](../adr/0078-frueherer-unterricht.md)
kann eine frühere Lehrperson auch die Repräsentation einer bereits
enthaltenen Formel ändern. Der Abschlussjahrgang bleibt im Bogen sichtbar.
Der private Nachweis steht in `regelwerk/qa/neersand-freigabe.md`.

### Halle des Lebens zu Norburg, Alpha.95

Die [Anleitung](norburg.md) beschreibt beide Kulturen, den Kodex,
die besondere Sprachwahl und die Lehrverbote einschließlich der Ausnahmen
bei den festen Startwerten. [Schema 61](../adr/0079-vorurteilsgruppen.md)
begrenzt die Zustimmung für Vorurteile auf die betroffenen Gruppen.
Der private Nachweis steht in `regelwerk/qa/norburg-freigabe.md`.

### Akademie von Licht und Dunkelheit zu Nostria, Alpha.96

Die [Anleitung](nostria.md) zeigt beide Kulturen, die Kosten bei SO 6,
die Wahl der Berufe, der Sprache und des Zaubers und den Zusatzunterricht.
[Schema 62](../adr/0080-verpflichtungswahl.md) bildet die drei möglichen
Empfänger der Verpflichtung, Meisterhandwerk und die empfohlenen Bereiche
für Weltfremd ab. Der private Nachweis steht in
`regelwerk/qa/nostria-freigabe.md`.

### Halle des Windes zu Olport, Alpha.97

Die [Anleitung](olport.md) führt durch die Aufnahme und die drei
Schulwahlen. Die gildenmagische und die druidische Fassung des
Mahlstroms werden getrennt gelernt. [Schema 63](../adr/0081-gastunterricht.md)
bildet Gastunterricht und Hinweise zu schulischen Vor- und Nachteilen ab.
Der private Nachweis steht in `regelwerk/qa/olport-freigabe.md`.

### Stoerrebrandt-Kolleg zu Riva, Alpha.98

Die [Anleitung](riva.md) zeigt beide Abschlüsse in drei Kulturen.
[Schema 64](../adr/0082-schriftwahl-und-startgeld.md) verbindet eine
Fremdsprache mit den zulässigen Schriften und berücksichtigt den
Geldbeutel bei den verfügbaren Mitteln. Der private Nachweis steht
in `regelwerk/qa/riva-freigabe.md`.

### Informations-Institut zu Rommilys, Alpha.99

Die [Anleitung](rommilys.md) erklärt die Aufnahme und die vier
Zauberkombinationen in beiden üblichen Kulturen. [Schema 65](../adr/0083-aufnahme-und-verpflichtungen.md)
erlaubt die gemeinsame Abfrage von Bekenntnis und Verpflichtungswahl.
Der private Nachweis steht in `regelwerk/qa/rommilys-freigabe.md`.

### Schule der Vierfachen Verwandlung zu Sinoda, Alpha.100

Die [Anleitung](sinoda.md) zeigt die Ausbildung mit der Kultur Maraskan
und den Exilvarianten in Festum, Khunchom und Al’Anfa. [Schema 66](../adr/0084-kulturvarianten-und-lehrliste.md)
verbindet eine feste Tiergestalt mit einzeln zu bestätigenden Sprüchen.
Der private Nachweis steht in `regelwerk/qa/sinoda-freigabe.md`.

### Schule der Hellsicht zu Thorwal, Alpha.101

Die [Anleitung](thorwal.md) erklärt die Kulturwahl, zwei verschiedene
Fremdsprachen und die Erlaubnis für Gastunterricht. [Schema 67](../adr/0085-zwei-fremdsprachen-und-gastunterricht.md)
trennt die beiden Sprachzuschläge und die Entscheidungen je Formel.
Der private Nachweis steht in `regelwerk/qa/thorwal-freigabe.md`.

### Anatomische Akademie zu Vinsalt, Alpha.102

Die [Anleitung](vinsalt.md) erklärt die neun Kulturwege im Horasreich,
den Zugang zur Akademie und die Ausnahme für Transmutare.
[Schema 68](../adr/0086-schulkleidung.md) regelt das weiße Reisegewand
unabhängig von der Aufnahme. Der private Nachweis steht in
`regelwerk/qa/vinsalt-freigabe.md`.

### Schule des Seienden Scheins zu Zorgan, Alpha.103

Die [Anleitung](zorgan.md) beschreibt die gildenmagische Ausbildung
in den drei üblichen Kulturen. [Schema 69](../adr/0087-talentwahl-und-fremdunterricht.md)
erlaubt verschiedene Zuschläge innerhalb einer Talentwahl und
Fremdunterricht ohne zusätzlichen Schulkodex. Der private Nachweis
steht in `regelwerk/qa/zorgan-freigabe.md`.

### Kreis der Einfühlung in den nördlichen Salamandersteinen, Alpha.104

Die [Anleitung](einfuehlung.md) behandelt die persönliche Ausbildung
von Mittelländern und Halbelfen. [Schema 70](../adr/0088-tiergestalt-und-gastunterricht.md)
knüpft eine Tierart an den gewählten Startzauber und fasst druidischen
und hexischen Gastunterricht in einer gemeinsamen Auswahl zusammen.
Der private Nachweis steht in `regelwerk/qa/einfuehlung-freigabe.md`.

### Schülerin der Magistra Kiranya von Kutaki, Alpha.105

Die [Anleitung](kiranya.md) beschreibt die Unterrichtssprache und die
persönliche Ausbildung auf den Zyklopeninseln. [Schema 71](../adr/0089-ritualunterricht-ohne-verpflichtung.md)
unterstützt einen verbilligten Ritualkauf ohne feste Verpflichtung.
Der private Nachweis steht in `regelwerk/qa/kiranya-freigabe.md`.

### Schüler der Sevastana Gevendar, Alpha.106

Die [Anleitung](sevastana.md) beschreibt den Unterricht in Port Corrad
und auf See. [Schema 72](../adr/0090-ritual-mit-bindung.md) verknüpft
das verbilligte Folgeritual mit der bereits erlernten Stabbindung.
Der private Nachweis steht in `regelwerk/qa/sevastana-freigabe.md`.

### Schüler des Rafim Bey, Alpha.107

Die [Anleitung](rafim.md) erklärt die zwei zugelassenen Kulturen, den
Tausch zwischen Hartes Schmelze und Salander und die 47 zusätzlichen
Sprüche. [Schema 73](../adr/0091-persoenliche-aufnahmefrage.md) ergänzt
die persönliche Aufnahmefrage. Der private Nachweis steht in
`regelwerk/qa/rafim-freigabe.md`.

### Universität von Al’Anfa, Alpha.108

Die [Anleitung](alanfa.md) erklärt die Wahl zwischen Leibmagie und
Seekrieg. [Schema 74](../adr/0092-pflichtprofile-und-lernkosten.md)
verbindet die gemeinsame Verpflichtung mit der Zweigwahl. Es prüft die
Besitzliste je Zweig und den Zuschlag für einzelne zusätzliche Zauber.
Die private Prüfung in `regelwerk/qa/alanfa-freigabe.md` umfasst die
gemeinsame Basis und alle 16 Kombinationen der beiden Abschlüsse.

### Kampfseminar Andergast, Alpha.109

Die [Anleitung](andergast.md) führt durch die drei üblichen Kulturen.
[Schema 75](../adr/0093-punktvorteile-und-kampfsonderfertigkeiten.md)
ergänzt die PA-Basis, die beiden Punktvorteile und den Ersatzrabatt
für eine festgelegte Geländekunde. Der Einzelbeleg steht in
`regelwerk/qa/andergast-freigabe.md`. Er umfasst sechs Abschlüsse,
21 Startzauber und 65 weitere Formeln. Für die frühere Verpflichtung
gegenüber dem Staat fehlt ein eindeutiges Wechseljahr. Sie ist kein
eigener historischer Abschlussweg.

### Akademie der Geistreisen zu Belhanka, Alpha.110

Die [Anleitung](belhanka.md) beschreibt die Sprachen, das Aufnahmeverbot
für Vorurteile und die seltenen Lehrangebote. [Schema 76](../adr/0094-alternative-merkmalskenntnis.md)
bildet den Tausch einer Merkmalskenntnis gegen Start-AP und mit Zustimmung
der Spielleitung ab. Die acht Beispiele in `regelwerk/qa/belhanka-freigabe.md`
prüfen beide üblichen Kulturen, die beiden Kenntnisse, die verbilligten
Sonderfertigkeiten, 21 Startzauber und 57 weitere Formeln.

### Halle des vollendeten Kampfes zu Bethana, Alpha.111

Die [Anleitung](bethana.md) führt durch die Aufnahme und die drei
Pflichtwahlen. [Schema 77](../adr/0095-gildenwechsel-und-nachteile.md)
berücksichtigt den Austritt aus der Weißen Gilde und den späteren
Beitritt zur Grauen Gilde. Die acht Figuren in
`regelwerk/qa/bethana-freigabe.md` belegen beide üblichen Kulturen,
die vier Startwaffen, die beiden Kampfstile und je 58 weitere Zauber.

### Dunkle Halle der Geister zu Brabak, Alpha.112

Die [Anleitung](brabak.md) erklärt die fünf Pflichtwahlen und die
Kenntnisse bei Spielbeginn. [Schema 78](../adr/0096-wahre-namen-und-bannkreise.md)
berücksichtigt den Preis des zweiten Kreises und die zwei Quellen der
Wahren Namen. Der Nachweis in `regelwerk/qa/brabak-freigabe.md` zeigt
die acht Spruchkombinationen und den Übergang von Maior 6 auf 7.

55 von 725 Bestandsprofilen sind freigegeben. 670 Bestandsprofile und
zwölf Ergänzungen bleiben offen. Von 63 Magierprofilen sind 50 belegt.
Als Nächstes folgen die beiden Ausbildungszweige in Donnerbach.
