use crate::katalog::{daten_schluessel, grundoption, ref_schluessel};
use crate::{
    eingabefehler, enginefehler, referenz, Heldenentwurf, Regelpaket, WizardAenderungsfehler,
};
use heldenprogramm_contracts::{
    WizardPaketentscheidungDto, WizardPaketwahlgruppeDto, WizardSonderfertigkeitsvarianteDto,
};
use heldenprogramm_domain::{
    KatalogId, Katalogart, Katalogreferenz, Paketwahl, Sonderfertigkeitsherkunft,
};
use heldenprogramm_rule_engine::{ersatzverbilligungsangebote, ist_ersatzverbilligungswahl};
use std::collections::BTreeSet;

const PFAD: &str = "/sonderfertigkeiten/ersatzverbilligung";

fn variantenreferenz(
    paket: &Regelpaket,
    parent: &KatalogId,
    id: &KatalogId,
) -> Option<Katalogreferenz> {
    let definition = paket.kataloge.sonderfertigkeit.get(parent)?;
    if !definition.exklusive_variantenwahl {
        return None;
    }
    let variante = definition.varianten.iter().find(|v| &v.id == id)?;
    let index = paket.referenzindex.sonderfertigkeit.get(parent)?;
    Some(Katalogreferenz::Aufgeloest {
        katalogart: Katalogart::Sonderfertigkeit,
        id: variante.id.clone(),
        anzeig_name: variante.anzeig_name.clone(),
        katalogversion: index.katalogversion.clone(),
        quelle: variante.quelle.clone(),
    })
}

pub(super) fn formular(held: &Heldenentwurf, paket: &Regelpaket) -> Vec<WizardPaketwahlgruppeDto> {
    ersatzverbilligungsangebote(held, paket)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|angebot| {
            let ursprung = ref_schluessel(&angebot.ursprung)?;
            let gruppe = angebot.gruppe;
            let mut passende_wahlen =
                held.auswahlen
                    .iter()
                    .flat_map(|a| &a.paketwahlen)
                    .filter(|wahl| {
                        wahl.wahlgruppen_id == gruppe.id
                            && ref_schluessel(&wahl.ursprung).as_ref() == Some(&ursprung)
                    });
            let gewaehlt = passende_wahlen
                .next()
                .filter(|wahl| wahl.punkteverteilung.is_none() && passende_wahlen.next().is_none())
                .and_then(|wahl| {
                    let [ziel] = wahl.gewaehlt.as_slice() else {
                        return None;
                    };
                    let schluessel = ref_schluessel(ziel)?;
                    let variante = match &wahl.sonderfertigkeitsvariante {
                        None => None,
                        Some(referenz) => {
                            let key = ref_schluessel(referenz)?;
                            if variantenreferenz(paket, &schluessel.id, &key.id).as_ref()
                                != Some(referenz)
                            {
                                return None;
                            }
                            Some(key.id)
                        }
                    };
                    gruppe
                        .optionen
                        .iter()
                        .filter_map(daten_schluessel)
                        .any(|o| o == schluessel)
                        .then_some((schluessel, variante))
                });
            let beleg = gruppe
                .id
                .as_str()
                .strip_prefix("sf-ersatzverbilligung-")
                .map(|quelle| format!("ersatzverbilligung:{}:{quelle}", ursprung.id.as_str()));
            let optionen = gruppe
                .optionen
                .iter()
                .filter_map(daten_schluessel)
                .filter_map(|key| grundoption(paket, key))
                .map(|mut option| {
                    if let Some(definition) = paket
                        .kataloge
                        .sonderfertigkeit
                        .get(&option.schluessel.id)
                        .filter(|d| d.exklusive_variantenwahl)
                    {
                        option.sonderfertigkeitsvarianten = definition
                            .varianten
                            .iter()
                            .map(|v| WizardSonderfertigkeitsvarianteDto {
                                id: v.id.clone(),
                                anzeig_name: v.anzeig_name.clone(),
                            })
                            .collect();
                    }
                    if let Some(sf) = held.sonderfertigkeiten.iter().find(|sf| {
                        !sf.erworben
                            && sf.herkunft == Sonderfertigkeitsherkunft::Kultur
                            && ref_schluessel(&sf.katalog).as_ref() == Some(&option.schluessel)
                            && beleg.as_deref().is_some_and(|beleg| {
                                sf.rabattquellen.iter().any(|r| r.as_str() == beleg)
                            })
                    }) {
                        let preis = sf.effektive_gp_kosten.map_or_else(
                            || format!("{} AP", sf.effektive_ap_kosten),
                            |gp| format!("{gp} GP / {} AP", sf.effektive_ap_kosten),
                        );
                        option
                            .gruende
                            .push(format!("Mit Ersatzverbilligung: {preis}"));
                    }
                    option
                })
                .collect();
            let aktuelle_wahl = WizardPaketentscheidungDto {
                sonderfertigkeitsvariante: gewaehlt
                    .as_ref()
                    .and_then(|(_, variante)| variante.clone()),
                ursprung: ursprung.clone(),
                wahlgruppen_id: gruppe.id.clone(),
                gewaehlt: gewaehlt.into_iter().map(|(key, _)| key).collect(),
                punkteverteilung: None,
            };
            Some(WizardPaketwahlgruppeDto {
                ursprung,
                titel: angebot.titel.unwrap_or_else(|| "Ersatzverbilligung".into()),
                id: gruppe.id,
                minimum: gruppe.minimum,
                maximum: gruppe.maximum,
                verschieden: gruppe.verschieden,
                punktebudget: None,
                maximum_pro_option: None,
                optionen,
                aktuelle_wahl,
            })
        })
        .collect()
}

