# ADR 0057 – Gemeinsamer Unterricht und zeitliche Grenzen eines Schulzweigs

Akzeptiert am 13. Dezember 2026 für CORE-005, Schema 40 und Alpha.71.

## Ausgangslage

Die Pentagramm-Akademie in Rashdul hat zwei Zweige mit unterschiedlichen
Lehrplänen. Bis zum Umsturz stand den Schülern beider Zweige auch der
Unterricht des jeweils anderen offen. Nach dem Umsturz bestand ein Zweig
fort und sein Lehrplan änderte sich. Eine Schließung auf Ebene der
gesamten Akademie würde den fortbestehenden Zweig sperren.

## Entscheidung

Die Zeitprüfung aus [ADR 0054](0054-historische-ausbildung.md) gilt für
das gewählte Endprofil. Das gemeinsame Profil bleibt zeitlich unbeschränkt.
Für die Auswahl im Jahr der Schließung ist die zeitliche Einordnung des
Abschlusses erforderlich. Ein späterer Spielbeginn ändert nur den
Alterszuschlag.

Das optionale Feld `historische_ausbildung.gemeinsame_lehre` enthält
weitere zugängliche Formeln und davon getrennt erst später eingeführte
Formeln. Beide Listen müssen eindeutig, vollständig aufgelöst und in der
Lehrrepräsentation nutzbar sein. Die spätere Einführung sperrt auch eine
direkte Aktivierung außerhalb der Auswahlliste. Die weiteren Formeln
gehen der allgemeinen Verbreitungsschwelle vor. Bereits gelernte
Paketzauber bleiben von der Zusatzaktivierung ausgeschlossen.

Die Verpflichtung verweist auf einen genau einmal vergebenen Nachteil des
Zweigs. Dessen Adressaten ergänzt der Erstellungsbogen aus dem aktiven
Profil. Die geschlechtsabhängige Ausstattung beider Zweige ist eine
Kontextregel der gemeinsamen Schule. Ein Profilwechsel löst Paketvergaben
neu auf. Für ungekaufte, fest parametrierte Rabattangebote des verlassenen
Profils entfällt die bisherige Bindung. Persönliche Angaben, Lernnachweise
und Käufe bleiben bei der Konfliktprüfung geschützt.

Ist eine bereits enthaltene Talentspezialisierung genau einen Talentpunkt
von ihrer Einsatzschwelle entfernt, kann der Assistent diese Steigerung
einzeln anbieten. Der Fachkern prüft Preis und Wirkung an einer Kopie.
Nur eine vom Assistenten in diesem Schritt erzeugte Steigerung kann er
wieder zurücknehmen. Entfällt ihre Grundlage beim Profilwechsel, zeigt
die Wechselvorschau den Verlust an.

## Folgen

Das Regeldatenschema und die Herkunft des neuen Lehrplans benötigen
Version 40. Ältere Pakete bleiben lesbar. Die Heldendatei verwendet die
bestehenden Felder für Zeit und Zusatzzauber. Für den früheren Lehrplan
des fortbestehenden Zweigs fehlt eine belegte Ersatzvergabe. Dessen
späteres Selbststudium bedarf einer eigenen Prüfung. Beispiele und
Nachweise enthält die [Anleitung](../plans/historische-magierschulen.md).
