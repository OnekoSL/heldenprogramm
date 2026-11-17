use super::*;

/// Punktbeiträge sind eine neue, ausdrücklich versionierte Semantik. Alte
/// Punkte-/Stufenmerkmale behalten ihre bisherige Bedeutung.
pub fn punktmerkmal_gueltig(paket: &Regelpaket, d: &Merkmalseintrag) -> bool {
    paket.manifest.schema_version.wert() >= 16
        && paket
            .referenzindex
            .merkmal
            .get(&d.id)
            .and_then(|i| i.ursprungs_schema_version)
            .is_some_and(|v| v.wert() >= 16)
        && d.art == Merkmalsart::Nachteil
        && d.auspraegung == Merkmalsdefinitionauspraegung::Punkte
        && d.marker.schlechte_eigenschaft
        && d.punktebereich
            .as_ref()
            .is_some_and(|b| b.minimum > 0 && b.maximum >= b.minimum)
}

pub fn merkmalsvergabe_gueltig(
    paket: &Regelpaket,
    art: Katalogart,
    id: &KatalogId,
    d: &Merkmalsvergabe,
) -> bool {
    let urspruenge = paketsonderfertigkeitsurspruenge(paket);
    let Some(u) = urspruenge.iter().find(|u| u.art == art && u.id == id) else {
        return false;
    };
    if paket.manifest.schema_version.wert() < 16
        || u.schema_version.is_none_or(|v| v.wert() < 16)
        || d.wert <= 0 || d.beschreibung.trim().is_empty()
        || u.operationen.iter().filter(|o| matches!(o, Paketoperation::MerkmalVergeben {definition} if definition.id == d.id)).count() != 1
    { return false; }
    // Eine Wahl-ID darf nicht mit einer vorhandenen Talentwahl kollidieren.
    let profil = match art {
        Katalogart::Profession => paket.kataloge.profession.get(id),
        Katalogart::Professionsvariante => paket.kataloge.professionsvariante.get(id),
        _ => None,
    };
    if profil.is_some_and(|p| p.wahlgruppen.iter().any(|g| g.id == d.id))
        || u.operationen.iter().any(|o| matches!(o, Paketoperation::TalentwahlUmverteilung {definition}
            if definition.stufen.iter().any(|s| s.id == d.id)
            || definition.talente.iter().any(|t| format!("{}-umverteilung-{}", definition.id.as_str(), t.as_str()) == d.id.as_str())))
    { return false; }
    let optionen = match &d.auswahl {
        Merkmalsauswahl::Fest { merkmal } => std::slice::from_ref(merkmal),
        Merkmalsauswahl::Wahl { optionen } if optionen.len() >= 2 => optionen.as_slice(),
        _ => return false,
    };
    let mut gesehen = BTreeSet::new();
    optionen.iter().all(|r| {
        let RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Merkmal,
            id,
        } = r
        else {
            return false;
        };
        gesehen.insert(id)
            && paket.kataloge.merkmal.get(id).is_some_and(|m| {
                punktmerkmal_gueltig(paket, m)
                    && m.auswahlstatus == Katalogauswahlstatus::Standard
                    && m.punktebereich
                        .as_ref()
                        .is_some_and(|b| d.wert >= b.minimum && d.wert <= b.maximum)
            })
    })
}

pub(crate) fn pruefe(paket: &Regelpaket, probleme: &mut Vec<Regeldatenproblem>) {
    for m in paket
        .kataloge
        .merkmal
        .values()
        .filter(|m| m.punktebereich.is_some())
    {
        if !punktmerkmal_gueltig(paket, m) {
            validation::problem(probleme, "PUNKTMERKMAL_UNGUELTIG", "/kataloge/merkmal", &m.quelle,
                "Punktbeiträge benötigen Schema 16 und einen gültigen Wertebereich einer schlechten Eigenschaft.");
        }
    }
    for u in paketsonderfertigkeitsurspruenge(paket) {
        for op in u.operationen {
            if let Paketoperation::MerkmalVergeben { definition } = op {
                if !merkmalsvergabe_gueltig(paket, u.art, u.id, definition) {
                    validation::problem(probleme, "MERKMALSVERGABE_UNGUELTIG", "/kataloge/operationen", &definition.quelle,
                        "Eine automatische Punktevergabe benötigt einen eindeutigen Ursprung, Schema 16 und gültige Merkmaloptionen.");
                }
            }
        }
    }
}
