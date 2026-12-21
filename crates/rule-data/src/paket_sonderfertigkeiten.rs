use super::*;

/// Gemeinsame Herkunftsprojektion für Strukturprüfung und Paketauflösung.
pub struct Paketsonderfertigkeitsursprung<'a> {
    pub art: Katalogart,
    pub id: &'a KatalogId,
    pub operationen: Vec<&'a Paketoperation>,
    pub schema_version: Option<Schemaversion>,
}

pub fn paketsonderfertigkeitsurspruenge(
    paket: &Regelpaket,
) -> Vec<Paketsonderfertigkeitsursprung<'_>> {
    let mut urspruenge = Vec::new();
    for (id, rasse) in &paket.kataloge.rasse {
        urspruenge.push(Paketsonderfertigkeitsursprung {
            art: Katalogart::Rasse,
            id,
            operationen: rasse
                .besonderheiten
                .iter()
                .flat_map(|regel| regel.dann.iter().chain(&regel.sonst))
                .collect(),
            schema_version: paket
                .referenzindex
                .rasse
                .get(id)
                .and_then(|i| i.ursprungs_schema_version),
        });
    }
    for (id, variante) in &paket.kataloge.rassenvariante {
        urspruenge.push(Paketsonderfertigkeitsursprung {
            art: Katalogart::Rassenvariante,
            id,
            operationen: variante.operationen.iter().collect(),
            schema_version: paket
                .referenzindex
                .rassenvariante
                .get(id)
                .and_then(|i| i.ursprungs_schema_version),
        });
    }
    for (id, kultur) in &paket.kataloge.kultur {
        urspruenge.push(Paketsonderfertigkeitsursprung {
            art: Katalogart::Kultur,
            id,
            operationen: kultur
                .modifikationen
                .iter()
                .chain(
                    kultur
                        .kontextregeln
                        .iter()
                        .flat_map(|r| r.dann.iter().chain(&r.sonst)),
                )
                .collect(),
            schema_version: paket
                .referenzindex
                .kultur
                .get(id)
                .and_then(|i| i.ursprungs_schema_version),
        });
    }
    for (id, variante) in &paket.kataloge.kulturvariante {
        urspruenge.push(Paketsonderfertigkeitsursprung {
            art: Katalogart::Kulturvariante,
            id,
            operationen: variante.operationen.iter().collect(),
            schema_version: paket
                .referenzindex
                .kulturvariante
                .get(id)
                .and_then(|i| i.ursprungs_schema_version),
        });
    }
    for (art, katalog, index) in [
        (
            Katalogart::Profession,
            &paket.kataloge.profession,
            &paket.referenzindex.profession,
        ),
        (
            Katalogart::Professionsvariante,
            &paket.kataloge.professionsvariante,
            &paket.referenzindex.professionsvariante,
        ),
    ] {
        for (id, profession) in katalog {
            urspruenge.push(Paketsonderfertigkeitsursprung {
                art,
                id,
                operationen: profession
                    .operationen
                    .iter()
                    .chain(
                        profession
                            .kontextregeln
                            .iter()
                            .flat_map(|r| r.dann.iter().chain(&r.sonst)),
                    )
                    .collect(),
                schema_version: index.get(id).and_then(|i| i.ursprungs_schema_version),
            });
        }
    }
    urspruenge
}

/// Nur echte Vorfahren sind zulässige Ziele; Geschwister und fremde Stämme nicht.
pub fn paketsonderfertigkeitsvorgaenger(
    paket: &Regelpaket,
    art: Katalogart,
    id: &KatalogId,
) -> Vec<(Katalogart, KatalogId)> {
    match art {
        Katalogart::Rassenvariante => paket
            .kataloge
            .rassenvariante
            .get(id)
            .filter(|v| paket.kataloge.rasse.contains_key(&v.basis_id))
            .map(|v| vec![(Katalogart::Rasse, v.basis_id.clone())])
            .unwrap_or_default(),
        Katalogart::Kulturvariante => paket
            .kataloge
            .kulturvariante
            .get(id)
            .filter(|v| paket.kataloge.kultur.contains_key(&v.basis_id))
            .map(|v| vec![(Katalogart::Kultur, v.basis_id.clone())])
            .unwrap_or_default(),
        Katalogart::Professionsvariante => {
            let mut gesehen = BTreeSet::from([(art, id.clone())]);
            let mut aktuell = id;
            let mut vorfahren = Vec::new();
            loop {
                let Some(RegeldatenKatalogreferenz::Aufgeloest { katalogart, id }) = paket
                    .kataloge
                    .professionsvariante
                    .get(aktuell)
                    .and_then(|p| p.basisreferenz.as_ref())
                else {
                    return Vec::new();
                };
                if !gesehen.insert((*katalogart, id.clone())) {
                    return Vec::new();
                }
                vorfahren.push((*katalogart, id.clone()));
                match katalogart {
                    Katalogart::Profession if paket.kataloge.profession.contains_key(id) => {
                        return vorfahren
                    }
                    Katalogart::Professionsvariante => aktuell = id,
                    _ => return Vec::new(),
                }
            }
        }
        _ => Vec::new(),
    }
}