pub(super) fn setze_wahlen(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    wahlen: Vec<WizardPaketentscheidungDto>,
) -> Result<(), WizardAenderungsfehler> {
    if wahlen.is_empty() {
        return Ok(());
    }
    let angebote = ersatzverbilligungsangebote(held, paket).map_err(enginefehler)?;
    let mut gesehen = BTreeSet::new();
    let mut neu = Vec::new();
    for wahl in wahlen {
        if !gesehen.insert((wahl.ursprung.clone(), wahl.wahlgruppen_id.clone())) {
            return Err(eingabefehler(
                "Eine Ersatzverbilligung wurde mehrfach angegeben.",
                PFAD,
            ));
        }
        let angebot = angebote
            .iter()
            .find(|angebot| {
                ref_schluessel(&angebot.ursprung).as_ref() == Some(&wahl.ursprung)
                    && angebot.gruppe.id == wahl.wahlgruppen_id
            })
            .ok_or_else(|| eingabefehler("Diese Ersatzverbilligung ist nicht verfügbar.", PFAD))?;
        if wahl.punkteverteilung.is_some() || wahl.gewaehlt.len() > 1 {
            return Err(eingabefehler(
                "Wähle genau eine Ersatzfertigkeit oder leere die Auswahl.",
                PFAD,
            ));
        }
        let gewaehlt = wahl
            .gewaehlt
            .iter()
            .map(|key| {
                if !angebot
                    .gruppe
                    .optionen
                    .iter()
                    .filter_map(daten_schluessel)
                    .any(|o| o == *key)
                {
                    return Err(eingabefehler(
                        "Diese Sonderfertigkeit ist als Ersatz nicht verfügbar.",
                        PFAD,
                    ));
                }
                referenz(paket, key.katalogart, key.id.as_str())
            })
            .collect::<Result<_, _>>()?;
        let sonderfertigkeitsvariante = wahl
            .sonderfertigkeitsvariante
            .as_ref()
            .map(|id| {
                wahl.gewaehlt
                    .first()
                    .and_then(|ziel| variantenreferenz(paket, &ziel.id, id))
                    .ok_or_else(|| {
                        eingabefehler(
                            "Diese Ausprägung gehört nicht zur gewählten Ersatzfertigkeit.",
                            PFAD,
                        )
                    })
            })
            .transpose()?;
        neu.push(Paketwahl {
            sonderfertigkeitsvariante,
            ursprung: angebot.ursprung.clone(),
            wahlgruppen_id: wahl.wahlgruppen_id,
            gewaehlt,
            punkteverteilung: None,
        });
    }
    let wahlen = &mut held
        .auswahlen
        .as_mut()
        .ok_or_else(|| eingabefehler("Zuerst eine Kultur wählen.", PFAD))?
        .paketwahlen;
    for wahl in neu {
        let ursprung = ref_schluessel(&wahl.ursprung);
        let ist_slot = |alt: &Paketwahl| {
            ist_ersatzverbilligungswahl(alt)
                && alt.wahlgruppen_id == wahl.wahlgruppen_id
                && ref_schluessel(&alt.ursprung) == ursprung
        };
        if !wahl.gewaehlt.is_empty() && wahlen.iter().filter(|alt| ist_slot(alt)).eq([&wahl]) {
            continue;
        }
        wahlen.retain(|alt| !ist_slot(alt));
        if !wahl.gewaehlt.is_empty() {
            wahlen.push(wahl);
        }
    }
    Ok(())
}
