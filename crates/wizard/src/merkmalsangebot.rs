use super::*;
use heldenprogramm_contracts::{
    Quellenreferenz, WizardMerkmalsangebotDto, WizardMerkmalshinweisDto, WizardSprachbegabungDto,
};
use heldenprogramm_rule_data::{
    merkmalshinweis_ursprung, sprachbegabung, Paketoperation, RegeldatenKatalogreferenz,
    Sammlungsziel, SPRACHBEGABUNG_ID,
};
use heldenprogramm_rule_engine::{
    kulturmerkmalshinweise, professionspaketpfad, sprachbegabung_gewaehlt,
};

#[cfg(test)]
#[path = "merkmalsangebot_tests.rs"]
mod tests;

pub(super) fn formular(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    ergebnisse: &[Pruefergebnis],
) -> Option<WizardMerkmalsangebotDto> {
    let sprachbegabung = sprachbegabung(paket).map(|(_, gp)| WizardSprachbegabungDto {
        option: option(paket, Katalogart::Merkmal, SPRACHBEGABUNG_ID),
        gp,
        gewaehlt: sprachbegabung_gewaehlt(held, paket),
    });
    let (merkmalskenntnisse, magische_sonderfertigkeiten) = magische_kaeufe::formular(held, paket);
    let mut formular = WizardMerkmalsangebotDto {
        frei: freie_merkmale::angebot(held, paket),
        merkmalskenntnisse,
        magische_sonderfertigkeiten,
        freigaben: katalog::freigaben_aus_ergebnissen(held, ergebnisse, "/nachteile/"),
        empfohlen: Vec::new(),
        ungeeignet: Vec::new(),
        ausgeschlossen: heldenprogramm_rule_engine::aufnahmeausschluesse(held, paket)
            .filter_map(|(_, r, q)| merkmalshinweis(paket, r, q))
            .collect(),
        sprachbegabung,
    };
    formular
        .freigaben
        .extend(katalog::freigaben_aus_ergebnissen(
            held,
            ergebnisse,
            "/vorteile/",
        ));
    for (ziel, referenz, quelle) in kulturmerkmalshinweise(held, paket) {
        if let Some(hinweis) = merkmalshinweis(paket, referenz, quelle) {
            fuege_hinweis_hinzu(&mut formular, ziel, hinweis);
        }
    }
    for (ziel, hinweis) in berufshinweise(held, paket) {
        fuege_hinweis_hinzu(&mut formular, ziel, hinweis);
    }
    let erlaubt = |id: &KatalogId| {
        !formular
            .ausgeschlossen
            .iter()
            .any(|a| heldenprogramm_rule_engine::aufnahmeausschluss_gilt(paket, &a.id, id))
    };
    formular.empfohlen.retain(|m| erlaubt(&m.id));
    formular.ungeeignet.retain(|m| erlaubt(&m.id));
    // Vor einem Schulwechsel gekaufte Merkmale müssen abwählbar bleiben.
    formular
        .frei
        .retain(|m| m.gewaehlt.is_some() || erlaubt(&m.option.id));
    (!formular.ausgeschlossen.is_empty()
        || !formular.frei.is_empty()
        || !formular.merkmalskenntnisse.is_empty()
        || !formular.magische_sonderfertigkeiten.is_empty()
        || !formular.empfohlen.is_empty()
        || !formular.ungeeignet.is_empty()
        || formular.sprachbegabung.is_some())
    .then_some(formular)
}