pub(crate) fn pruefe_ersetzungen(
    paket: &Regelpaket,
    probleme: &mut Vec<crate::validation::Regeldatenproblem>,
) {
    for (id, sf) in &paket.kataloge.sonderfertigkeit {
        if sf.freie_auspraegung.is_some() || sf.reisebeleg_erlaubt {
            let quelle = sf.quelle.clone();
            let pfad = format!("/kataloge/sonderfertigkeit/{}", id.as_str());
            let version_ok = paket.manifest.schema_version.wert() >= 14
                && paket
                    .referenzindex
                    .sonderfertigkeit
                    .get(id)
                    .and_then(|i| i.ursprungs_schema_version)
                    .is_some_and(|v| v.wert() >= 14);
            if !version_ok
                || sf
                    .freie_auspraegung
                    .as_ref()
                    .is_some_and(|s| s.trim().is_empty())
                || (sf.reisebeleg_erlaubt && sf.aufenthalt_monate.is_none())
            {
                probleme.push(crate::validation::Regeldatenproblem {
                    code: heldenprogramm_domain::Pruefcode::neu("SF_PARAMETERDEFINITION_UNGUELTIG").unwrap(),
                    pfad: heldenprogramm_domain::Pruefpfad::neu(pfad).unwrap(), quelle,
                    meldung: "Benannte Ausprägungen und Reisebelege benötigen gültige SF-Daten mit Schema 14.".into(),
                });
            }
        }
    }
    let urspruenge = paketsonderfertigkeitsurspruenge(paket);
    for ursprung in &urspruenge {
        let art = serde_json::to_value(ursprung.art).expect("Katalogart");
        let pfad = format!(
            "/kataloge/{}/{}",
            art.as_str().unwrap(),
            ursprung.id.as_str()
        );
        crate::validation::pruefe_sf_vergaben(
            ursprung.operationen.iter().copied(),
            &pfad,
            paket,
            probleme,
        );
        let mut ziele = BTreeSet::new();
        for operation in &ursprung.operationen {
            if ursprung.schema_version.is_none_or(|v| v.wert() < 77)
                || paket.manifest.schema_version.wert() < 77
            {
                let quelle = match operation {
                    Paketoperation::SonderfertigkeitAlternative {
                        optionen, quelle, ..
                    } if optionen.iter().any(|o| {
                        matches!(o.variante, Sonderfertigkeitsparameterbindung::OhneParameter)
                    }) =>
                    {
                        Some(quelle)
                    }
                    Paketoperation::SonderfertigkeitVergeben {
                        variante: Sonderfertigkeitsparameterbindung::OhneParameter,
                        quelle,
                        ..
                    }
                    | Paketoperation::SonderfertigkeitErsetzen {
                        variante: Sonderfertigkeitsparameterbindung::OhneParameter,
                        quelle,
                        ..
                    } => Some(quelle),
                    _ => None,
                };
                if let Some(quelle) = quelle {
                    probleme.push(crate::validation::Regeldatenproblem {
                        code: heldenprogramm_domain::Pruefcode::neu("SF_OHNE_PARAMETER_SCHEMA_UNGUELTIG").unwrap(),
                        pfad: heldenprogramm_domain::Pruefpfad::neu(pfad.clone()).unwrap(),
                        quelle: quelle.clone(), meldung: "Eine Bindung ohne Parameter benötigt Schema 77 im Quelldokument und Paket.".into(),
                    });
                }
            }
            if let Paketoperation::SonderfertigkeitAlternative { quelle, .. }
            | Paketoperation::SonderfertigkeitVergeben {
                variante: Sonderfertigkeitsparameterbindung::Benannt,
                quelle,
                ..
            }
            | Paketoperation::SonderfertigkeitErsetzen {
                variante: Sonderfertigkeitsparameterbindung::Benannt,
                quelle,
                ..
            } = operation
            {
                if ursprung.schema_version.is_none_or(|v| v.wert() < 14)
                    || paket.manifest.schema_version.wert() < 14
                {
                    probleme.push(crate::validation::Regeldatenproblem {
                        code: heldenprogramm_domain::Pruefcode::neu("SF_ALTERNATIVE_SCHEMA_UNGUELTIG").unwrap(),
                        pfad: heldenprogramm_domain::Pruefpfad::neu(pfad.clone()).unwrap(),
                        quelle: quelle.clone(), meldung: "SF-Alternativen und benannte Bindungen benötigen Schema 14 im Quelldokument und Paket.".into(),
                    });
                }
            }
            if let Paketoperation::SonderfertigkeitVergeben {
                variante: Sonderfertigkeitsparameterbindung::Kontextauswahl { .. },
                quelle,
                ..
            }
            | Paketoperation::SonderfertigkeitErsetzen {
                variante: Sonderfertigkeitsparameterbindung::Kontextauswahl { .. },
                quelle,
                ..
            } = operation
            {
                if ursprung.schema_version.is_none_or(|v| v.wert() < 13)
                    || paket.manifest.schema_version.wert() < 13
                {
                    probleme.push(crate::validation::Regeldatenproblem {
                        code: heldenprogramm_domain::Pruefcode::neu("SF_KONTEXT_SCHEMA_UNGUELTIG")
                            .unwrap(),
                        pfad: heldenprogramm_domain::Pruefpfad::neu(pfad.clone()).unwrap(),
                        quelle: quelle.clone(),
                        meldung:
                            "Eine SF-Kontextauswahl benötigt Schema 13 im Quelldokument und Paket."
                                .into(),
                    });
                }
            }
            if let Paketoperation::SonderfertigkeitVergeben {
                variante: Sonderfertigkeitsparameterbindung::Ausstehend { .. },
                quelle,
                ..
            }
            | Paketoperation::SonderfertigkeitErsetzen {
                variante: Sonderfertigkeitsparameterbindung::Ausstehend { .. },
                quelle,
                ..
            } = operation
            {
                if ursprung.schema_version.is_none_or(|v| v.wert() < 12)
                    || paket.manifest.schema_version.wert() < 12
                {
                    probleme.push(crate::validation::Regeldatenproblem {
                        code: heldenprogramm_domain::Pruefcode::neu("SF_VERGABE_SCHEMA_UNGUELTIG").unwrap(),
                        pfad: heldenprogramm_domain::Pruefpfad::neu(pfad.clone()).unwrap(),
                        quelle: quelle.clone(),
                        meldung: "Eine benannte ausstehende SF-Bindung benötigt Schema 12 im Quelldokument und Paket.".into(),
                    });
                }
            }
            let (ziel, quelle) = match operation {
                Paketoperation::SonderfertigkeitErsetzen { ziel, quelle, .. }
                | Paketoperation::SonderfertigkeitEntfernen { ziel, quelle } => (ziel, quelle),
                _ => continue,
            };
            let melde =
                |probleme: &mut Vec<crate::validation::Regeldatenproblem>, code, meldung: &str| {
                    probleme.push(crate::validation::Regeldatenproblem {
                        code: heldenprogramm_domain::Pruefcode::neu(code).unwrap(),
                        pfad: heldenprogramm_domain::Pruefpfad::neu(pfad.clone()).unwrap(),
                        quelle: quelle.clone(),
                        meldung: meldung.into(),
                    });
                };
            if ursprung.schema_version.is_none_or(|v| v.wert() < 12)
                || paket.manifest.schema_version.wert() < 12
            {
                melde(
                    probleme,
                    "SF_ERSETZUNG_SCHEMA_UNGUELTIG",
                    "Quelllokale SF-Änderungen benötigen Schema 12 im Quelldokument und Paket.",
                );
            }
            let zielvergaben = urspruenge.iter()
                .filter(|u| u.art == ziel.katalogart && u.id == &ziel.ursprung_id)
                .flat_map(|u| &u.operationen)
                .filter(|op| matches!(op, Paketoperation::SonderfertigkeitVergeben { id, .. } | Paketoperation::SonderfertigkeitErsetzen { id, .. } if id == &ziel.vergabe_id))
                .count();
            if zielvergaben != 1
                || !paketsonderfertigkeitsvorgaenger(paket, ursprung.art, ursprung.id)
                    .contains(&(ziel.katalogart, ziel.ursprung_id.clone()))
            {
                melde(probleme, "SF_ERSETZUNGSZIEL_UNGUELTIG", "Das SF-Ziel muss eine eindeutige Vergabe eines echten Vorfahren desselben RKP-Stamms sein.");
            }
            if !ziele.insert(ziel) {
                melde(probleme, "SF_ERSETZUNG_DOPPELT", "Eine Quellvergabe darf im selben Ursprung nicht mehrfach ersetzt oder entfernt werden.");
            }
        }
    }
}
