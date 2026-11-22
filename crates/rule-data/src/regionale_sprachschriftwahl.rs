use super::*;

pub fn regionale_sprachschriftwahl_gueltig(
    paket: &Regelpaket,
    ursprung: &KatalogId,
    d: &RegionaleSprachSchriftwahl,
) -> bool {
    let Some(beruf) = paket.kataloge.profession.get(ursprung) else {
        return false;
    };
    if paket.manifest.schema_version.wert() < 22
        || paket
            .referenzindex
            .profession
            .get(ursprung)
            .and_then(|i| i.ursprungs_schema_version)
            .is_none_or(|v| v.wert() < 22)
        || d.regionen.is_empty()
        || d.schriftbindungen.is_empty()
        || d.fremdsprache.id == d.mutterschrift.id
        || d.fremdsprache.bonus <= 0
        || d.mutterschrift.bonus <= 0
        || beruf.operationen.iter().filter(|op| {
            matches!(op, Paketoperation::RegionaleSprachSchriftwahl { .. })
        }).count() != 1
        || !beruf.operationen.iter().any(|op| {
            matches!(op, Paketoperation::RegionaleSprachSchriftwahl { definition } if **definition == *d)
        })
        || beruf.kontextregeln.iter().any(|r| {
            r.dann.iter().chain(&r.sonst).any(|op| {
                matches!(op, Paketoperation::RegionaleSprachSchriftwahl { .. })
            })
        })
    {
        return false;
    }
    let belegte_ids = grundausruestung::belegte_wahl_und_wirkungs_ids(beruf, true);
    if [&d.fremdsprache.id, &d.mutterschrift.id].iter().any(|id| {
        !id.as_str().starts_with(&format!("{}-", d.id.as_str()))
            || belegte_ids.contains(id.as_str())
            || beruf.operationen.iter().any(|op| {
                matches!(op, Paketoperation::Grundausruestung { definition }
                    if definition.wahlen.iter().any(|wahl| &wahl.id == *id))
            })
    }) {
        return false;
    }

    let ist_talent = |id: &KatalogId, gruppe: Talentgruppe| {
        matches!(paket.kataloge.fertigkeit.get(id),
            Some(Fertigkeitseintrag::Talent { gruppe: art, .. }) if *art == gruppe)
    };
    d.regionen.iter().all(|(sf, region)| {
        !region.sprachen.is_empty()
            && region
                .sprachen
                .iter()
                .all(|id| ist_talent(id, Talentgruppe::Sprache))
            && kulturkunde_aus_kultur(paket, &region.kultur, sf)
            && region.ausgeschlossene_kulturvarianten.iter().all(|id| {
                paket.kataloge.kultur[&region.kultur].varianten.contains(id)
                    && paket
                        .kataloge
                        .kulturvariante
                        .get(id)
                        .is_some_and(|v| v.basis_id == region.kultur)
            })
    }) && d.schriftbindungen.iter().all(|(sprache, bindung)| {
        ist_talent(sprache, Talentgruppe::Sprache)
            && (bindung.status == Schriftbindungsstatus::Belegt) != bindung.schriften.is_empty()
            && bindung
                .schriften
                .iter()
                .all(|id| ist_talent(id, Talentgruppe::Schrift))
    })
}

fn kulturkunde_aus_kultur(paket: &Regelpaket, kultur: &KatalogId, sf: &KatalogId) -> bool {
    let Some(basis) = paket.kataloge.kultur.get(kultur) else {
        return false;
    };
    let bindung = |referenz: &RegeldatenKatalogreferenz| {
        matches!(referenz, RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Sonderfertigkeit,
            id,
        } if id == sf)
    };
    paket.kataloge.sonderfertigkeit.contains_key(sf)
        && basis
            .modifikationen
            .iter()
            .chain(
                basis
                    .kontextregeln
                    .iter()
                    .flat_map(|r| r.dann.iter().chain(&r.sonst)),
            )
            .chain(
                basis
                    .varianten
                    .iter()
                    .filter_map(|id| paket.kataloge.kulturvariante.get(id))
                    .filter(|v| &v.basis_id == kultur)
                    .flat_map(|v| &v.operationen),
            )
            .any(|op| match op {
                Paketoperation::SonderfertigkeitVergeben {
                    vergabe: Sonderfertigkeitsvergabeart::Automatisch,
                    sonderfertigkeit,
                    ..
                } => bindung(sonderfertigkeit),
                Paketoperation::SonderfertigkeitAlternative {
                    vergabe: Sonderfertigkeitsvergabeart::Automatisch,
                    optionen,
                    ..
                } => optionen.iter().any(|o| bindung(&o.sonderfertigkeit)),
                _ => false,
            })
}

