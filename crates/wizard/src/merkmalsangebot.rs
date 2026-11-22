use super::*;
use heldenprogramm_contracts::{
    WizardMerkmalsangebotDto, WizardMerkmalshinweisDto, WizardSprachbegabungDto,
};
use heldenprogramm_rule_data::{
    merkmalshinweis_ursprung, sprachbegabung, Paketoperation, RegeldatenKatalogreferenz,
    Sammlungsziel, SPRACHBEGABUNG_ID,
};
use heldenprogramm_rule_engine::{professionspaketpfad, sprachbegabung_gewaehlt};

pub(super) fn formular(
    held: &Heldenentwurf,
    paket: &Regelpaket,
) -> Option<WizardMerkmalsangebotDto> {
    let sprachbegabung = sprachbegabung(paket).map(|(_, gp)| WizardSprachbegabungDto {
        option: option(paket, Katalogart::Merkmal, SPRACHBEGABUNG_ID),
        gp,
        gewaehlt: sprachbegabung_gewaehlt(held, paket),
    });
    let mut formular = WizardMerkmalsangebotDto {
        empfohlen: Vec::new(),
        ungeeignet: Vec::new(),
        sprachbegabung,
    };
    if let Some(auswahlen) = &held.auswahlen {
        if let Some(Katalogreferenz::Aufgeloest {
            katalogart: Katalogart::Profession,
            id,
            ..
        }) = &auswahlen.profession
        {
            let basis = (Katalogart::Profession, id.clone());
            let mut pfade = vec![basis.clone()];
            for variant in &auswahlen.professionsvarianten {
                if let Katalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Professionsvariante,
                    id,
                    ..
                } = variant
                {
                    if let Some(pfad) =
                        professionspaketpfad(paket, Katalogart::Professionsvariante, id)
                            .filter(|pfad| pfad.first() == Some(&basis))
                    {
                        pfade.extend(pfad.into_iter().skip(1));
                    }
                }
            }
            let mut gesehen = BTreeSet::new();
            for (art, id) in pfade {
                if !merkmalshinweis_ursprung(paket, art, &id) || !gesehen.insert((art, id.clone()))
                {
                    continue;
                }
                let ps = if art == Katalogart::Profession {
                    &paket.kataloge.profession
                } else {
                    &paket.kataloge.professionsvariante
                };
                if let Some(p) = ps.get(&id) {
                    for op in &p.operationen {
                        let Paketoperation::ReferenzHinzufuegen { ziel, referenz } = op else {
                            continue;
                        };
                        let liste = match ziel {
                            Sammlungsziel::EmpfohleneMerkmale => &mut formular.empfohlen,
                            Sammlungsziel::UngeeigneteMerkmale => &mut formular.ungeeignet,
                            _ => continue,
                        };
                        let hinweis =
                            match referenz {
                                RegeldatenKatalogreferenz::Aufgeloest {
                                    katalogart: Katalogart::Merkmal,
                                    id,
                                } => paket.kataloge.merkmal.get(id).map(|m| {
                                    WizardMerkmalshinweisDto {
                                        id: id.clone(),
                                        anzeig_name: m.anzeig_name.clone(),
                                        definition_verfuegbar: true,
                                        quelle: p.quelle.clone(),
                                    }
                                }),
                                RegeldatenKatalogreferenz::Ausstehend {
                                    katalogart: Katalogart::Merkmal,
                                    erwartete_id: Some(id),
                                    anzeig_name: name,
                                    quelle,
                                    ..
                                } => Some(WizardMerkmalshinweisDto {
                                    id: id.clone(),
                                    anzeig_name: name.clone(),
                                    definition_verfuegbar: false,
                                    quelle: quelle.clone().unwrap_or_else(|| p.quelle.clone()),
                                }),
                                _ => None,
                            };
                        if let Some(hinweis) =
                            hinweis.filter(|h| !liste.iter().any(|m| m.id == h.id))
                        {
                            liste.push(hinweis);
                        }
                    }
                }
            }
        }
    }
    (!formular.empfohlen.is_empty()
        || !formular.ungeeignet.is_empty()
        || formular.sprachbegabung.is_some())
    .then_some(formular)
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
