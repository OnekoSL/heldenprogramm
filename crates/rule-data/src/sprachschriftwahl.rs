use super::*;

pub fn sprachschriftwahl_gueltig(
    paket: &Regelpaket,
    ursprung: &KatalogId,
    d: &SprachSchriftwahl,
) -> bool {
    let Some(p) = paket.kataloge.profession.get(ursprung) else {
        return false;
    };
    if paket.manifest.schema_version.wert() < 17
        || paket.referenzindex.profession.get(ursprung)
            .and_then(|i| i.ursprungs_schema_version).is_none_or(|v| v.wert() < 17)
        || d.beschreibung.trim().is_empty()
        || d.fremdsprachen.is_empty()
        || p.operationen.iter().filter(|o| matches!(o, Paketoperation::SprachSchriftwahl { definition } if definition.id == d.id)).count() != 1
    { return false; }
    let sprachen = paket
        .kataloge
        .fertigkeit
        .iter()
        .filter_map(|(id, f)| {
            matches!(
                f,
                Fertigkeitseintrag::Talent {
                    gruppe: Talentgruppe::Sprache,
                    ..
                }
            )
            .then_some(id)
        })
        .collect::<BTreeSet<_>>();
    if d.schriftbindungen.keys().collect::<BTreeSet<_>>() != sprachen
        || d.fremdsprachen
            .iter()
            .map(|s| u64::from(s.anzahl))
            .sum::<u64>()
            >= sprachen.len() as u64
        || d.fremdsprachen
            .iter()
            .any(|s| s.anzahl == 0 || s.bonus <= 0)
        || d.mutterschrift.bonus <= 0
        || d.weitere_schrift.bonus <= 0
        || d.fremdsprachen
            .iter()
            .map(|s| i64::from(s.anzahl) * i64::from(s.bonus))
            .sum::<i64>()
            + i64::from(d.mutterschrift.bonus)
            + i64::from(d.weitere_schrift.bonus)
            > i64::from(i32::MAX)
        || d.schriftbindungen.values().any(|b| {
            (b.status == Schriftbindungsstatus::Belegt) == b.schriften.is_empty()
                || b.schriften.iter().any(|id| {
                    !matches!(
                        paket.kataloge.fertigkeit.get(id),
                        Some(Fertigkeitseintrag::Talent {
                            gruppe: Talentgruppe::Schrift,
                            ..
                        })
                    )
                })
        })
    {
        return false;
    }
    let ids = d
        .fremdsprachen
        .iter()
        .map(|s| &s.id)
        .chain([&d.mutterschrift.id, &d.weitere_schrift.id])
        .collect::<Vec<_>>();
    let mut alle = p
        .wahlgruppen
        .iter()
        .map(|g| g.id.as_str().to_owned())
        .collect::<Vec<_>>();
    for op in &p.operationen {
        match op {
            Paketoperation::SprachSchriftwahl { definition: w } => alle.extend(
                w.fremdsprachen
                    .iter()
                    .map(|s| s.id.as_str().to_owned())
                    .chain([
                        w.mutterschrift.id.as_str().to_owned(),
                        w.weitere_schrift.id.as_str().to_owned(),
                    ]),
            ),
            Paketoperation::MerkmalVergeben { definition: w } => {
                alle.push(w.id.as_str().to_owned())
            }
            Paketoperation::TalentwahlUmverteilung { definition: w } => alle.extend(
                w.stufen.iter().map(|s| s.id.as_str().to_owned()).chain(
                    w.talente
                        .iter()
                        .map(|t| format!("{}-umverteilung-{}", w.id.as_str(), t.as_str())),
                ),
            ),
            _ => {}
        }
    }
    ids.iter().all(|id| {
        id.as_str().starts_with(&format!("{}-", d.id.as_str()))
            && alle.iter().filter(|a| a.as_str() == id.as_str()).count() == 1
    })
}

pub(crate) fn pruefe(paket: &Regelpaket, probleme: &mut Vec<Regeldatenproblem>) {
    for u in paketsonderfertigkeitsurspruenge(paket) {
        for op in u.operationen {
            if let Paketoperation::SprachSchriftwahl { definition } = op {
                if u.art != Katalogart::Profession
                    || !sprachschriftwahl_gueltig(paket, u.id, definition)
                {
                    validation::problem(probleme, "SPRACHSCHRIFTWAHL_DEFINITION_UNGUELTIG", "/kataloge/operationen",
                        &definition.quelle, "Die Sprach-/Schriftwahl benötigt Schema 17, eindeutige Wahl-IDs und vollständige typgerechte Schriftbindungen.");
                }
            }
        }
    }
}
