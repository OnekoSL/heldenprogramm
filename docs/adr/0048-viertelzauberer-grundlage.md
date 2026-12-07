# ADR 0048: Paketgebundene Viertelzauberer-Grundlage

Status: akzeptiert – 2026-12-07

Schema 31 ergänzt `Merkmalswirkung::ViertelzaubererGrundlage` mit einem
AsP-Modifikator. Der Vertrag verlangt einen binären, paketgebundenen magischen
Vorteil mit positivem GP-Nennwert und genau diesem Magiestatus. Paket und
Ursprungseintrag benötigen Schema 31; Anzeigenamen steuern keine Berechnung.

Der Kern ermittelt die Grundlage bei jeder Auswertung aus den tatsächlich
enthaltenen Vorteilen neu. Gleiche Mehrfachvergaben vervielfachen sie nicht;
widersprüchliche Grundlagen erzeugen einen Fehler. Sie ergänzt den
AsP-Modifikator nur, wenn Rasse, Kultur und Profession keinen eigenen
AsP-Paketwert enthalten. Eine höhere magische Profession ersetzt die automatische
Grundlage. Ein Paketwechsel entfernt oder stellt sie ohne zusätzlichen Kauf
wieder her. Eigene unzulässige Käufe bleiben für die Fehlerprüfung erhalten.

`Magiepaket.optionale_uebernatuerliche_begabungen` enthält eindeutige bekannte
Zauberreferenzen als Quelloptionen einer Kultur mit gebundener Grundlage.
Sie erzeugen weder reguläre Zauberkenntnisse noch erworbene Zusatzvorteile.
Reguläre Zauberkenntnisse mit dieser aktiven Grundlage werden beanstandet.
Freier Erwerb, zusätzliche magische Vorteile und die vollständige Prüfung
magischer Berufsbeschränkungen benötigen eigene spätere Verträge.

Wizard und Druck verwenden die bisherigen Projektionen. Heldendatei 6,
Paketformat 2 und Druckvertrag 1 bleiben unverändert. Der Reader akzeptiert
Schema 7–31; historische Snapshots bis v30 bleiben unverändert. Ältere Pakete
erhalten die neuen Wirkungen erst nach ausdrücklichem Paketwechsel.

Neutrale Tests prüfen AsP, enthaltene Kosten, Mehrfachauswertung, Bindungsverlust,
höhere magische Professionen, reguläre Zauber, freie Käufe und Ursprungsschema.
Die private Fachabnahme ergänzt Quellen, Pflichtwahlen, Dateirundlauf und Windows-PDF.
