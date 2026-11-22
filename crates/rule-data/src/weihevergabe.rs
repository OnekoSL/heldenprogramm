use super::*;

/// Die Weihe und ihre drei Merkmale gehören zu einem gemeinsamen Berufsursprung.
pub fn weihevergabe<'a>(paket: &'a Regelpaket, id: &KatalogId) -> Option<&'a Weihevergabe> {
    let beruf = paket.kataloge.profession.get(id)?;
    let mut vergaben = beruf.operationen.iter().filter_map(|op| match op {
        Paketoperation::WeiheVergeben { definition } => Some(definition.as_ref()),
        _ => None,
    });
    let vergabe = vergaben.next()?;
    if paket.manifest.schema_version.wert() < 21
        || paket
            .referenzindex
            .profession
            .get(id)
            .and_then(|i| i.ursprungs_schema_version)
            .is_none_or(|v| v.wert() < 21)
        || vergaben.next().is_some()
        || beruf.kontextregeln.iter().any(|r| {
            r.dann
                .iter()
                .chain(&r.sonst)
                .any(|op| matches!(op, Paketoperation::WeiheVergeben { .. }))
        })
        || !(3..=12).contains(&vergabe.moralkodex_wert)
    {
        return None;
    }
    let RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Weihe,
        id: weihe,
    } = &vergabe.weihe
    else {
        return None;
    };
    if !paket.kataloge.weihe.contains_key(weihe)
        || !paket.referenzindex.weihe.contains_key(weihe)
        || beruf.liturgiepaket.as_ref().is_some_and(|liturgie| {
            liturgie.weihe != vergabe.weihe || liturgie.moralkodex != vergabe.moralkodex
        })
    {
        return None;
    }
    for (referenz, art, auspraegung) in [
        (
            &vergabe.geweiht,
            Merkmalsart::Vorteil,
            Merkmalsdefinitionauspraegung::Binaer,
        ),
        (
            &vergabe.moralkodex,
            Merkmalsart::Nachteil,
            Merkmalsdefinitionauspraegung::Punkte,
        ),
        (
            &vergabe.verpflichtungen,
            Merkmalsart::Nachteil,
            Merkmalsdefinitionauspraegung::Binaer,
        ),
    ] {
        let RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Merkmal,
            id,
        } = referenz
        else {
            return None;
        };
        let merkmal = paket.kataloge.merkmal.get(id)?;
        if paket
            .referenzindex
            .merkmal
            .get(id)
            .and_then(|i| i.ursprungs_schema_version)
            .is_none_or(|v| v.wert() < 21)
            || merkmal.art != art
            || merkmal.auspraegung != auspraegung
            || merkmal.auswahlstatus != Katalogauswahlstatus::Standard
            || !merkmal.wirkungen.iter().any(|wirkung| {
                matches!(
                    wirkung,
                    Merkmalswirkung::Paketgebunden | Merkmalswirkung::FreieWahlVerboten
                )
            })
        {
            return None;
        }
    }
    Some(vergabe)
}

pub(crate) fn pruefe(paket: &Regelpaket, probleme: &mut Vec<Regeldatenproblem>) {
    for ursprung in paketsonderfertigkeitsurspruenge(paket) {
        let Some(definition) = ursprung.operationen.iter().find_map(|op| match op {
            Paketoperation::WeiheVergeben { definition } => Some(definition),
            _ => None,
        }) else {
            continue;
        };
        if ursprung.art != Katalogart::Profession || weihevergabe(paket, ursprung.id).is_none() {
            validation::problem(
                probleme,
                "WEIHEVERGABE_UNGUELTIG",
                &format!("/kataloge/operationen/{}", ursprung.id.as_str()),
                &definition.quelle,
                "Eine Weihe benötigt Schema 21, einen eindeutigen Grundberuf und drei passende, paketgebundene Merkmale.",
            );
        }
    }
}
