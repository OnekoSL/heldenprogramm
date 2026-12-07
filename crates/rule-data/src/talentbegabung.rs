use super::*;

/// Ein einzelnes nichtsprachliches Talent mit Eigenschaftsprobe, ausdrücklich
/// durch den neuen Wirkungsvertrag gebunden. Keine Ableitung aus Anzeigenamen.
pub fn talentbegabung_ziel<'a>(m: &'a Merkmalseintrag, p: &Regelpaket) -> Option<&'a KatalogId> {
    let [Merkmalswirkung::Talentbegabung { talent }] = m.wirkungen.as_slice() else {
        return None;
    };
    let RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Fertigkeit,
        id,
    } = talent
    else {
        return None;
    };
    (p.manifest.schema_version.wert() >= 30
        && p.referenzindex
            .merkmal
            .get(&m.id)?
            .ursprungs_schema_version?
            .wert()
            >= 30
        && m.art == Merkmalsart::Vorteil
        && m.auspraegung == Merkmalsdefinitionauspraegung::Binaer
        && !m.marker.gabe
        && !m.marker.magisch
        && !m.marker.schlechte_eigenschaft
        && m.punktebereich.is_none()
        && matches!(m.gp_berechnung, Wertausdruck::Ganzzahl { wert } if wert > 0)
        && matches!(
            p.kataloge.fertigkeit.get(id),
            Some(Fertigkeitseintrag::Talent {
                probe: Talentprobe::Eigenschaftsprobe { .. },
                maximum: Talentmaximum::EigenschaftPlus { .. },
                ..
            })
        ))
    .then_some(id)
}

pub(crate) fn pruefe(p: &Regelpaket, probleme: &mut Vec<Regeldatenproblem>) {
    for m in p.kataloge.merkmal.values() {
        if m.wirkungen
            .iter()
            .any(|w| matches!(w, Merkmalswirkung::Talentbegabung { .. }))
            && talentbegabung_ziel(m, p).is_none()
        {
            validation::problem(probleme, "TALENTBEGABUNG_UNGUELTIG",
                &format!("/kataloge/merkmal/{}/wirkungen", m.id.as_str()), &m.quelle,
                "Eine Talentbegabung benötigt ab Ursprungsschema 30 einen binären Vorteil mit genau einem nichtsprachlichen Talent mit Eigenschaftsprobe und Eigenschaftsmaximum.");
        }
    }
}
