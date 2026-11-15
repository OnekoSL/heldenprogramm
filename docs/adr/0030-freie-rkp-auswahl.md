# 0030: Freie RKP-Auswahl, Vorschau und konkrete Freigaben

Datum: 2026-10-21. Status: akzeptiert; Umsetzung und Abnahme laufen unter CORE-005.

Die Beschränkung aus ADR 0016 auf einen Referenzpfad wird durch den
[freigegebenen RKP-Plan](../plans/freie-rkp-auswahl.md) abgelöst. Rust projiziert
die verfügbaren Kataloge und entscheidet über Voraussetzungen, Paketwahlen,
Kosten und Startwerte. TypeScript übernimmt keine zweite Regelauswertung.

Eine Vorschau wertet eine Kopie aus. Die Übernahme benötigt dieselbe
Sitzungsrevision; eine überholte Revision liefert einen Fehler, ohne die Sitzung
zu verändern. Die Oberfläche bestätigt vor der Übernahme gemeldete Verluste.

ADR 0013 wird präzisiert: Eine unpassende Kultur oder Profession bleibt als
darstellbarer Konflikt erhalten. Entfernt werden nur Entscheidungen ohne
strukturellen Ursprung. Verschachtelte Professionsvarianten müssen von der
gewählten Basis aus über ebenfalls gewählte Eltern erreichbar sein.

Freigaben gelten für Regel-ID, Prüfcode, Pfad, Anlass und die betroffenen
Auswahlen. Nur freigabepflichtige Ergebnisse können bestätigt werden; explizite
Regelverstöße erhalten keine Freigabe. Begründung, Person und Zeitpunkt werden
protokolliert. Beim Entfallen des Anlasses wird die Freigabe deaktiviert, ihr
Protokoll bleibt erhalten. Heldendatei v5 migriert frühere Entscheidungen ohne
beweisbaren Kontext als erneut bestätigungsbedürftig.

Regeldatenschema v8 ergänzt Such-/Kategoriedaten, eine belegbare Alterszuordnung
und explizite Magiestatuswirkungen. Die Laufzeit liest weiterhin v7; historische
Schemas und Regelpakete werden nicht überschrieben. Beim Öffnen einer Datei
wird anhand des gesamten Paketfingerabdrucks das passende Paket im eingerichteten
Paketverzeichnis gesucht. Ein ausdrücklich gewählter Paketwechsel berechnet eine
Kopie, zeigt den Vergleich und verlangt bei Übernahme dieselbe Sitzungsrevision
und denselben Paketfingerabdruck. Die Speicherung erfolgt atomar unter einem
neuen Namen; vorhandene Dateien werden auch bei zwischenzeitlicher Entstehung
des Ziels nicht überschrieben. Erst ein erfolgreicher Schreibvorgang wechselt
die aktive Sitzung. Bestehende Paketdateien bleiben unverändert verfügbar.

Das private Vollständigkeitsgate trennt vorhandene von vollständig geprüften
RKP-Datensätzen. Ein erfolgreicher bisheriger Referenzpaket-Build ersetzt weder
dieses Gate noch die erweiterten Auswahlpfade und Windows-Prüfungen. Bis zu
deren Abschluss wird kein vollständiges neues Standardpaket ausgeliefert.
