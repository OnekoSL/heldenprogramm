use super::*;
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paketliturgie {
    pub liturgie: Katalogreferenz,
    pub ursprung: Katalogreferenz,
    /// Eine Lernverbilligung ist noch kein Erwerb.
    pub verbilligt: bool,
}

/// Enthaltene und verbilligte Liturgien der aktuell gewählten Weihe und ihrer Berufsprofile.
pub fn paketliturgien(held: &Heldenentwurf, paket: &Regelpaket) -> Vec<Paketliturgie> {
    let Some(weihe) = paketweihe(held, paket)
        .as_ref()
        .and_then(heldenreferenz_id)
        .and_then(|id| paket.kataloge.weihe.get(id))
    else {
        return Vec::new();
    };
    let Some(auswahlen) = &held.auswahlen else {
        return Vec::new();
    };
    let mut liturgien = BTreeMap::<KatalogId, Paketliturgie>::new();
    for (ursprung, beruf) in aktive_professionspakete(auswahlen, paket) {
        let Some(liturgiepaket) = &beruf.liturgiepaket else {
            continue;
        };
        let weihe_passt = matches!(&liturgiepaket.weihe, RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Weihe, id,
        } if id == &weihe.id);
        let kenntnis_passt = matches!(&liturgiepaket.liturgiekenntnis.referenz,
            RegeldatenKatalogreferenz::Aufgeloest { katalogart: Katalogart::Fertigkeit, id }
                if Some(id) == regeldatenreferenz_id(&weihe.liturgiekenntnis));
        if !weihe_passt || !kenntnis_passt {
            continue;
        }
        for (verbilligt, werte) in [
            (false, &liturgiepaket.liturgien),
            (true, &liturgiepaket.verbilligte_liturgien),
        ] {
            for wert in werte {
                let Ok(ids) = liturgie_ids(wert, |gruppe| {
                    auswahlen
                        .paketwahlen
                        .iter()
                        .find(|wahl| wahl.ursprung == ursprung && &wahl.wahlgruppen_id == gruppe)
                        .cloned()
                }) else {
                    continue;
                };
                for id in ids {
                    if !zugelassen(paket, &id, Some(weihe))
                        || liturgien
                            .get(&id)
                            .is_some_and(|vorhanden| verbilligt || !vorhanden.verbilligt)
                    {
                        continue;
                    }
                    if let Some(liturgie) =
                        heldenreferenz_aus_index(paket, Katalogart::Liturgie, &id)
                    {
                        liturgien.insert(
                            id,
                            Paketliturgie {
                                liturgie,
                                ursprung: ursprung.clone(),
                                verbilligt,
                            },
                        );
                    }
                }
            }
        }
    }
    liturgien.into_values().collect()
}

fn aktive_professionspakete<'a>(
    auswahlen: &Auswahlen,
    paket: &'a Regelpaket,
) -> Vec<(Katalogreferenz, &'a Professionseintrag)> {
    let Some(basisreferenz) = &auswahlen.profession else {
        return Vec::new();
    };
    let Some(basis) = heldenreferenz_id(basisreferenz) else {
        return Vec::new();
    };
    let mut profile = Vec::new();
    if let Some(beruf) = paket.kataloge.profession.get(basis) {
        profile.push((basisreferenz.clone(), beruf));
    }
    let aktivierte_varianten: BTreeSet<_> = auswahlen
        .professionsvarianten
        .iter()
        .filter_map(|referenz| {
            let id = heldenreferenz_id(referenz)?;
            (heldenreferenz_aus_index(paket, Katalogart::Professionsvariante, id).as_ref()
                == Some(referenz))
            .then_some(id.clone())
        })
        .collect();
    let mut gesehen = BTreeSet::new();
    for referenz in
        professionspfad::sortierte_professionsvarianten(&auswahlen.professionsvarianten, paket)
    {
        let Some(id) = heldenreferenz_id(&referenz) else {
            continue;
        };
        if heldenreferenz_aus_index(paket, Katalogart::Professionsvariante, id).as_ref()
            != Some(&referenz)
            || !gesehen.insert(id.clone())
        {
            continue;
        }
        if professionspaketpfad(paket, Katalogart::Professionsvariante, id).is_some_and(|pfad| {
            pfad.first().is_some_and(|(_, wurzel)| wurzel == basis)
                && pfad
                    .iter()
                    .skip(1)
                    .all(|(_, id)| aktivierte_varianten.contains(id))
        }) {
            profile.push((referenz.clone(), &paket.kataloge.professionsvariante[id]));
        }
    }
    profile
}

pub(super) fn zugelassen(paket: &Regelpaket, id: &KatalogId, weihe: Option<&Weiheeintrag>) -> bool {
    paket
        .kataloge
        .liturgie
        .get(id)
        .is_some_and(|eintrag| weihe.is_some_and(|weihe| eintrag.zugang.erlaubt_fuer(weihe)))
}

pub(super) enum Liturgiewahlfehler {
    Referenz,
    Wahl,
}

pub(super) fn liturgie_ids(
    wert: &ReferenzOderWahlgruppe,
    finde_wahl: impl FnOnce(&KatalogId) -> Option<Paketwahl>,
) -> Result<Vec<KatalogId>, Liturgiewahlfehler> {
    match wert {
        ReferenzOderWahlgruppe::Referenz {
            referenz:
                RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Liturgie,
                    id,
                },
        } => Ok(vec![id.clone()]),
        ReferenzOderWahlgruppe::Referenz { .. } => Err(Liturgiewahlfehler::Referenz),
        ReferenzOderWahlgruppe::Wahl { gruppe } => {
            let wahl = finde_wahl(&gruppe.id);
            let gewaehlt = wahl
                .as_ref()
                .map_or(&[][..], |wahl| wahl.gewaehlt.as_slice());
            let ids = gewaehlt
                .iter()
                .map(|referenz| match referenz {
                    Katalogreferenz::Aufgeloest {
                        katalogart: Katalogart::Liturgie,
                        id,
                        ..
                    } => Ok(id.clone()),
                    _ => Err(Liturgiewahlfehler::Wahl),
                })
                .collect::<Result<Vec<_>, _>>()?;
            if ids.len() < usize::from(gruppe.minimum)
                || ids.len() > usize::from(gruppe.maximum)
                || (gruppe.verschieden && ids.iter().collect::<BTreeSet<_>>().len() != ids.len())
                || !ids.iter().all(|id| {
                    gruppe.optionen.iter().any(|option| {
                        matches!(option, RegeldatenKatalogreferenz::Aufgeloest {
                        katalogart: Katalogart::Liturgie, id: option_id
                    } if option_id == id)
                    })
                })
            {
                return Err(Liturgiewahlfehler::Wahl);
            }
            Ok(ids)
        }
    }
}
