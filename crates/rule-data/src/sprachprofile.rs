//! Gemeinsame Invarianten für Sprachwahlen und kulturgebundene Rollen.
use super::*;

pub(super) fn sprachtalent<'a>(
    paket: &Regelpaket,
    ziel: &'a RegeldatenKatalogreferenz,
) -> Option<&'a KatalogId> {
    let RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Fertigkeit,
        id,
    } = ziel
    else {
        return None;
    };
    matches!(paket.kataloge.fertigkeit.get(id), Some(Fertigkeitseintrag::Talent {
        id: talent, gruppe: Talentgruppe::Sprache, probe: Talentprobe::Sprache { .. }, ..
    }) if talent == id && paket.referenzindex.fertigkeit.contains_key(id))
    .then_some(id)
}

pub(super) fn einzelwahl(g: &Wahlgruppe) -> bool {
    g.minimum == 1
        && g.maximum == 1
        && g.verschieden
        && !g.optionen.is_empty()
        && !g.ziel_muss_aktiv_sein
        && g.ausschluss_wahlgruppen.is_empty()
        && g.ausgeschlossene_optionen.is_empty()
        && g.punktebudget.is_none()
        && g.maximum_pro_option.is_none()
}

pub(super) fn ergaenze_ids(
    ids: &mut BTreeSet<String>,
    ops: &[Paketoperation],
    regeln: &[BedingteRegel],
) {
    let kontext = regeln
        .iter()
        .flat_map(|regel| regel.dann.iter().chain(&regel.sonst));
    for op in ops.iter().chain(kontext) {
        grundausruestung::sammle_wirkungs_ids(op, ids);
        match op {
            Paketoperation::SonderfertigkeitAlternative { id, .. }
            | Paketoperation::SonderfertigkeitVergeben { id, .. }
            | Paketoperation::SonderfertigkeitErsetzen { id, .. } => {
                ids.insert(id.as_str().to_owned());
            }
            Paketoperation::Grundausruestung { definition } => {
                ids.extend(definition.wahlen.iter().map(|w| w.id.as_str().to_owned()));
            }
            Paketoperation::RegionaleSprachSchriftwahl { definition } => {
                ids.insert(definition.fremdsprache.id.as_str().to_owned());
                ids.insert(definition.mutterschrift.id.as_str().to_owned());
            }
            Paketoperation::RegionalerSprachSchriftzusatz { definition } => {
                ids.insert(definition.fremdsprache.id.as_str().to_owned());
            }
            _ => {}
        }
    }
}

fn kultur_ids(kultur: &Kultureintrag) -> BTreeSet<String> {
    let mut ids = kultur
        .variantenwahlgruppen
        .iter()
        .map(|g| g.id.as_str().to_owned())
        .collect();
    ergaenze_ids(&mut ids, &kultur.modifikationen, &kultur.kontextregeln);
    for talent in &kultur.talentwerte {
        if let WertOderWahlgruppe::Wahl { gruppe } = talent {
            ids.insert(gruppe.id.as_str().to_owned());
        }
    }
    let gruppe = |wahl: &ReferenzOderWahlgruppe| match wahl {
        ReferenzOderWahlgruppe::Wahl { gruppe } => Some(gruppe.id.as_str().to_owned()),
        _ => None,
    };
    ids.extend(
        kultur
            .ausruestung
            .iter()
            .chain(&kultur.besonderer_besitz)
            .filter_map(gruppe),
    );
    if let Some(m) = &kultur.magiepaket {
        ids.extend(
            m.hauszauber_wahlen
                .iter()
                .chain(&m.leittalent_wahlen)
                .map(|g| g.id.as_str().to_owned()),
        );
        ids.extend(
            m.zauberlisten
                .iter()
                .chain(&m.ausruestung)
                .chain(&m.besonderer_besitz)
                .filter_map(gruppe),
        );
    }
    ids
}

fn entfall_gueltig(
    paket: &Regelpaket,
    basis: &Kultureintrag,
    variante: &Kulturvariante,
    profil: &Kultursprachprofil,
) -> bool {
    profil.entfallende_talentwerte.iter().all(|id| {
        basis
            .talentwerte
            .iter()
            .filter(|w| {
                matches!(w, WertOderWahlgruppe::Wert{vergabe}
            if sprachtalent(paket,&vergabe.referenz) == Some(id))
            })
            .count()
            == 1
    }) && profil.entfallende_talentwahlen.iter().all(|id| {
        let mut treffer = basis.talentwerte.iter().filter_map(|w| match w {
            WertOderWahlgruppe::Wahl { gruppe } if &gruppe.id == id => Some(gruppe),
            _ => None,
        });
        !variante
            .ersetzte_kulturwahlgruppen
            .iter()
            .any(|g| &g.id == id)
            && treffer.next().is_some_and(|g| {
                !g.optionen.is_empty()
                    && g.optionen.iter().all(|o| sprachtalent(paket, o).is_some())
            })
            && treffer.next().is_none()
    })
}