fn berufshinweise(
    held: &Heldenentwurf,
    paket: &Regelpaket,
) -> Vec<(Sammlungsziel, WizardMerkmalshinweisDto)> {
    let Some(auswahlen) = &held.auswahlen else {
        return vec![];
    };
    let Some(Katalogreferenz::Aufgeloest {
        katalogart: Katalogart::Profession,
        id,
        ..
    }) = &auswahlen.profession
    else {
        return vec![];
    };
    let basis = (Katalogart::Profession, id.clone());
    let varianten = auswahlen
        .professionsvarianten
        .iter()
        .filter_map(|variante| {
            let Katalogreferenz::Aufgeloest {
                katalogart: Katalogart::Professionsvariante,
                id,
                ..
            } = variante
            else {
                return None;
            };
            professionspaketpfad(paket, Katalogart::Professionsvariante, id)
                .filter(|pfad| pfad.first() == Some(&basis))
        });
    let mut gesehen = BTreeSet::new();
    let mut hinweise = Vec::<(_, _, WizardMerkmalshinweisDto)>::new();
    for pfad in std::iter::once(vec![basis.clone()]).chain(varianten) {
        for (tiefe, ursprung) in pfad.iter().enumerate() {
            let (art, id) = ursprung;
            if !gesehen.insert(ursprung.clone()) || !merkmalshinweis_ursprung(paket, *art, id) {
                continue;
            }
            let katalog = if *art == Katalogart::Profession {
                &paket.kataloge.profession
            } else {
                &paket.kataloge.professionsvariante
            };
            let Some(profil) = katalog.get(id) else {
                continue;
            };
            for op in &profil.operationen {
                let Paketoperation::ReferenzHinzufuegen { ziel, referenz } = op else {
                    continue;
                };
                if !matches!(
                    ziel,
                    Sammlungsziel::EmpfohleneMerkmale | Sammlungsziel::UngeeigneteMerkmale
                ) {
                    continue;
                }
                let Some(mut neu) = merkmalshinweis(paket, referenz, &profil.quelle) else {
                    continue;
                };
                if neu.id.as_str() == "vorurteile" && *ziel == Sammlungsziel::UngeeigneteMerkmale {
                    if let Some(namen) = profil.vorurteilsgruppen_namen() {
                        neu.anzeig_name = format!("{} (gegen {namen})", neu.anzeig_name);
                    }
                }
                let zusatz = profil.historische_ausbildung.as_ref().and_then(|r| {
                    r.regulaere_lehre
                        .as_ref()?
                        .merkmalszusatz
                        .as_ref()?
                        .get(&neu.id)
                });
                if let Some(text) = zusatz {
                    neu.anzeig_name = format!("{} ({text})", neu.anzeig_name);
                }
                let bereiche = profil
                    .historische_ausbildung
                    .as_ref()
                    .and_then(|r| r.regulaere_lehre.as_ref())
                    .and_then(|s| s.weltfremd_bereiche.as_ref())
                    .filter(|_| {
                        neu.id.as_str() == "weltfremd" && *ziel == Sammlungsziel::EmpfohleneMerkmale
                    });
                if let Some(bereiche) = bereiche {
                    neu.anzeig_name = format!("{} ({})", neu.anzeig_name, bereiche.join(" oder "));
                }
                // Nur gegenteilige Aussagen echter Vorfahren zurücknehmen.
                // Kultur und unabhängig gewählte Zweige behalten ihren Beleg.
                hinweise.retain(|(quelle, art, alt)| {
                    (art == ziel && bereiche.is_none() && zusatz.is_none())
                        || alt.id != neu.id
                        || !pfad[..tiefe].contains(quelle)
                });
                hinweise.push((ursprung.clone(), *ziel, neu));
            }
        }
    }
    hinweise
        .into_iter()
        .map(|(_, ziel, hinweis)| (ziel, hinweis))
        .collect()
}

fn merkmalshinweis(
    paket: &Regelpaket,
    referenz: &RegeldatenKatalogreferenz,
    ursprungsquelle: &Quellenreferenz,
) -> Option<WizardMerkmalshinweisDto> {
    match referenz {
        RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Merkmal,
            id,
        } => paket
            .kataloge
            .merkmal
            .get(id)
            .map(|m| WizardMerkmalshinweisDto {
                id: id.clone(),
                anzeig_name: m.anzeig_name.clone(),
                definition_verfuegbar: true,
                quelle: ursprungsquelle.clone(),
            }),
        RegeldatenKatalogreferenz::Ausstehend {
            katalogart: Katalogart::Merkmal,
            erwartete_id: Some(id),
            anzeig_name,
            quelle,
            ..
        } => Some(WizardMerkmalshinweisDto {
            id: id.clone(),
            anzeig_name: anzeig_name.clone(),
            definition_verfuegbar: false,
            quelle: quelle.clone().unwrap_or_else(|| ursprungsquelle.clone()),
        }),
        _ => None,
    }
}

fn fuege_hinweis_hinzu(
    formular: &mut WizardMerkmalsangebotDto,
    ziel: Sammlungsziel,
    hinweis: WizardMerkmalshinweisDto,
) {
    let liste = match ziel {
        Sammlungsziel::EmpfohleneMerkmale => &mut formular.empfohlen,
        Sammlungsziel::UngeeigneteMerkmale => &mut formular.ungeeignet,
        _ => return,
    };
    if let Some(vorhanden) = liste.iter_mut().find(|m| m.id == hinweis.id) {
        if !vorhanden.definition_verfuegbar && hinweis.definition_verfuegbar {
            *vorhanden = hinweis;
        }
    } else {
        liste.push(hinweis);
    }
}

pub(super) fn setze_sprachbegabung(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    gewaehlt: bool,
) -> Result<(), WizardAenderungsfehler> {
    if sprachbegabung(paket).is_none() {
        return Err(eingabefehler(
            "Sprach- und Schriftbegabung ist in diesem Regelpaket nicht verfügbar.",
            "/vorteile/begabung-sprachen-und-schriften",
        ));
    }
    if gewaehlt && sprachbegabung_gewaehlt(held, paket) {
        return Ok(());
    }
    let neue_wahl = gewaehlt
        .then(|| merkmal(paket, SPRACHBEGABUNG_ID, Merkmalsauspraegung::Boolean(true)))
        .transpose()?;
    let vorteile = held.vorteile.get_or_insert_with(Vec::new);
    vorteile.retain(|m| m.automatisch || referenz_id(&m.katalog) != Some(SPRACHBEGABUNG_ID));
    vorteile.extend(neue_wahl);
    Ok(())
}
