use super::*;

pub(super) fn talentwahlen(held: &Heldenentwurf, paket: &Regelpaket) -> Vec<Paketwahlangebot> {
    wirksame_auswahl(held, paket)
        .into_iter()
        .filter(|(art, id)| {
            *art == Katalogart::Kulturvariante
                && heldenprogramm_rule_data::kulturvarianten_wahlgruppen_gueltig(paket, id)
        })
        .flat_map(|(_, id)| {
            let ursprung = heldenreferenz_aus_index(paket, Katalogart::Kulturvariante, &id);
            paket.kataloge.kulturvariante[&id]
                .wahlgruppen
                .iter()
                .filter_map(move |gruppe| {
                    Some(Paketwahlangebot {
                        ursprung: ursprung.clone()?,
                        gruppe: gruppe.clone(),
                        titel: None,
                    })
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

pub(super) fn gepruefte_kulturvariante(paket: &Regelpaket, id: &KatalogId) -> bool {
    paket
        .referenzindex
        .kulturvariante
        .get(id)
        .and_then(|e| e.ursprungs_schema_version)
        .is_some_and(|v| v.wert() >= 24)
}

pub(super) fn gepruefter_kulturursprung(
    paket: &Regelpaket,
    art: Katalogart,
    id: &KatalogId,
) -> bool {
    match art {
        Katalogart::Kultur => paket
            .referenzindex
            .kultur
            .get(id)
            .and_then(|e| e.ursprungs_schema_version)
            .is_some_and(|v| v.wert() >= 24),
        Katalogart::Kulturvariante => gepruefte_kulturvariante(paket, id),
        _ => false,
    }
}

/// Quellenhinweise des tatsächlichen Kulturpfads, unabhängig vom Berufsangebot.
pub fn kulturmerkmalshinweise<'a>(
    held: &Heldenentwurf,
    paket: &'a Regelpaket,
) -> Vec<(
    Sammlungsziel,
    &'a RegeldatenKatalogreferenz,
    &'a Quellenreferenz,
)> {
    let Some(auswahl) = &held.auswahlen else {
        return vec![];
    };
    let Some(id) = auswahl.kultur.as_ref().and_then(heldenreferenz_id) else {
        return vec![];
    };
    let Some(kultur) = paket.kataloge.kultur.get(id) else {
        return vec![];
    };
    if !gepruefter_kulturursprung(paket, Katalogart::Kultur, id) {
        return vec![];
    }
    let kontext = Auswertungskontext {
        held,
        gewaehlt: wirksame_auswahl(held, paket),
        magiestatus: magiestatus(paket, held),
    };
    let mut ergebnis = Vec::new();
    ergebnis.extend(
        kultur
            .empfohlene_merkmale
            .iter()
            .map(|referenz| (Sammlungsziel::EmpfohleneMerkmale, referenz, &kultur.quelle)),
    );
    ergebnis.extend(
        kultur
            .ungeeignete_merkmale
            .iter()
            .map(|referenz| (Sammlungsziel::UngeeigneteMerkmale, referenz, &kultur.quelle)),
    );
    merkmalsoperationen(&mut ergebnis, &kultur.modifikationen, &kultur.quelle);
    for regel in &kultur.kontextregeln {
        if regel.status != Katalogauswahlstatus::Standard
            || !matches!(regel.regel, Regelreferenz::Aufgeloest { .. })
        {
            continue;
        }
        match pruefe_bedingung(&regel.wenn, &kontext) {
            Ok(true) => merkmalsoperationen(&mut ergebnis, &regel.dann, &regel.quelle),
            Ok(false) => merkmalsoperationen(&mut ergebnis, &regel.sonst, &regel.quelle),
            Err(_) => {}
        }
    }
    for (art, id) in &kontext.gewaehlt {
        if *art == Katalogart::Kulturvariante && gepruefte_kulturvariante(paket, id) {
            let v = &paket.kataloge.kulturvariante[id];
            merkmalsoperationen(&mut ergebnis, &v.operationen, &v.quelle);
        }
    }
    ergebnis
}

fn merkmalsoperationen<'a>(
    ergebnis: &mut Vec<(
        Sammlungsziel,
        &'a RegeldatenKatalogreferenz,
        &'a Quellenreferenz,
    )>,
    operationen: &'a [Paketoperation],
    quelle: &'a Quellenreferenz,
) {
    ergebnis.extend(operationen.iter().filter_map(|op| match op {
        Paketoperation::ReferenzHinzufuegen { ziel, referenz } if ziel.ist_merkmalshinweis() => {
            Some((*ziel, referenz, quelle))
        }
        _ => None,
    }));
}

/// Moderne Kulturvarianten sind nur in ihrem gültigen Pfad für Folgeregeln aktiv.
pub(super) fn wirksame_auswahl(
    held: &Heldenentwurf,
    paket: &Regelpaket,
) -> std::collections::BTreeSet<(Katalogart, KatalogId)> {
    let mut gewaehlt = ausgewaehlte_ids(held);
    let Some(auswahlen) = &held.auswahlen else {
        return gewaehlt;
    };
    let gepruefte = auswahlen
        .kulturvarianten
        .iter()
        .filter_map(heldenreferenz_id)
        .filter(|id| gepruefte_kulturvariante(paket, id))
        .collect::<Vec<_>>();
    if gepruefte.is_empty() {
        return gewaehlt;
    }
    let kultur = auswahlen
        .kultur
        .as_ref()
        .and_then(heldenreferenz_id)
        .and_then(|id| paket.kataloge.kultur.get(id));
    let magiestatus = magiestatus(paket, held);
    for id in &gepruefte {
        let zugeordnet = kultur.is_some_and(|k| {
            let Some(variante) = paket.kataloge.kulturvariante.get(*id) else {
                return false;
            };
            variante.basis_id == k.id
                && k.varianten.contains(id)
                && gepruefte.iter().filter(|andere| *andere == id).count() == 1
                && k.variantenwahlgruppen.iter().all(|gruppe| {
                    !gruppe.optionen.contains(*id)
                        || auswahlen
                            .kulturvarianten
                            .iter()
                            .filter_map(heldenreferenz_id)
                            .filter(|id| gruppe.optionen.contains(*id))
                            .count()
                            <= usize::from(gruppe.maximum)
                })
                && !auswahlen
                    .kulturvarianten
                    .iter()
                    .filter_map(heldenreferenz_id)
                    .any(|andere| {
                        andere != *id
                            && paket
                                .kataloge
                                .kulturvariante
                                .get(andere)
                                .is_some_and(|andere| {
                                    variante.kombinationsstatus == Kombinationsstatus::Verboten
                                        && variante.konflikte.contains(&andere.id)
                                        || andere.kombinationsstatus == Kombinationsstatus::Verboten
                                            && andere.konflikte.contains(*id)
                                })
                    })
        });
        if !zugeordnet {
            gewaehlt.remove(&(Katalogart::Kulturvariante, (*id).clone()));
        }
    }
    loop {
        let kontext = Auswertungskontext {
            held,
            gewaehlt,
            magiestatus,
        };
        let unwirksam = gepruefte
            .iter()
            .filter(|id| {
                kontext
                    .gewaehlt
                    .contains(&(Katalogart::Kulturvariante, (**id).clone()))
            })
            .filter(|id| {
                paket.kataloge.kulturvariante[**id]
                    .voraussetzungen
                    .iter()
                    .any(|b| pruefe_bedingung(b, &kontext) != Ok(true))
            })
            .collect::<Vec<_>>();
        gewaehlt = kontext.gewaehlt;
        if unwirksam.is_empty() {
            return gewaehlt;
        }
        for id in unwirksam {
            gewaehlt.remove(&(Katalogart::Kulturvariante, (**id).clone()));
        }
    }
}

/// Eine Ersetzung behält die Gruppen-ID und den Ursprung der Grundkultur.
/// Eine bedingte Kulturwahl mit null Punkten trägt in diesem Zweig
/// nichts bei. Ältere Quellen behalten ihre bisherige Wahlpflicht.
pub(super) fn wahl_entfaellt(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    ursprung: &KatalogId,
    gruppe: &Wahlgruppe,
) -> bool {
    if paket.manifest.schema_version.wert() < 39
        || !matches!(gruppe.wert_je_wahl, Wertausdruck::Wenn { .. })
        || paket
            .referenzindex
            .kultur
            .get(ursprung)
            .and_then(|i| i.ursprungs_schema_version)
            .is_none_or(|v| v.wert() < 39)
    {
        return false;
    }
    let kontext = Auswertungskontext {
        held,
        gewaehlt: wirksame_auswahl(held, paket),
        magiestatus: magiestatus(paket, held),
    };
    matches!(
        werte_ausdruck_aus(&gruppe.wert_je_wahl, &kontext),
        Ok(Ausdruckswert::Zahl(0.0))
    )
}

/// Mehrere aktive Ersetzungen sind ein Konflikt und vergeben keine Werte.
pub(super) fn kulturwahlgruppe<'a>(
    held: &Heldenentwurf,
    paket: &'a Regelpaket,
    basis: &'a Wahlgruppe,
) -> Option<&'a Wahlgruppe> {
    let mut ersatz = None;
    for (art, id) in wirksame_auswahl(held, paket) {
        if art != Katalogart::Kulturvariante
            || !heldenprogramm_rule_data::kulturvarianten_wahlgruppen_gueltig(paket, &id)
        {
            continue;
        }
        for gruppe in &paket.kataloge.kulturvariante[&id].ersetzte_kulturwahlgruppen {
            if gruppe.id == basis.id {
                if ersatz.is_some() {
                    return None;
                }
                ersatz = Some(gruppe);
            }
        }
    }
    Some(ersatz.unwrap_or(basis))
}
