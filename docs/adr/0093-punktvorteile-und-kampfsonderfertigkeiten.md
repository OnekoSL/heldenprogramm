# 0093 Punktvorteile und Kampfsonderfertigkeiten

Angenommen am 20. Dezember 2026 mit Regeldatenschema 75.

## Anlass

Das [Kampfseminar Andergast](../plans/andergast.md) verbilligt eine
Kampfsonderfertigkeit mit einer Voraussetzung am abgeleiteten Paradewert.
Zwei empfohlene Vorteile verändern Grundwerte abhängig von der gewählten
Punktzahl. Für eine Kultur stimmen Vergabe und Verbilligung derselben
Geländekunde überein.

## Entscheidung

- `pa-basis` liest den berechneten Grundwert. In der Vorschau vor der
  ersten vollständigen Berechnung wird er aus den aktuellen Eigenschaften
  bestimmt. Ein Waffentalent oder ein Stilbonus darf die Schwelle nicht
  erfüllen. Erwerb und Einsetzbarkeit bleiben getrennt.
- `ausdauer-pro-punkt` und `lebensenergie-pro-punkt` beschreiben die
  Auswirkung einer Punktewahl unabhängig von ihrer GP-Formel. Die
  Erschöpfungsschwelle ergibt sich aus der aktuellen KO und den gekauften
  Punkten ab `erschoepfung_ab`. Vorschau und Druck verwenden dieselbe
  Berechnung. Ohne wirksamen Vorteil ändert sich kein Grundwert.
- Eine fest gebundene Variante darf bei Übereinstimmung von Kulturbonus
  und automatischer Vergabe einen Ersatzrabatt auslösen. Der Schlüssel
  enthält die Variante. Eine andere Variante der gleichen Fertigkeit
  löst keinen Ersatz aus. Die Ausnahmeregel für feste Varianten gilt
  nur ohne eigenen Sonderpreis.
- Eine verbilligte Kampfsonderfertigkeit ohne weitere Parameter nutzt
  dieselbe Kaufentscheidung wie die bestehenden Rabatte. Die ausgewählte
  Ersatzverbilligung kann einen eindeutigen Talentmindestwert anfordern.
  Der Assistent bietet die fehlenden Schritte bis zu dieser Grenze an.
  Der Lernweg kostet reguläre Start-AP.
- Das Regelpaket legt die verfügbaren Ersatzziele fest. Die Gruppe
  entscheidet über die Passung. Die gewählte Ersatzverbilligung und
  ein späterer Kauf bleiben getrennt gespeichert.

## Folgen

Das Heldenformat bleibt bei Version 6. Alte Regelpakete behalten ihre
bisherigen Grenzen und Varianten. Die Schematests prüfen gültige und
ungültige Ausdrücke und Punktwirkungen. Die private Einzelabnahme
prüft beide Stile und die PA-Basis unmittelbar unter und an der Schwelle.
