use crate::katalog::{daten_schluessel, grundoption, ref_schluessel};
use crate::{
    eingabefehler, enginefehler, referenz, Heldenentwurf, Regelpaket, WizardAenderungsfehler,
};
use heldenprogramm_contracts::{WizardPaketentscheidungDto, WizardPaketwahlgruppeDto};
use heldenprogramm_domain::{Paketwahl, Sonderfertigkeitsherkunft};
use heldenprogramm_rule_engine::{ersatzverbilligungsangebote, ist_ersatzverbilligungswahl};
use std::collections::BTreeSet;

const PFAD: &str = "/sonderfertigkeiten/ersatzverbilligung";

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
                    gruppe
                        .optionen
                        .iter()
                        .filter_map(daten_schluessel)
                        .any(|o| o == schluessel)
                        .then_some(schluessel)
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
                ursprung: ursprung.clone(),
                wahlgruppen_id: gruppe.id.clone(),
                gewaehlt: gewaehlt.into_iter().collect(),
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
        neu.push(Paketwahl {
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
