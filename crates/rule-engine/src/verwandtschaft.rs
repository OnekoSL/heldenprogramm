//! Gemeinsame, stufenabhängige Lernkosten für verwandte Formeln.
use super::*;

pub(super) struct Lernverlauf {
    grenze: i32,
    ermaessigt: Steigerungsspalte,
    pub(super) naechste: Steigerungsspalte,
}

impl Lernverlauf {
    pub(super) fn talent(grenze: i32, regulaer: Steigerungsspalte) -> Self {
        Self {
            grenze,
            ermaessigt: sonderfertigkeiten::verschiebe_spalte(regulaer, -1),
            naechste: regulaer,
        }
    }
    pub(super) fn spalte(&self, ziel: i32, regulaer: Steigerungsspalte) -> Steigerungsspalte {
        if ziel <= self.grenze {
            self.ermaessigt
        } else {
            regulaer
        }
    }
}

fn hexalogien<'a>(
    h: &Heldenentwurf,
    p: &'a Regelpaket,
) -> Option<&'a [Vec<RegeldatenKatalogreferenz>]> {
    let wahl = h
        .ausbildungszeit
        .as_ref()
        .filter(|w| w.hexalogien_anwenden == Some(true))?;
    let (profil, regel) = historische_ausbildung::profil(h, p)?;
    (wahl.profil == profil.id).then_some(regel.konzil.as_ref()?.hexalogien.as_slice())
}

pub(super) fn kostenverlauf(h: &Heldenentwurf, p: &Regelpaket) -> BTreeMap<KatalogId, Lernverlauf> {
    let mut kosten = BTreeMap::new();
    let Some(zauber) = &h.zauber else {
        return kosten;
    };
    let (gruppen, hex) = if let Some(w) = wandelschule::regel(h, p) {
        (vec![w.formen.as_slice()], false)
    } else if let Some(gruppen) = hexalogien(h, p) {
        (gruppen.iter().map(Vec::as_slice).collect(), true)
    } else {
        return kosten;
    };
    let spalten = merkmalbindungen::Lernspalten::neu(h, p);
    for gruppe in gruppen {
        let mut formen = gruppe
            .iter()
            .filter_map(regeldatenreferenz_id)
            .filter_map(|id| {
                let z = zauber.get(id)?;
                if hex && !z.aktiviert {
                    return None;
                }
                Some((id, z, magische_ausbildung::zauberziel(z)?))
            })
            .collect::<Vec<_>>();
        let mut grenze = formen
            .iter()
            .filter_map(|(_, z, _)| z.startwert_aus_paketen)
            .max()
            .unwrap_or_default();
        let maximum = formen
            .iter()
            .map(|(_, _, ziel)| *ziel)
            .max()
            .unwrap_or(grenze);
        if hex {
            // Der Entwurf enthält Ziele, keine zeitliche Reihenfolge der Käufe.
            // Zuerst eine Leitformel bis zum höchsten Ziel lernen. Bei Gleichstand
            // entscheiden der Startwert und zuletzt die Reihenfolge im Lehrplan.
            formen.sort_by_key(|(_, z, ziel)| {
                std::cmp::Reverse((*ziel, z.startwert_aus_paketen.unwrap_or_default()))
            });
        }
        for (id, z, ziel) in formen {
            let Some(spruch) = p.kataloge.zauber.get(id) else {
                continue;
            };
            if !hex || !spalten.gegenelement(spruch) {
                if let Some(ermaessigt) = spalten.mit_modifikator(z, spruch, -1) {
                    let naechste = if ziel < maximum {
                        ermaessigt
                    } else {
                        z.effektive_steigerungsspalte
                    };
                    kosten.insert(
                        id.clone(),
                        Lernverlauf {
                            grenze,
                            ermaessigt,
                            naechste,
                        },
                    );
                }
            }
            grenze = grenze.max(ziel);
        }
    }
    kosten
}

/// Bereits gewählte Zusatzformeln behalten den Preis ihres Einstiegs.
/// Für eine neue Aktivierung zählt der bisher höchste positive Zauberwert.
pub(super) fn aktivierungsspalte(
    h: &Heldenentwurf,
    p: &Regelpaket,
    spalten: &merkmalbindungen::Lernspalten<'_>,
    z: &Zauberzustand,
    spruch: &Zaubereintrag,
) -> Option<Steigerungsspalte> {
    let regulaer = spalten.spalte(z, spruch)?;
    let Some(gruppe) = hexalogien(h, p).and_then(|gruppen| {
        gruppen
            .iter()
            .find(|g| wandelschule::enthaelt(g, &spruch.id))
    }) else {
        return Some(regulaer);
    };
    let Some(zauber) = &h.zauber else {
        return Some(regulaer);
    };
    if zauber.contains_key(&spruch.id) {
        return Some(
            kostenverlauf(h, p)
                .get(&spruch.id)
                .map_or(regulaer, |k| k.spalte(1, regulaer)),
        );
    }
    if !spalten.gegenelement(spruch)
        && gruppe
            .iter()
            .filter_map(regeldatenreferenz_id)
            .filter_map(|id| zauber.get(id))
            .any(|a| a.aktiviert && magische_ausbildung::zauberziel(a).is_some_and(|wert| wert > 0))
    {
        spalten.mit_modifikator(z, spruch, -1)
    } else {
        Some(regulaer)
    }
}
