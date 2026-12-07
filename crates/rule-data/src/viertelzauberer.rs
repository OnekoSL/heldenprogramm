use super::*;

/// Neue, ausdrücklich gebundene Paketgrundlage; alte Magiemarker bleiben unverändert.
pub fn viertelzauberer_modifikation(m: &Merkmalseintrag, p: &Regelpaket) -> Option<i16> {
    let werte: Vec<_> = m
        .wirkungen
        .iter()
        .filter_map(|w| match w {
            Merkmalswirkung::ViertelzaubererGrundlage { asp_modifikation } => {
                Some(*asp_modifikation)
            }
            _ => None,
        })
        .collect();
    (werte.len() == 1
        && p.manifest.schema_version.wert() >= 31
        && p.referenzindex
            .merkmal
            .get(&m.id)?
            .ursprungs_schema_version?
            .wert()
            >= 31
        && m.art == Merkmalsart::Vorteil
        && m.auspraegung == Merkmalsdefinitionauspraegung::Binaer
        && m.punktebereich.is_none()
        && m.marker.magisch
        && !m.marker.gabe
        && !m.marker.schlechte_eigenschaft
        && m.marker.magiestatus == [Magiestatus::Viertelzauberer].into()
        && matches!(m.gp_berechnung, Wertausdruck::Ganzzahl { wert } if wert > 0)
        && m.wirkungen
            .iter()
            .any(|w| matches!(w, Merkmalswirkung::Paketgebunden))
        && m.wirkungen.iter().all(|w| {
            matches!(
                w,
                Merkmalswirkung::ViertelzaubererGrundlage { .. }
                    | Merkmalswirkung::Paketgebunden
                    | Merkmalswirkung::Kurzregel { .. }
            )
        }))
    .then(|| werte[0])
}

pub(crate) fn pruefe(p: &Regelpaket, probleme: &mut Vec<Regeldatenproblem>) {
    for m in p.kataloge.merkmal.values() {
        if m.wirkungen
            .iter()
            .any(|w| matches!(w, Merkmalswirkung::ViertelzaubererGrundlage { .. }))
            && viertelzauberer_modifikation(m, p).is_none()
        {
            validation::problem(probleme, "VIERTELZAUBERER_GRUNDLAGE_UNGUELTIG",
                &format!("/kataloge/merkmal/{}/wirkungen", m.id.as_str()), &m.quelle,
                "Die Viertelzauberer-Grundlage benötigt ab Ursprungsschema 31 einen binären paketgebundenen magischen Vorteil mit eindeutigem Magiestatus.");
        }
    }
    for k in p.kataloge.kultur.values() {
        let Some(m) = &k.magiepaket else { continue };
        if m.optionale_uebernatuerliche_begabungen.is_empty() {
            continue;
        }
        let mut ids = BTreeSet::new();
        let gueltig = p.manifest.schema_version.wert() >= 31
            && p.referenzindex
                .kultur
                .get(&k.id)
                .and_then(|i| i.ursprungs_schema_version)
                .is_some_and(|v| v.wert() >= 31)
            && k.automatische_merkmale.iter().any(|r| match r {
                RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Merkmal,
                    id,
                } => p
                    .kataloge
                    .merkmal
                    .get(id)
                    .is_some_and(|m| viertelzauberer_modifikation(m, p).is_some()),
                _ => false,
            })
            && m.optionale_uebernatuerliche_begabungen
                .iter()
                .all(|r| match r {
                    RegeldatenKatalogreferenz::Aufgeloest {
                        katalogart: Katalogart::Zauber,
                        id,
                    } => p.kataloge.zauber.contains_key(id) && ids.insert(id),
                    _ => false,
                });
        if !gueltig {
            validation::problem(probleme, "BEGABUNGSOPTIONEN_UNGUELTIG",
                &format!("/kataloge/kultur/{}/magiepaket", k.id.as_str()), &k.quelle,
                "Optionale Begabungen benötigen ab Ursprungsschema 31 eine gebundene Viertelzauberer-Grundlage und eindeutige Zauberreferenzen.");
        }
    }
}