pub fn regionaler_sprachschriftzusatz_basis<'a>(
    paket: &'a Regelpaket,
    ursprung: &KatalogId,
    zusatz: &RegionalerSprachSchriftzusatz,
) -> Option<&'a KatalogId> {
    let variante = paket.kataloge.professionsvariante.get(ursprung)?;
    let Some(RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Profession,
        id: basis,
    }) = &variante.basisreferenz
    else {
        return None;
    };
    let beruf = paket.kataloge.profession.get(basis)?;
    let ist_zusatz =
        |op: &Paketoperation| matches!(op, Paketoperation::RegionalerSprachSchriftzusatz { .. });
    if paket.manifest.schema_version.wert() < 23
        || paket
            .referenzindex
            .professionsvariante
            .get(ursprung)
            .and_then(|i| i.ursprungs_schema_version)
            .is_none_or(|v| v.wert() < 23)
        || zusatz.fremdsprache.bonus <= 0
        || zusatz.mutterschrift_bonus <= 0
        || variante.paketrolle != Paketrolle::Pflichtprofil
        || beruf.paketrolle != Paketrolle::BasisMitPflichtprofil
        || !beruf.variantenwahlgruppen.iter().any(|gruppe| {
            gruppe.minimum == 1 && gruppe.maximum == 1 && gruppe.optionen.contains(ursprung)
        })
        || variante
            .operationen
            .iter()
            .filter(|op| ist_zusatz(op))
            .count()
            != 1
        || !variante.operationen.iter().any(|op| {
            matches!(op, Paketoperation::RegionalerSprachSchriftzusatz { definition }
                if definition.as_ref() == zusatz)
        })
        || variante
            .kontextregeln
            .iter()
            .any(|regel| regel.dann.iter().chain(&regel.sonst).any(ist_zusatz))
    {
        return None;
    }

    let id = &zusatz.fremdsprache.id;
    if grundausruestung::belegte_wahl_und_wirkungs_ids(variante, true).contains(id.as_str())
        || variante
            .ausruestung
            .iter()
            .any(|wahl| matches!(wahl, ReferenzOderWahlgruppe::Wahl { gruppe } if &gruppe.id == id))
        || variante.operationen.iter().any(|op| {
            matches!(op, Paketoperation::Grundausruestung { definition }
                if definition.wahlen.iter().any(|wahl| &wahl.id == id))
        })
    {
        return None;
    }

    beruf.operationen.iter().find_map(|op| match op {
        Paketoperation::RegionaleSprachSchriftwahl { definition }
            if definition.id == zusatz.basiswahl
                && regionale_sprachschriftwahl_gueltig(paket, basis, definition) =>
        {
            Some(basis)
        }
        _ => None,
    })
}

pub(crate) fn pruefe(paket: &Regelpaket, probleme: &mut Vec<Regeldatenproblem>) {
    for ursprung in paketsonderfertigkeitsurspruenge(paket) {
        for op in ursprung.operationen {
            if let Paketoperation::RegionaleSprachSchriftwahl { definition } = op {
                if ursprung.art != Katalogart::Profession
                    || !regionale_sprachschriftwahl_gueltig(paket, ursprung.id, definition)
                {
                    validation::problem(
                        probleme,
                        "REGIONALE_SPRACHSCHRIFTWAHL_DEFINITION_UNGUELTIG",
                        "/kataloge/operationen",
                        &definition.quelle,
                        "Die regionalen Sprachwahlen benötigen Schema 22, eine Basisprofession, eindeutige Wahl-IDs und typgerechte Verweise auf Kulturkunde, Sprache und Schrift.",
                    );
                }
            }
            if let Paketoperation::RegionalerSprachSchriftzusatz { definition } = op {
                if ursprung.art != Katalogart::Professionsvariante
                    || regionaler_sprachschriftzusatz_basis(paket, ursprung.id, definition)
                        .is_none()
                {
                    validation::problem(
                        probleme,
                        "REGIONALER_SPRACHSCHRIFTZUSATZ_DEFINITION_UNGUELTIG",
                        "/kataloge/operationen",
                        &definition.quelle,
                        "Der Sprach- und Schriftzusatz benötigt Schema 23, ein direktes Pflichtprofil, eine gültige regionale Basiswahl und eine eindeutige Wahl-ID.",
                    );
                }
            }
        }
    }
}
