# 0049 – Kulturwahl-Ersetzungen durch Varianten

Status: angenommen, 2026-12-07

Kulturvarianten können die Optionen und Werte einer geerbten Talentwahl ändern.
Zusätzliche Variantenwahlgruppen aus ADR 0046 bilden dies nicht ab: Eine zweite
Wahl würde zwei voneinander unabhängige Vergaben erzeugen.

Schema 32 ergänzt das optionale Feld `ersetzte_kulturwahlgruppen`. Die Gruppen-ID
verweist auf genau eine Talentwahl der Grundkultur. Ursprung und ID bleiben an
der Grundkultur; die aktive Variante ersetzt das vollständige Angebot. Ihre
Optionen müssen eine Teilmenge der vorhandenen Talentoptionen sein. Zusätzliche
Variantenwahlen behalten ihren eigenen Ursprung.

Regelpaket und Variantenursprung benötigen mindestens Schema 32. Fremde,
doppelte oder ungültige Gruppen werden als Paketfehler gemeldet. Die gemeinsame
Projektion steuert Berechnung, Wizard und Auswahlabgleich. Mehrere gleichzeitig
aktive Ersetzungen derselben Gruppe sind ein Fehler und vergeben keine Werte.
Ungültige Altentscheidungen erfordern den bestehenden ausdrücklichen Abgleich;
es gibt keine automatische Ersatzwahl.

Binäre Kulturmerkmale können weiterhin über belegte Kontextregeln vergeben
werden. Damit kann eine Variante ihre Kulturvergabe ausnehmen, ohne denselben
Vorteil aus Rasse, Profession oder eigenem Erwerb zu entfernen.

Reader 7–32 erhält die alten Verträge. Historische Schema-Snapshots bleiben
unverändert; Heldendatei 6 und Paketformat 2 bleiben bestehen. Die neutralen Tests
prüfen Berechnung, Idempotenz, Ursprung, Variantenverlust und ungültige Definitionen.
