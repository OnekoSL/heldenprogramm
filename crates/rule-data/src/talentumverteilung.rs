use super::*;

fn profession<'a>(
    paket: &'a Regelpaket,
    art: Katalogart,
    id: &KatalogId,
) -> Option<&'a Professionseintrag> {
    match art {
        Katalogart::Profession => paket.kataloge.profession.get(id),
        Katalogart::Professionsvariante => paket.kataloge.professionsvariante.get(id),
        _ => None,
    }
}

fn gehoert_zu(
    paket: &Regelpaket,
    mut art: Katalogart,
    mut id: KatalogId,
    ziel: &KatalogId,
) -> bool {
    let mut gesehen = BTreeSet::new();
    loop {
        if !gesehen.insert((art, id.clone())) {
            return false;
        }
        if art == Katalogart::Profession {
            return &id == ziel;
        }
        let Some(p) = profession(paket, art, &id) else {
            return false;
        };
        let Some(RegeldatenKatalogreferenz::Aufgeloest {
            katalogart,
            id: basis,
        }) = &p.basisreferenz
        else {
            return false;
        };
        art = *katalogart;
        id = basis.clone();
    }
}

/// Die Definition ist nur in einer neuen, ausdrücklich formalisierten Basisprofession gültig.
/// Quellboni müssen genau den unveränderten statischen Paketoperationen entsprechen.
pub fn talentumverteilung_gueltig(
    paket: &Regelpaket,
    ursprung: &KatalogId,
    d: &Talentumverteilung,
) -> bool {
    let Some(p) = paket.kataloge.profession.get(ursprung) else {
        return false;
    };
    if p.operationen.iter().filter(|o| matches!(o, Paketoperation::TalentwahlUmverteilung { definition } if definition.id == d.id)).count() != 1 {
        return false;
    }
    let version = paket
        .referenzindex
        .profession
        .get(ursprung)
        .and_then(|i| i.ursprungs_schema_version);
    if paket.manifest.schema_version.wert() < 15
        || version.is_none_or(|v| v.wert() < 15)
        || d.beschreibung.trim().is_empty()
        || d.stufen.is_empty()
        || d.talente.len() < 2
        || d.stufen.iter().map(|s| u64::from(s.anzahl)).sum::<u64>() > d.talente.len() as u64
        || d.stufen
            .iter()
            .map(|s| i64::from(s.anzahl) * i64::from(s.bonus))
            .sum::<i64>()
            > i64::from(i32::MAX)
        || d.talente.iter().any(|t| {
            !matches!(
                paket.kataloge.fertigkeit.get(t),
                Some(Fertigkeitseintrag::Talent { .. })
            )
        })
    {
        return false;
    }
    let mut ids = BTreeSet::new();
    for s in &d.stufen {
        if s.anzahl == 0
            || s.bonus <= 0
            || !ids.insert(s.id.clone())
            || !s.id.as_str().starts_with(&format!("{}-", d.id.as_str()))
            || p.wahlgruppen.iter().any(|g| g.id == s.id)
        {
            return false;
        }
    }
    let mut quellen = BTreeSet::new();
    if d.quellboni.iter().map(|q| i64::from(q.bonus)).sum::<i64>()
        + d.stufen
            .iter()
            .map(|s| i64::from(s.anzahl) * i64::from(s.bonus))
            .sum::<i64>()
        > i64::from(i32::MAX)
    {
        return false;
    }
    for q in &d.quellboni {
        let RegeldatenKatalogreferenz::Aufgeloest { katalogart, id } = &q.ursprung else {
            return false;
        };
        let Some(profil) = profession(paket, *katalogart, id) else {
            return false;
        };
        if q.bonus <= 0
            || !d.talente.contains(&q.talent)
            || !quellen.insert((*katalogart, id, &q.talent))
            || !gehoert_zu(paket, *katalogart, id.clone(), ursprung)
        {
            return false;
        }
        let mut summe = 0_i64;
        for op in &profil.operationen {
            match op {
                Paketoperation::WertAddieren { ziel, wert }
                    if ziel.art == Wertzielart::Talentwert
                        && ziel.id.as_ref() == Some(&q.talent) =>
                {
                    let Wertausdruck::Ganzzahl { wert } = wert else {
                        return false;
                    };
                    summe += i64::from(*wert);
                }
                Paketoperation::WertErsetzen { ziel, .. }
                    if ziel.art == Wertzielart::Talentwert
                        && ziel.id.as_ref() == Some(&q.talent) =>
                {
                    return false
                }
                Paketoperation::TalentmodifikatorenErsetzen { .. } => return false,
                _ => {}
            }
        }
        if summe != i64::from(q.bonus) {
            return false;
        }
    }
    // Jede betroffene statische Vergabe gehört in den Snapshot. Ein fehlender
    // Eintrag darf sonst unbemerkt zusätzlich zur Talentwahl stehen bleiben.
    for (art, id, profil) in std::iter::once((Katalogart::Profession, ursprung, p)).chain(
        paket
            .kataloge
            .professionsvariante
            .iter()
            .filter(|(id, _)| {
                gehoert_zu(
                    paket,
                    Katalogart::Professionsvariante,
                    (*id).clone(),
                    ursprung,
                )
            })
            .map(|(id, p)| (Katalogart::Professionsvariante, id, p)),
    ) {
        for op in &profil.operationen {
            match op {
                Paketoperation::WertAddieren { ziel, wert }
                    if ziel.art == Wertzielart::Talentwert
                        && ziel.id.as_ref().is_some_and(|t| d.talente.contains(t)) =>
                {
                    if !matches!(wert, Wertausdruck::Ganzzahl { wert } if *wert > 0)
                        || !quellen.contains(&(art, id, ziel.id.as_ref().expect("vorhanden")))
                    {
                        return false;
                    }
                }
                Paketoperation::WertErsetzen { ziel, .. }
                    if ziel.art == Wertzielart::Talentwert
                        && ziel.id.as_ref().is_some_and(|t| d.talente.contains(t)) =>
                {
                    return false
                }
                Paketoperation::TalentmodifikatorenErsetzen { .. } => return false,
                _ => {}
            }
        }
    }
    for t in &d.talente {
        let Ok(id) = KatalogId::neu(format!("{}-umverteilung-{}", d.id.as_str(), t.as_str()))
        else {
            return false;
        };
        if !ids.insert(id.clone()) || p.wahlgruppen.iter().any(|g| g.id == id) {
            return false;
        }
    }
    true
}

pub(crate) fn pruefe(paket: &Regelpaket, probleme: &mut Vec<Regeldatenproblem>) {
    for u in paketsonderfertigkeitsurspruenge(paket) {
        let mut gesehen = BTreeSet::new();
        let mut gruppen = BTreeSet::new();
        for op in u.operationen {
            if let Paketoperation::TalentwahlUmverteilung { definition } = op {
                let eindeutige_gruppen =
                    definition
                        .stufen
                        .iter()
                        .map(|s| s.id.as_str().to_owned())
                        .chain(definition.talente.iter().map(|t| {
                            format!("{}-umverteilung-{}", definition.id.as_str(), t.as_str())
                        }))
                        .all(|id| gruppen.insert(id));
                if u.art != Katalogart::Profession
                    || !gesehen.insert(definition.id.clone())
                    || !eindeutige_gruppen
                    || !talentumverteilung_gueltig(paket, u.id, definition)
                {
                    validation::problem(probleme, "TALENTUMVERTEILUNG_UNGUELTIG", "/kataloge/profession/operationen",
                        &definition.quelle, "Talentwahl und Umverteilung benötigen Schema 15, eindeutige Stufen, gültige Talente und exakt belegte eigene Professionsboni.");
                }
            }
        }
    }
}