pub(crate) fn pruefe(paket: &Regelpaket, probleme: &mut Vec<Regeldatenproblem>) {
    let zugelassen = |index: Option<&Katalogindexeintrag>| {
        paket.manifest.schema_version.wert() >= 33
            && index
                .and_then(|i| i.ursprungs_schema_version)
                .is_some_and(|v| v.wert() >= 33)
    };
    for (id, kultur) in &paket.kataloge.kultur {
        let Some(profil) = &kultur.sprachprofil else {
            continue;
        };
        let ergebnis = if !zugelassen(paket.referenzindex.kultur.get(id)) {
            Err("Ein Sprachprofil benötigt mindestens Schema 33 für Paket und Kultur.")
        } else if !kultur.sprachwerte.is_empty()
            || !profil.entfallende_talentwahlen.is_empty()
            || !profil.entfallende_talentwerte.is_empty()
        {
            Err("Eine Kultur mit Sprachprofil darf weder parallele Sprachwerte noch Streichungen enthalten.")
        } else {
            pruefe_profil(paket, profil, kultur_ids(kultur))
        };
        if let Err(text) = ergebnis {
            validation::problem(
                probleme,
                "KULTURSPRACHPROFIL_UNGUELTIG",
                &format!("/kataloge/kultur/{}/sprachprofil", id.as_str()),
                &kultur.quelle,
                text,
            );
        }
    }
    for (id, variante) in &paket.kataloge.kulturvariante {
        let Some(profil) = &variante.sprachprofil else {
            continue;
        };
        let ergebnis = if !zugelassen(paket.referenzindex.kulturvariante.get(id)) {
            Err("Ein Sprachprofil benötigt mindestens Schema 33 für Paket und Kulturvariante.")
        } else if !paket
            .kataloge
            .kultur
            .get(&variante.basis_id)
            .is_some_and(|basis| {
                basis.varianten.contains(id) && entfall_gueltig(paket, basis, variante, profil)
            })
        {
            Err("Die Kulturvariante benötigt eine passende Grundkultur und darf nur deren eindeutige Sprachwerte oder Sprachwahlen streichen.")
        } else {
            let mut ids = variante
                .wahlgruppen
                .iter()
                .chain(&variante.ersetzte_kulturwahlgruppen)
                .map(|g| g.id.as_str().to_owned())
                .collect();
            ergaenze_ids(&mut ids, &variante.operationen, &[]);
            pruefe_profil(paket, profil, ids)
        };
        if let Err(text) = ergebnis {
            validation::problem(
                probleme,
                "KULTURSPRACHPROFIL_UNGUELTIG",
                &format!("/kataloge/kulturvariante/{}/sprachprofil", id.as_str()),
                &variante.quelle,
                text,
            );
        }
    }
}

fn pruefe_profil(
    paket: &Regelpaket,
    profil: &Kultursprachprofil,
    mut ids: BTreeSet<String>,
) -> Result<(), &'static str> {
    let mut rollen = Vec::new();
    let hauptrollen = std::iter::once(&profil.muttersprache).chain(&profil.zweitsprache);
    let mut gruppen = Vec::new();
    for rolle in hauptrollen {
        match rolle {
            ReferenzOderWahlgruppe::Referenz { referenz } => {
                let id = sprachtalent(paket, referenz)
                    .ok_or("Das Ziel der Sprachrolle ist kein aufgelöstes Sprachtalent.")?;
                rollen.push(BTreeSet::from([id]));
            }
            ReferenzOderWahlgruppe::Wahl { gruppe } => gruppen.push((gruppe, false)),
        }
    }
    for (gruppe, weitere) in gruppen
        .into_iter()
        .chain(profil.weitere.iter().map(|g| (g, true)))
    {
        if !ids.insert(gruppe.id.as_str().to_owned()) {
            return Err("Eine Wahl-ID des Sprachprofils ist im selben Ursprung bereits belegt.");
        }
        let wert_gueltig = match gruppe.wert_je_wahl {
            Wertausdruck::Ganzzahl { wert } if weitere => wert > 0,
            Wertausdruck::Ganzzahl { wert } => wert == 0,
            _ => false,
        };
        if !einzelwahl(gruppe) || !wert_gueltig {
            return Err("Sprachrollen erfordern eine Einzelwahl ohne Zusatzbedingungen. Nur weitere Sprachen erhalten einen positiven festen Wert.");
        }
        let optionen: BTreeSet<_> = gruppe
            .optionen
            .iter()
            .filter_map(|o| sprachtalent(paket, o))
            .collect();
        if optionen.len() != gruppe.optionen.len() {
            return Err(
                "Die Optionen einer Sprachwahl müssen verschiedene aufgelöste Sprachtalente sein.",
            );
        }
        rollen.push(optionen);
    }
    let mut belegt = BTreeMap::new();
    for rolle in 0..rollen.len() {
        if !ordne_zu(rolle, &rollen, &mut belegt, &mut BTreeSet::new()) {
            return Err("Die Rollen des Sprachprofils lassen sich nicht mit verschiedenen Sprachen belegen.");
        }
    }
    Ok(())
}

// Eine bereits belegte Option kann durch Umbelegen einer früheren Rolle frei
// werden. Hier wird ausschließlich die Lösbarkeit geprüft, keine Wahl getroffen.
fn ordne_zu<'a>(
    rolle: usize,
    rollen: &[BTreeSet<&'a KatalogId>],
    belegt: &mut BTreeMap<&'a KatalogId, usize>,
    gesehen: &mut BTreeSet<&'a KatalogId>,
) -> bool {
    for &sprache in &rollen[rolle] {
        if gesehen.insert(sprache)
            && belegt
                .get(sprache)
                .copied()
                .is_none_or(|vorher| ordne_zu(vorher, rollen, belegt, gesehen))
        {
            belegt.insert(sprache, rolle);
            return true;
        }
    }
    false
}
