use super::*;

pub const BESITZVORTEIL_ID: &str = "besonderer-besitz";
pub const BESITZSTUFE_MAXIMUM: i32 = 5;

pub fn besitzwahl_id(profession: &KatalogId) -> KatalogId {
    KatalogId::neu(format!("{}-besonderer-besitz", profession.as_str()))
        .expect("Katalog-ID mit Suffix")
}

pub fn besitzwahl_ursprung(paket: &Regelpaket, art: Katalogart, id: &KatalogId) -> bool {
    let index = match art {
        Katalogart::Profession => &paket.referenzindex.profession,
        Katalogart::Professionsvariante => &paket.referenzindex.professionsvariante,
        _ => return false,
    };
    index
        .get(id)
        .and_then(|e| e.ursprungs_schema_version)
        .is_some_and(|v| v.wert() >= Schemaversion::V19.wert())
}

pub fn besitzvorteil(paket: &Regelpaket) -> Option<&Merkmalseintrag> {
    let id = KatalogId::neu(BESITZVORTEIL_ID).expect("Katalog-ID");
    (paket
        .referenzindex
        .merkmal
        .get(&id)?
        .ursprungs_schema_version
        == Some(Schemaversion::V19))
    .then(|| paket.kataloge.merkmal.get(&id))
    .flatten()
}

pub fn besitzgegenstand(paket: &Regelpaket, id: &KatalogId) -> bool {
    paket
        .referenzindex
        .ausruestung
        .get(id)
        .is_some_and(|e| e.ursprungs_schema_version == Some(Schemaversion::V19))
        && paket.kataloge.ausruestung.get(id).is_some_and(|e| {
            e.art == Ausruestungsart::Gegenstand && e.als_besonderer_besitz_zulaessig
        })
}

pub(crate) fn pruefe(paket: &Regelpaket, probleme: &mut Vec<Regeldatenproblem>) {
    for ursprung in paketsonderfertigkeitsurspruenge(paket) {
        let mut ersetzungen = ursprung
            .operationen
            .into_iter()
            .filter(|op| matches!(op, Paketoperation::BesondererBesitzErsetzen { .. }));
        let Some(ersetzung @ Paketoperation::BesondererBesitzErsetzen { optionen, quelle }) =
            ersetzungen.next()
        else {
            continue;
        };
        if ursprung.art != Katalogart::Professionsvariante
            || paket.manifest.schema_version.wert() < 24
            || ursprung.schema_version.is_none_or(|v| v.wert() < 24)
            || ersetzungen.next().is_some()
            || !ersetzung_gueltig(paket, ursprung.id, ersetzung, optionen)
        {
            validation::problem(
                probleme,
                "BESONDERER_BESITZ_ERSETZUNG_UNGUELTIG",
                &format!("/kataloge/operationen/{}", ursprung.id.as_str()),
                quelle,
                "Eine Besitzwahl-Ersetzung benötigt Schema 24, eine direkte Berufsvariante oder ab Schema 74 ein Pflichtprofil und eindeutige zulässige Gegenstände.",
            );
        }
    }

    for (art, pfad, eintraege) in [
        (
            Katalogart::Profession,
            "profession",
            &paket.kataloge.profession,
        ),
        (
            Katalogart::Professionsvariante,
            "professionsvariante",
            &paket.kataloge.professionsvariante,
        ),
    ] {
        for (id, eintrag) in eintraege {
            if eintrag.besonderer_besitz.is_empty() {
                continue;
            }
            let schema19 = besitzwahl_ursprung(paket, art, id);
            if !schema19 && !eintrag.besonderer_besitz.iter().any(|wahl| {
                let verwaltet = |r: &RegeldatenKatalogreferenz| matches!(r,
                    RegeldatenKatalogreferenz::Aufgeloest { katalogart: Katalogart::Ausruestung, id }
                    if besitzgegenstand(paket, id));
                match wahl {
                    ReferenzOderWahlgruppe::Referenz { referenz } => verwaltet(referenz),
                    ReferenzOderWahlgruppe::Wahl { gruppe } => gruppe.optionen.iter().any(verwaltet),
                }
            }) {
                continue;
            }
            if schema19
                && paket.manifest.schema_version.wert() >= Schemaversion::V19.wert()
                && besitzvorteil(paket).is_some_and(|v| {
                    v.art == Merkmalsart::Vorteil
                        && v.auspraegung == Merkmalsdefinitionauspraegung::Stufen
                })
                && match art {
                    Katalogart::Profession => basis_gueltig(paket, eintrag),
                    _ => erweiterung_gueltig(paket, eintrag),
                }
            {
                continue;
            }
            validation::problem(
                probleme,
                "BESONDERER_BESITZ_DEFINITION_UNGUELTIG",
                &format!("/kataloge/{pfad}/{}/besonderer_besitz", id.as_str()),
                &eintrag.quelle,
                "Schema 19 benötigt eine eindeutige Besitzwahl der Basisprofession, zulässige Gegenstände und gegebenenfalls eine passende Variantenerweiterung.",
            );
        }
    }
}

