# ADR 0021: Vollständiger weltlicher Talentkatalog

**Status:** akzeptiert

## Kontext

Schema v2 enthält für Fertigkeiten nur Art, Steigerungsspalte, eine pauschale
Eigenschaftsprobe und den Basisstatus. Das reicht für den v0.1-Referenzpfad,
bildet aber weder Kampftechniken noch Sprachen, Schriften, Behinderung,
Ersatzfertigkeiten oder Spezialisierungen korrekt ab.

## Entscheidung

Schema v3 führt für weltliche Talente eine über `art` diskriminierte Definition
ein. Talentgruppe, Aktivierung, Probe, effektive Behinderung, Maximalregel,
wertabhängige Voraussetzungen, Ersatzfertigkeiten, Spezialisierungen und
Einsatzregeln sind geschlossen typisiert. Talentinterne Referenzen müssen
aufgelöst sein. Abhängige Waffen, Manöver und Sonderfertigkeiten bleiben bis zur
Vervollständigung ihrer Kataloge ausdrücklich und quellenbelegt `ausstehend`.

WdS in der zweiten Auflage ist die primäre Quelle für Talent- und
Steigerungsmechanik. WdH in der dritten Auflage ergänzt den Generierungsbezug.
Die jeweiligen Errata haben Vorrang; bei sonstigen Widersprüchen gilt WdS vor
WdH. Regeldaten enthalten keine Beschreibungen, Beispiele oder Flufftexte.

Die historischen Schema-Snapshots v1 und v2 sowie die private v0.1-Auslieferung
werden nicht verändert. Das aktuelle Paket behält Formatversion 2 und die
stabile Regelwerkkennung `dsa-4.1-wdh3`, verwendet jedoch Schemaversion 3 und
Paketversion `0.2.0-alpha.0`. Eine automatische Paketmigration wird nicht
eingeführt.

## Folgen

Das private Regel-Repository führt ein explizites Quelleninventar und ein
Vollständigkeitsgate für alle aventurischen weltlichen Talente. Gaben,
übernatürliche Begabungen, Liturgie- und Ritualkenntnisse zählen nicht zu diesem
Inventar. Freie Talentaktivierung, Steigerungsoberfläche und Spielsitzungsproben
bleiben eigene Arbeitspakete.
