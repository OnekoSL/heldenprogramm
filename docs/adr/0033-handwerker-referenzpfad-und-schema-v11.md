# 0033: Vollständiger Handwerker-Referenzpfad und Schema v11

Datum: 2026-11-06. Status: akzeptiert.

Der Referenzheld verwendet den ausdrücklich gewählten Berufs-Teilpfad
Schreiner/Tischler. Die übergeordnete Handwerkerprofession bleibt für andere
Berufe offen. `waehlbare_teilpfade` erlaubt die Bearbeitung eines begrenzten
Profils ohne allgemeine Vollständigkeitsfreigabe. Die Engine prüft den tatsächlich
gewählten Teilpfad; übrige Fachfehler und Ausschlüsse bleiben wirksam.

Schema 11 ergänzt feste und gruppenübergreifende Wahlgruppenausschlüsse sowie
unbekannte Ausrüstungspreise als `null`. Ein Paketgegenstand ohne belegten Preis
kann enthalten sein; ein Kauf wird bis zur Preisangabe blockiert. Punktewahlen
benötigen genau die ausgewählten Schlüssel, nichtnegative Werte und das genaue
Budget. Ausgeschlossene Haupt-/Hilfstalente bleiben als korrigierbarer Konflikt
erhalten. Paketmodifikatoren addieren sich zu Kultur- und Wahlwerten, auch wenn
das Talent zuvor noch nicht im Entwurf vorhanden war.

Kultur- und Professionskontexte werden für explizit mit Schema 11 formalisierte
Ursprünge ausgeführt. Historische Kontextblöcke werden durch einen neuen
Paketcontainer nicht stillschweigend aktiviert. Nicht freigegebene Regeln und
unbekannte Bedingungen bleiben blockierend. Alle alten Schema-Snapshots und
Regelpakete bleiben erhalten; der neue Arbeitsstand ist alpha.9.

Der Wizard projiziert Variantenwahlen und Aufenthaltsbelege aus den tatsächlichen
Paketvergaben. Auswahl, bewusstes Löschen und Lernbeleg werden ausschließlich
für aktuelle Slots und zulässige Optionen angenommen. Die bestehenden
Sonderfertigkeitszustände speichern die Eingaben bereits in Heldendatei v6;
eine neue Dateiversion ist nicht erforderlich. Aufenthalte werden ausdrücklich
eingegeben, einschließlich begründeter Anerkennung längerer Unterbrechungen.

Eine gemeinsame private Referenzfixture verbindet Abschluss, echte atomare
Dateispeicherung mit Sicherung, Wiederöffnung, Neubewertung und Druckprojektion.
Der fachliche Referenzpfad und die allgemeine RKP-Abnahme bleiben getrennt:
CORE-005 ist erst nach vollständiger Katalog- und Windows-Abnahme abgeschlossen.

## Fortsetzung: feste Paketbelege (2026-11-07)

Auch feste belegpflichtige Paketvergaben werden vom Wizard projiziert. Ihre
Ausprägung stammt aus der kanonischen Vergabe und ist keine freie Auswahl.
Aufenthaltsbelege bleiben ausdrückliche Eingaben pro Quellinstanz. Automatische
Vergabe und verbilligtes Angebot sowie tatsächlicher Erwerb werden getrennt
dargestellt; das Belegformular tätigt keinen Kauf.

Nur aktuelle Paketinstanzen des gewählten Bereichs dürfen geändert werden.
Feste Ausprägungen lassen sich weder löschen noch ersetzen. Eine widersprüchlich
gespeicherte Altbindung bleibt mit ihrem Beleg erhalten, bis die vorgegebene
Ausprägung ausdrücklich wiederhergestellt wird. Ein semantischer Orts- oder
Geländewechsel ohne neu mitgesendeten Beleg setzt den früheren Beleg auch im
Rust-Wizard zurück. Dieselbe Ausprägung behält ihn; explizite Belegangaben und
bewusstes Löschen werden weiterhin angenommen. Andere Ursprünge bleiben erhalten.

Das erweitert die bestehende Formularfähigkeit ohne Änderungen an Regeldaten,
Regelpaket-, Schema- oder Heldendateiformat. Weitere RKP-Fachlücken und die
allgemeine Vollständigkeitsfreigabe bleiben im aktuellen RKP-Plan erfasst.

Dateiaktionen übernehmen nur tatsächlich geänderte lokale Formulareingaben.
Ein unverändertes, noch leeres Folgeformular darf das Speichern eines bereits
übernommenen Entwurfs nicht verhindern. Explizites „Übernehmen“ bleibt eine
Schrittbestätigung; geänderte ungültige Eingaben verhindern weiterhin eine
Dateiaktion und bleiben zur Korrektur erhalten.