/// Liefert die gemeinsame Profession einer direkten Variante oder eines
/// verpflichtenden Zweigs mit eigener Besitzwahl.
pub fn besitzbasis_id<'a>(
    paket: &'a Regelpaket,
    variante: &'a Professionseintrag,
) -> Option<&'a KatalogId> {
    let mut basis = &variante.basisreferenz;
    if let Some(RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Professionsvariante,
        id,
    }) = basis
    {
        let schule = paket.kataloge.professionsvariante.get(id)?;
        let version = paket
            .referenzindex
            .professionsvariante
            .get(&variante.id)?
            .ursprungs_schema_version?;
        if paket.manifest.schema_version.wert() < 74
            || version.wert() < 74
            || variante.paketrolle != Paketrolle::Pflichtprofil
            || schule.paketrolle != Paketrolle::BasisMitPflichtprofil
            || schule
                .operationen
                .iter()
                .any(|o| matches!(o, Paketoperation::BesondererBesitzErsetzen { .. }))
            || !schule
                .variantenwahlgruppen
                .iter()
                .any(|g| g.minimum == 1 && g.maximum == 1 && g.optionen.contains(&variante.id))
        {
            return None;
        }
        basis = &schule.basisreferenz;
    }
    match basis {
        Some(RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Profession,
            id,
        }) => Some(id),
        _ => None,
    }
}

fn ersetzung_gueltig(
    paket: &Regelpaket,
    id: &KatalogId,
    ersetzung: &Paketoperation,
    optionen: &[RegeldatenKatalogreferenz],
) -> bool {
    let Some(variante) = paket.kataloge.professionsvariante.get(id) else {
        return false;
    };
    let Some(basis_id) = besitzbasis_id(paket, variante) else {
        return false;
    };
    variante.besonderer_besitz.is_empty()
        && variante
            .operationen
            .iter()
            .any(|op| std::ptr::eq(op, ersetzung))
        && besitzwahl_ursprung(paket, Katalogart::Profession, basis_id)
        && paket
            .kataloge
            .profession
            .get(basis_id)
            .is_some_and(|basis| basis_gueltig(paket, basis))
        && eindeutige_gegenstaende(paket, optionen.iter())
}

fn basis_gueltig(paket: &Regelpaket, basis: &Professionseintrag) -> bool {
    let [ReferenzOderWahlgruppe::Wahl { gruppe }] = basis.besonderer_besitz.as_slice() else {
        return false;
    };
    gruppe.id == besitzwahl_id(&basis.id)
        && !crate::grundausruestung::belegte_wahl_und_wirkungs_ids(basis, false)
            .contains(gruppe.id.as_str())
        && !basis.operationen.iter().any(|op| {
            matches!(op,
            Paketoperation::Grundausruestung { definition }
                if definition.wahlen.iter().any(|wahl| wahl.id == gruppe.id))
        })
        && gruppe.minimum == 1
        && gruppe.maximum == 1
        && gruppe.verschieden
        && gruppe.punktebudget.is_none()
        && gruppe.maximum_pro_option.is_none()
        && gruppe.ausschluss_wahlgruppen.is_empty()
        && gruppe.ausgeschlossene_optionen.is_empty()
        && !gruppe.ziel_muss_aktiv_sein
        && gruppe.wert_je_wahl == (Wertausdruck::Ganzzahl { wert: 0 })
        && !gruppe.optionen.is_empty()
        && eindeutige_gegenstaende(paket, gruppe.optionen.iter())
}

fn erweiterung_gueltig(paket: &Regelpaket, variante: &Professionseintrag) -> bool {
    let Some(RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Profession,
        id,
    }) = &variante.basisreferenz
    else {
        return false;
    };
    if !besitzwahl_ursprung(paket, Katalogart::Profession, id) {
        return false;
    }
    let Some(basis) = paket.kataloge.profession.get(id) else {
        return false;
    };
    let [ReferenzOderWahlgruppe::Wahl { gruppe }] = basis.besonderer_besitz.as_slice() else {
        return false;
    };
    let referenzen: Option<Vec<_>> = variante
        .besonderer_besitz
        .iter()
        .map(|option| match option {
            ReferenzOderWahlgruppe::Referenz { referenz } => Some(referenz),
            _ => None,
        })
        .collect();
    referenzen.is_some_and(|optionen| {
        eindeutige_gegenstaende(paket, gruppe.optionen.iter().chain(optionen))
    })
}

fn eindeutige_gegenstaende<'a>(
    paket: &Regelpaket,
    optionen: impl IntoIterator<Item = &'a RegeldatenKatalogreferenz>,
) -> bool {
    let mut gesehen = BTreeSet::new();
    optionen.into_iter().all(|option| {
        let RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Ausruestung,
            id,
        } = option
        else {
            return false;
        };
        gesehen.insert(id) && besitzgegenstand(paket, id)
    })
}
