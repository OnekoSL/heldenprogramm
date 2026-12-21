use crate::WertOderWahlgruppe;
use std::collections::{BTreeMap, BTreeSet};

use heldenprogramm_domain::{KatalogId, Katalogart, Pruefcode, Pruefpfad, Quellenreferenz};

use crate::{
    Fertigkeitseintrag, Kostenart, Paketoperation, RegelEigenschaft, RegeldatenKatalogreferenz,
    Regelpaket, Sonderfertigkeitseintrag, Talentaktivierung, Talentgruppe, Talentmaximum,
    Talentprobe, Wertziel, Wertzielart, Wuerfeltabelle,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Regeldatenproblem {
    pub code: Pruefcode,
    pub pfad: Pruefpfad,
    pub quelle: Quellenreferenz,
    pub meldung: String,
}

pub(crate) fn referenzziel_vorhanden(
    katalogart: Katalogart,
    id: &KatalogId,
    paket: &Regelpaket,
) -> bool {
    match katalogart {
        Katalogart::Rasse => paket.kataloge.rasse.contains_key(id),
        Katalogart::Rassenvariante => paket.kataloge.rassenvariante.contains_key(id),
        Katalogart::Kultur => paket.kataloge.kultur.contains_key(id),
        Katalogart::Kulturvariante => paket.kataloge.kulturvariante.contains_key(id),
        Katalogart::Profession => paket.kataloge.profession.contains_key(id),
        Katalogart::Professionsvariante => paket.kataloge.professionsvariante.contains_key(id),
        Katalogart::Professionsgruppe => false,
        Katalogart::Merkmal => paket.kataloge.merkmal.contains_key(id),
        Katalogart::Sonderfertigkeit => paket.kataloge.sonderfertigkeit.contains_key(id),
        Katalogart::Fertigkeit => paket.kataloge.fertigkeit.contains_key(id),
        Katalogart::Zauber => paket.kataloge.zauber.contains_key(id),
        Katalogart::Repraesentation => paket.kataloge.repraesentation.contains_key(id),
        Katalogart::Liturgie => paket.kataloge.liturgie.contains_key(id),
        Katalogart::Ritual => paket.kataloge.ritual.contains_key(id),
        Katalogart::Tier => paket.kataloge.tier.contains_key(id),
        Katalogart::Tierausbildung => paket.kataloge.tierausbildung.contains_key(id),
        Katalogart::Tierfaehigkeit => paket.kataloge.tierfaehigkeit.contains_key(id),
        Katalogart::Vertrautenprofil => paket.kataloge.vertrautenprofil.contains_key(id),
        Katalogart::Tierregel => paket.kataloge.tierregel.contains_key(id),

        Katalogart::Tradition => paket.kataloge.tradition.contains_key(id),
        Katalogart::Weihe => paket.kataloge.weihe.contains_key(id),
        Katalogart::Altersgrundgruppe => paket.kataloge.altersgrundgruppe.contains_key(id),
        Katalogart::Ausruestung => paket.kataloge.ausruestung.contains_key(id),
    }
}

/// Prüft fachliche Invarianten, die über JSON Schema hinausgehen.
///
/// Die Reihenfolge ist stabil nach Pfad, Code und Meldung. Ein leeres Ergebnis
/// bedeutet, dass keine der implementierten Strukturprüfungen verletzt ist.
pub fn pruefe_regeldaten(paket: &Regelpaket) -> Vec<Regeldatenproblem> {
    let mut probleme = Vec::new();
    for (id, variante) in &paket.kataloge.rassenvariante {
        if let Some(z) = &variante.kulturzugaenge {
            let mut ids = BTreeSet::new();
            let gueltig = paket.manifest.schema_version.wert() >= 30
                && paket
                    .referenzindex
                    .rassenvariante
                    .get(id)
                    .and_then(|i| i.ursprungs_schema_version)
                    .is_some_and(|s| s.wert() >= 30)
                && !z.ueblich.is_empty()
                && z.ueblich
                    .iter()
                    .chain(&z.moeglich)
                    .all(|r| match &r.referenz {
                        RegeldatenKatalogreferenz::Aufgeloest {
                            katalogart: Katalogart::Kultur,
                            id,
                        } => paket.kataloge.kultur.contains_key(id) && ids.insert(id),
                        _ => false,
                    });
            if !gueltig {
                problem(&mut probleme, "RASSEN_KULTURZUGANG_UNGUELTIG", &format!("/kataloge/rassenvariante/{}/kulturzugaenge",id.as_str()), &variante.quelle,
                "Ersetzende Kulturzugänge benötigen Ursprungsschema 30, mindestens eine übliche Kultur und eindeutige Kulturziele.");
            }
        }
    }
    crate::talentumverteilung::pruefe(paket, &mut probleme);
    crate::sprachschriftwahl::pruefe(paket, &mut probleme);
    crate::lehrsprachen::pruefe(paket, &mut probleme);
    crate::magische_ausbildung::pruefe(paket, &mut probleme);
    crate::fremdzauber::pruefe(paket, &mut probleme);
    crate::historische_ausbildung::pruefe(paket, &mut probleme);
    crate::merkmalskenntnisse::pruefe(paket, &mut probleme);
    crate::sprachprofile::pruefe(paket, &mut probleme);
    crate::regionale_sprachschriftwahl::pruefe(paket, &mut probleme);
    crate::grundausruestung::pruefe(paket, &mut probleme);
    crate::besonderer_besitz::pruefe(paket, &mut probleme);
    crate::sprachbegabung::pruefe(paket, &mut probleme);
    crate::talentbegabung::pruefe(paket, &mut probleme);
    crate::viertelzauberer::pruefe(paket, &mut probleme);
    crate::punktmerkmale::pruefe(paket, &mut probleme);
    crate::weihevergabe::pruefe(paket, &mut probleme);
    crate::animal_validation::pruefe_tierkataloge(paket, &mut probleme);
    crate::paket_sonderfertigkeiten::pruefe_ersetzungen(paket, &mut probleme);
    for (id, zauber) in &paket.kataloge.zauber {
        crate::spell_validation::pruefe_zauber(id.as_str(), zauber, paket, &mut probleme);
    }
    for (id, liturgie) in &paket.kataloge.liturgie {
        crate::liturgy_validation::pruefe_liturgie(id.as_str(), liturgie, paket, &mut probleme);
    }
    for (id, ritual) in &paket.kataloge.ritual {
        crate::ritual_validation::pruefe_ritual(id.as_str(), ritual, paket, &mut probleme);
    }
    for (id, weihe) in &paket.kataloge.weihe {
        crate::liturgy_validation::pruefe_weihe(id.as_str(), weihe, paket, &mut probleme);
    }

    for (id, sf) in &paket.kataloge.sonderfertigkeit {
        if sf.exklusive_variantenwahl && !exklusive_variantenwahl_gueltig(sf, paket) {
            problem(&mut probleme, "SF_EXKLUSIVE_VARIANTENWAHL_UNGUELTIG",
                &format!("/kataloge/sonderfertigkeit/{}/exklusive_variantenwahl", id.as_str()),
                &sf.quelle, "Eine exklusive Variantenwahl benötigt eine SF ab Schema 27 mit festen Varianten ohne eigene Kosten oder freie Ausprägung.");
        }
        pruefe_ersatzverbilligungsziele(sf, paket, &mut probleme);
        pruefe_sf_wirkungen(sf, paket, &mut probleme);
        if let crate::Regelverbreitung::Speziell { regel } = &sf.verbreitung {
            crate::ritual_validation::pruefe_belege(
                regel,
                &format!("/kataloge/sonderfertigkeit/{}/verbreitung", id.as_str()),
                &sf.quelle,
                paket,
                &mut probleme,
            );
        }
    }
    for (id, fertigkeit) in &paket.kataloge.fertigkeit {
        pruefe_fertigkeit(id.as_str(), fertigkeit, paket, &mut probleme);
    }

    for (id, gegenstand) in &paket.kataloge.ausruestung {
        if gegenstand
            .preis_silbertaler
            .is_some_and(|p| !p.is_finite() || p < 0.0)
        {
            problem(
                &mut probleme,
                "AUSRUESTUNG_PREIS_UNGUELTIG",
                &format!("/kataloge/ausruestung/{}/preis_silbertaler", id.as_str()),
                &gegenstand.quelle,
                "Ein angegebener Kaufpreis muss endlich und nichtnegativ sein.",
            );
        }
    }
    for (id, gruppe) in &paket.kataloge.altersgrundgruppe {
        if gruppe.freies_alter_ohne_obergrenze
            && (paket.manifest.schema_version.wert() < 25
                || paket
                    .referenzindex
                    .altersgrundgruppe
                    .get(id)
                    .and_then(|index| index.ursprungs_schema_version)
                    .is_none_or(|version| version.wert() < 25))
        {
            problem(
                &mut probleme,
                "ALTERSGRUNDGRUPPE_SCHEMA_UNGUELTIG",
                &format!("/kataloge/altersgrundgruppe/{}/freies_alter_ohne_obergrenze", id.as_str()),
                &gruppe.quelle,
                "Eine freie Alterswahl ohne Obergrenze benötigt eine Altersgrundgruppe ab Schema 25.",
            );
        }
    }
    for (id, rasse) in &paket.kataloge.rasse {
        for (ordinal, tabelle) in rasse.aussehen.wuerfeltabellen.iter().enumerate() {
            pruefe_wuerfeltabelle(
                tabelle,
                &format!(
                    "/kataloge/rasse/{}/aussehen/wuerfeltabellen/{ordinal}",
                    id.as_str()
                ),
                &rasse.quelle,
                &mut probleme,
            );
        }
    }

    for (id, variante) in &paket.kataloge.rassenvariante {
        if let Some(basis) = paket.kataloge.rasse.get(&variante.basis_id) {
            let erwartet = match variante.kostenart {
                Kostenart::Aufschlag => basis.kosten.effektive_gp + variante.gp_angabe,
                Kostenart::Gesamt | Kostenart::Profilabhaengig => variante.gp_angabe,
            };
            if variante.effektive_gp != erwartet {
                problem(
                    &mut probleme,
                    "RASSENVARIANTE_PREIS_FALSCH",
                    &format!("/kataloge/rassenvariante/{}/effektive_gp", id.as_str()),
                    &variante.quelle,
                    "Der effektive Variantenpreis stimmt nicht mit Kostenart, Basis und GP-Angabe überein.",
                );
            }
        }
        pruefe_operationen(
            &variante.operationen,
            &format!("/kataloge/rassenvariante/{}/operationen", id.as_str()),
            &variante.quelle,
            "RASSENVARIANTE_VERERBUNG_UNEINDEUTIG",
            &mut probleme,
        );
        if id.as_str() == "wilde-zwerge"
            && variante
                .operationen
                .iter()
                .any(|operation| match operation {
                    Paketoperation::WertAddieren { ziel, .. }
                    | Paketoperation::WertErsetzen { ziel, .. } => {
                        ziel.art == Wertzielart::Eigenschaft
                            && ziel.eigenschaft == Some(RegelEigenschaft::Ff)
                    }
                    Paketoperation::EigenschaftsmodifikatorenErsetzen { werte } => werte
                        .get(&RegelEigenschaft::Ff)
                        .is_some_and(|wert| *wert != 0),
                    _ => false,
                })
        {
            problem(
                &mut probleme,
                "WILDER_ZWERG_UEBERSICHTSWERT_VERWENDET",
                &format!("/kataloge/rassenvariante/{}/operationen", id.as_str()),
                &variante.quelle,
                "Der fehlerhafte FF-Übersichtswert für Wilde Zwerge darf nicht verwendet werden.",
            );
        }
    }
    for (id, variante) in &paket.kataloge.kulturvariante {
        if !kulturvarianten_wahlgruppen_gueltig(paket, id) {
            problem(
                &mut probleme,
                "KULTURVARIANTE_WAHLGRUPPEN_UNGUELTIG",
                &format!("/kataloge/kulturvariante/{}/wahlgruppen", id.as_str()),
                &variante.quelle,
                "Talentwahlen benötigen Schema 29; Ersetzungen Schema 32 und eine passende Grundkulturwahl. Gruppen und Talentoptionen müssen eindeutig und gültig sein.",
            );
        }
        pruefe_operationen(
            &variante.operationen,
            &format!("/kataloge/kulturvariante/{}/operationen", id.as_str()),
            &variante.quelle,
            "PAKETOPERATION_WIDERSPRUCH",
            &mut probleme,
        );
    }
    for (id, profession) in paket
        .kataloge
        .profession
        .iter()
        .chain(paket.kataloge.professionsvariante.iter())
    {
        crate::ritual_validation::pruefe_profession(profession, paket, &mut probleme);
        pruefe_operationen(
            &profession.operationen,
            &format!("/kataloge/profession/{}/operationen", id.as_str()),
            &profession.quelle,
            "PAKETOPERATION_WIDERSPRUCH",
            &mut probleme,
        );
    }

    probleme.sort_by(|links, rechts| {
        links
            .pfad
            .as_str()
            .cmp(rechts.pfad.as_str())
            .then_with(|| links.code.as_str().cmp(rechts.code.as_str()))
            .then_with(|| links.meldung.cmp(&rechts.meldung))
    });
    probleme.dedup();
    probleme
}

/// Historische leere Listen bleiben unverändert; neue Talentwahlen sind an
/// Paket- und Ursprungsschema gebunden und dürfen keine fremden Kataloge wählen.
pub fn kulturvarianten_wahlgruppen_gueltig(
    paket: &Regelpaket,
    id: &heldenprogramm_domain::KatalogId,
) -> bool {
    let Some(v) = paket.kataloge.kulturvariante.get(id) else {
        return false;
    };
    if v.wahlgruppen.is_empty() && v.ersetzte_kulturwahlgruppen.is_empty() {
        return true;
    }
    let mut ids = BTreeSet::new();
    paket.manifest.schema_version.wert() >= 29
        && paket
            .referenzindex
            .kulturvariante
            .get(id)
            .and_then(|i| i.ursprungs_schema_version)
            .is_some_and(|s| s.wert() >= 29)
        && (v.ersetzte_kulturwahlgruppen.is_empty() || (
            paket.manifest.schema_version.wert() >= 32
            && paket.referenzindex.kulturvariante.get(id).and_then(|i| i.ursprungs_schema_version).is_some_and(|s| s.wert() >= 32)
            && v.ersetzte_kulturwahlgruppen.iter().all(|g| {
                g.ausschluss_wahlgruppen.is_empty() && paket.kataloge.kultur.get(&v.basis_id).is_some_and(|k| {
                    k.varianten.contains(id) && k.talentwerte.iter().any(|w| matches!(w, WertOderWahlgruppe::Wahl { gruppe } if gruppe.id == g.id && g.optionen.iter().all(|o| gruppe.optionen.contains(o))))
                })
            })
        ))
        && v.wahlgruppen.iter().chain(&v.ersetzte_kulturwahlgruppen).all(|g| {
            let optionen: BTreeSet<_> = g
                .optionen
                .iter()
                .filter_map(|r| match r {
                    RegeldatenKatalogreferenz::Aufgeloest {
                        katalogart: Katalogart::Fertigkeit,
                        id,
                    } if matches!(
                        paket.kataloge.fertigkeit.get(id),
                        Some(Fertigkeitseintrag::Talent { .. })
                    ) =>
                    {
                        Some(id)
                    }
                    _ => None,
                })
                .collect();
            ids.insert(&g.id)
                && g.minimum <= g.maximum
                && usize::from(g.maximum) <= optionen.len()
                && optionen.len() == g.optionen.len()
                && g.ausgeschlossene_optionen
                    .iter()
                    .all(|id| optionen.contains(id))
                && g.ausschluss_wahlgruppen
                    .iter()
                    .all(|id| id != &g.id && v.wahlgruppen.iter().any(|andere| &andere.id == id))
        })
}

fn pruefe_sf_wirkungen(
    sf: &Sonderfertigkeitseintrag,
    paket: &Regelpaket,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    let schema_gueltig = paket.manifest.schema_version.wert() >= 28
        && paket
            .referenzindex
            .sonderfertigkeit
            .get(&sf.id)
            .and_then(|index| index.ursprungs_schema_version)
            .is_some_and(|version| version.wert() >= 28);
    let basis = format!("/kataloge/sonderfertigkeit/{}", sf.id.as_str());
    for (ordinal, variante) in sf.varianten.iter().enumerate() {
        if !variante.wirkungen.is_empty() && !schema_gueltig {
            problem(
                probleme,
                "SF_VARIANTENWIRKUNGEN_SCHEMA_UNGUELTIG",
                &format!("{basis}/varianten/{ordinal}/wirkungen"),
                &variante.quelle,
                "Variantenwirkungen benötigen eine Sonderfertigkeit und ein Paket ab Schema 28.",
            );
        }
    }
    for (pfad, wirkungen, quelle) in
        std::iter::once((format!("{basis}/wirkungen"), &sf.wirkungen, &sf.quelle)).chain(
            sf.varianten.iter().enumerate().map(|(ordinal, variante)| {
                (
                    format!("{basis}/varianten/{ordinal}/wirkungen"),
                    &variante.wirkungen,
                    &variante.quelle,
                )
            }),
        )
    {
        for (ordinal, wirkung) in wirkungen.iter().enumerate() {
            let crate::Sonderfertigkeitswirkung::WaffenloserStilbonus {
                talent,
                attacke,
                parade,
            } = wirkung
            else {
                continue;
            };
            let ziel_gueltig = match talent {
                RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Fertigkeit,
                    id,
                } => matches!(
                    paket.kataloge.fertigkeit.get(id),
                    Some(Fertigkeitseintrag::Talent {
                        gruppe: Talentgruppe::Kampf,
                        probe: Talentprobe::Kampftechnik {
                            kampfart: crate::Kampftalentart::WaffenloserKampf
                        },
                        ..
                    })
                ),
                _ => false,
            };
            if !schema_gueltig
                || !ziel_gueltig
                || !(0..=2).contains(attacke)
                || !(0..=2).contains(parade)
                || (*attacke == 0 && *parade == 0)
            {
                problem(probleme, "SF_WAFFENLOSER_STILBONUS_UNGUELTIG",
                    &format!("{pfad}/{ordinal}"), quelle,
                    "Ein waffenloser Stilbonus benötigt Schema 28, ein aufgelöstes waffenloses Kampftalent und AT/PA-Boni von 0 bis 2 mit mindestens einem positiven Wert.");
            }
        }
    }
}

fn exklusive_variantenwahl_gueltig(sf: &Sonderfertigkeitseintrag, paket: &Regelpaket) -> bool {
    paket.manifest.schema_version.wert() >= 27
        && paket
            .referenzindex
            .sonderfertigkeit
            .get(&sf.id)
            .and_then(|i| i.ursprungs_schema_version)
            .is_some_and(|v| v.wert() >= 27)
        && !sf.varianten.is_empty()
        && sf.varianten.iter().all(|v| v.kosten.is_none())
        && sf.freie_auspraegung.is_none()
}

fn pruefe_ersatzverbilligungsziele(
    quelle: &Sonderfertigkeitseintrag,
    paket: &Regelpaket,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    if quelle.ersatzverbilligungsziele.is_empty() {
        return;
    }
    let mut gesehen = BTreeSet::new();
    let gueltig = paket.manifest.schema_version.wert() >= 26
        && paket
            .referenzindex
            .sonderfertigkeit
            .get(&quelle.id)
            .and_then(|index| index.ursprungs_schema_version)
            .is_some_and(|version| version.wert() >= 26)
        && quelle.ersatzverbilligung_uebertragbar
        && (quelle.varianten.is_empty()
            || (paket.manifest.schema_version.wert() >= 75
                && paket
                    .referenzindex
                    .sonderfertigkeit
                    .get(&quelle.id)
                    .and_then(|i| i.ursprungs_schema_version)
                    .is_some_and(|v| v.wert() >= 75)
                && !quelle.exklusive_variantenwahl
                && quelle.varianten.iter().all(|v| v.kosten.is_none())))
        && quelle.freie_auspraegung.is_none()
        && quelle.ersatzverbilligungsziele.iter().all(|ziel| {
            let RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Sonderfertigkeit,
                id,
            } = ziel
            else {
                return false;
            };
            id != &quelle.id
                && gesehen.insert(id)
                && paket
                    .kataloge
                    .sonderfertigkeit
                    .get(id)
                    .is_some_and(|definition| {
                        definition.freie_auspraegung.is_none()
                            && (definition.varianten.is_empty()
                                || (definition.exklusive_variantenwahl
                                    && exklusive_variantenwahl_gueltig(definition, paket)
                                    && paket
                                        .referenzindex
                                        .sonderfertigkeit
                                        .get(&quelle.id)
                                        .and_then(|i| i.ursprungs_schema_version)
                                        .is_some_and(|v| v.wert() >= 27)))
                    })
        });
    if !gueltig {
        problem(
            probleme,
            "SF_ERSATZVERBILLIGUNGSZIELE_UNGUELTIG",
            &format!("/kataloge/sonderfertigkeit/{}/ersatzverbilligungsziele", quelle.id.as_str()),
            &quelle.quelle,
            "Ersatzverbilligungsziele ab Schema 26 benötigen eine übertragbare Quelle und eindeutige andere Ziele. Ab Schema 75 sind feste Quellvarianten ohne Sonderpreis zulässig.",
        );
    }
}

pub(crate) fn pruefe_sf_vergaben<'a>(
    operationen: impl IntoIterator<Item = &'a Paketoperation>,
    pfad: &str,
    paket: &Regelpaket,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    use crate::Sonderfertigkeitsparameterbindung;
    let operationen = operationen.into_iter().collect::<Vec<_>>();
    let mut lokale_ids = BTreeSet::new();
    for operation in &operationen {
        let (Paketoperation::SonderfertigkeitVergeben { id, quelle, .. }
        | Paketoperation::SonderfertigkeitErsetzen { id, quelle, .. }
        | Paketoperation::SonderfertigkeitAlternative { id, quelle, .. }) = operation
        else {
            continue;
        };
        if !lokale_ids.insert(id) {
            problem(
                probleme,
                "SF_VERGABE_DOPPELT",
                pfad,
                quelle,
                "Paketplätze und SF-Alternativen benötigen eindeutige lokale IDs.",
            );
        }
        if let Paketoperation::SonderfertigkeitAlternative {
            beschreibung,
            vergabe,
            optionen,
            ..
        } = operation
        {
            let mut option_ids = BTreeSet::new();
            let mut familien = BTreeSet::new();
            if beschreibung.trim().is_empty() || optionen.len() < 2 || !optionen.iter().all(|o| {
                let ref_ok = matches!(&o.sonderfertigkeit, RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Sonderfertigkeit, id,
                } if familien.insert(id));
                option_ids.insert(&o.id) && ref_ok && !matches!(&o.variante,
                    Sonderfertigkeitsparameterbindung::Auswahl { ausschluss_slots, .. } if !ausschluss_slots.is_empty())
            }) {
                problem(probleme, "SF_ALTERNATIVE_UNGUELTIG", pfad, quelle, "Eine Alternative benötigt mindestens zwei eindeutige SF-Zweige und eine Beschreibung; die Varianten eines Zweigs bleiben innerhalb dieses Zweigs.");
            }
            for option in optionen {
                let op = Paketoperation::SonderfertigkeitVergeben {
                    id: option.id.clone(),
                    sonderfertigkeit: option.sonderfertigkeit.clone(),
                    vergabe: *vergabe,
                    variante: option.variante.clone(),
                    quelle: (*quelle).clone(),
                };
                pruefe_sf_vergaben([&op], pfad, paket, probleme);
            }
        }
    }
    let vergaben = operationen
        .into_iter()
        .filter_map(|operation| match operation {
            Paketoperation::SonderfertigkeitVergeben {
                id,
                sonderfertigkeit,
                variante,
                quelle,
                ..
            }
            | Paketoperation::SonderfertigkeitErsetzen {
                id,
                sonderfertigkeit,
                variante,
                quelle,
                ..
            } => Some((id, sonderfertigkeit, variante, quelle)),
            _ => None,
        })
        .collect::<Vec<_>>();
    let mut gesehen = BTreeSet::new();
    for (id, referenz, bindung, quelle) in &vergaben {
        let definition = match referenz {
            RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Sonderfertigkeit,
                id,
            } => paket.kataloge.sonderfertigkeit.get(id),
            _ => None,
        };
        let kennt = |id: &heldenprogramm_domain::KatalogId| {
            definition.is_some_and(|sf| sf.varianten.iter().any(|v| &v.id == id))
        };
        let gueltig = match bindung {
            Sonderfertigkeitsparameterbindung::OhneParameter => definition
                .is_some_and(|sf| sf.varianten.is_empty() && sf.freie_auspraegung.is_none()),
            Sonderfertigkeitsparameterbindung::Benannt => definition.is_some_and(|sf| {
                sf.freie_auspraegung
                    .as_ref()
                    .is_some_and(|s| !s.trim().is_empty())
            }),
            Sonderfertigkeitsparameterbindung::Kontextauswahl {
                beschreibung,
                optionen,
            } => {
                let mut varianten = BTreeSet::new();
                !beschreibung.trim().is_empty()
                    && !optionen.is_empty()
                    && optionen.iter().all(|o| {
                        kennt(&o.variante)
                            && varianten.insert(&o.variante)
                            && !o.bezeichnung.trim().is_empty()
                    })
            }
            Sonderfertigkeitsparameterbindung::Ausstehend { detail, .. } => {
                definition.is_some() && !detail.trim().is_empty()
            }
            Sonderfertigkeitsparameterbindung::Fest { id } => kennt(id),
            Sonderfertigkeitsparameterbindung::Auswahl {
                optionen,
                ausschluss_slots,
            } => {
                !optionen.is_empty()
                    && optionen.iter().all(kennt)
                    && ausschluss_slots.iter().all(|slot| {
                        slot != *id
                            && vergaben
                                .iter()
                                .filter(|(ziel, _, _, _)| *ziel == slot)
                                .count()
                                == 1
                            && vergaben
                                .iter()
                                .any(|(ziel, sf, _, _)| *ziel == slot && sf == referenz)
                    })
            }
        };
        if !gesehen.insert(*id) || !gueltig {
            problem(probleme, "SF_VERGABE_UNGUELTIG", pfad, quelle, "Die Paketvergabe benötigt eine eindeutige lokale ID, eine bekannte Sonderfertigkeitsvariante und gültige Ausschlussbezüge auf andere Vergaben derselben Sonderfertigkeit.");
        }
    }
}

fn pruefe_fertigkeit(
    id: &str,
    fertigkeit: &Fertigkeitseintrag,
    paket: &Regelpaket,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    let pfad = format!("/kataloge/fertigkeit/{id}");
    if fertigkeit.id().as_str() != id {
        problem(
            probleme,
            "TALENT_ID_ABWEICHEND",
            &pfad,
            fertigkeit.quelle(),
            "Katalogschlüssel und Eintrags-ID stimmen nicht überein.",
        );
    }

    if let Fertigkeitseintrag::Ritualkenntnis { probe, .. } = fertigkeit {
        crate::ritual_validation::pruefe_kenntnis(
            probe,
            &pfad,
            fertigkeit.quelle(),
            paket,
            probleme,
        );
    }
    let Fertigkeitseintrag::Talent {
        gruppe,
        aktivierung,
        probe,
        maximum,
        ersatzfertigkeiten,
        abhaengige_referenzen,
        quelle,
        ..
    } = fertigkeit
    else {
        return;
    };

    let probe_passt = matches!(
        (gruppe, probe),
        (Talentgruppe::Kampf, Talentprobe::Kampftechnik { .. })
            | (Talentgruppe::Sprache, Talentprobe::Sprache { .. })
            | (Talentgruppe::Schrift, Talentprobe::Schrift { .. })
            | (
                Talentgruppe::Koerperlich
                    | Talentgruppe::Gesellschaftlich
                    | Talentgruppe::Natur
                    | Talentgruppe::Wissen
                    | Talentgruppe::Handwerk,
                Talentprobe::Eigenschaftsprobe { .. }
            )
    );
    if !probe_passt {
        problem(
            probleme,
            "TALENT_PROBE_UNGUELTIG",
            &format!("{pfad}/probe"),
            quelle,
            "Talentgruppe und Probeart passen nicht zusammen.",
        );
    }

    let aktivierung_passt = match gruppe {
        Talentgruppe::Sprache | Talentgruppe::Schrift => {
            *aktivierung == Talentaktivierung::Sprachabhaengig
        }
        _ => *aktivierung != Talentaktivierung::Sprachabhaengig,
    };
    if !aktivierung_passt {
        problem(
            probleme,
            "TALENT_AKTIVIERUNG_UNGUELTIG",
            &format!("{pfad}/aktivierung"),
            quelle,
            "Die Aktivierungsart ist für diese Talentgruppe nicht zulässig.",
        );
    }

    match maximum {
        Talentmaximum::EigenschaftPlus {
            eigenschaften,
            normal,
            begabung,
        } => {
            if eigenschaften.is_empty() || normal >= begabung {
                problem(
                    probleme,
                    "TALENT_MAXIMUM_UNGUELTIG",
                    &format!("{pfad}/maximum"),
                    quelle,
                    "Das eigenschaftsabhängige Maximum benötigt Eigenschaften und ein höheres Begabungsmaximum.",
                );
            }
        }
        Talentmaximum::Komplexitaet { .. }
            if !matches!(gruppe, Talentgruppe::Sprache | Talentgruppe::Schrift) =>
        {
            problem(
                probleme,
                "TALENT_MAXIMUM_UNGUELTIG",
                &format!("{pfad}/maximum"),
                quelle,
                "Ein komplexitätsabhängiges Maximum ist nur für Sprachen und Schriften zulässig.",
            );
        }
        Talentmaximum::Komplexitaet { .. } => {}
    }

    for (ordinal, ersatz) in ersatzfertigkeiten.iter().enumerate() {
        let RegeldatenKatalogreferenz::Aufgeloest {
            katalogart,
            id: ziel,
        } = &ersatz.fertigkeit
        else {
            problem(
                probleme,
                "TALENT_ERSATZREFERENZ_UNGUELTIG",
                &format!("{pfad}/ersatzfertigkeiten/{ordinal}/fertigkeit"),
                quelle,
                "Ersatzfertigkeiten müssen innerhalb des vollständigen Talentkatalogs aufgelöst sein.",
            );
            continue;
        };
        if *katalogart != Katalogart::Fertigkeit
            || ziel.as_str() == id
            || !paket.kataloge.fertigkeit.contains_key(ziel)
        {
            problem(
                probleme,
                "TALENT_ERSATZREFERENZ_UNGUELTIG",
                &format!("{pfad}/ersatzfertigkeiten/{ordinal}/fertigkeit"),
                quelle,
                "Die Ersatzfertigkeit ist selbstreferenziell, falsch typisiert oder nicht vorhanden.",
            );
        }
    }

    for (ordinal, referenz) in abhaengige_referenzen.iter().enumerate() {
        let art = match referenz {
            RegeldatenKatalogreferenz::Aufgeloest { katalogart, .. }
            | RegeldatenKatalogreferenz::Ausstehend { katalogart, .. } => katalogart,
        };
        if !matches!(art, Katalogart::Ausruestung | Katalogart::Sonderfertigkeit) {
            problem(
                probleme,
                "TALENT_ABHAENGIGKEIT_UNGUELTIG",
                &format!("{pfad}/abhaengige_referenzen/{ordinal}"),
                quelle,
                "Talentabhängigkeiten dürfen nur auf Ausrüstung oder Sonderfertigkeiten verweisen.",
            );
        }
    }
}

fn pruefe_wuerfeltabelle(
    tabelle: &Wuerfeltabelle,
    pfad: &str,
    quelle: &Quellenreferenz,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    let minimum = i32::from(tabelle.wurf.anzahl) + i32::from(tabelle.wurf.bonus);
    let maximum = i32::from(tabelle.wurf.anzahl) * i32::from(tabelle.wurf.seiten)
        + i32::from(tabelle.wurf.bonus);
    let mut abgedeckt = BTreeSet::new();
    let mut ueberschneidung = false;

    for eintrag in &tabelle.eintraege {
        for wert in i32::from(eintrag.von)..=i32::from(eintrag.bis) {
            if !abgedeckt.insert(wert) {
                ueberschneidung = true;
            }
        }
    }

    if ueberschneidung {
        problem(
            probleme,
            "WUERFELTABELLE_UEBERSCHNEIDUNG",
            pfad,
            quelle,
            "Die Würfeltabelle enthält überlappende Intervalle.",
        );
    }
    if tabelle.bedingung.is_none() && (minimum..=maximum).any(|wert| !abgedeckt.contains(&wert)) {
        problem(
            probleme,
            "WUERFELTABELLE_UNVOLLSTAENDIG",
            pfad,
            quelle,
            "Die unbedingte Würfeltabelle deckt nicht alle möglichen Ergebnisse ab.",
        );
    }
}

fn pruefe_operationen(
    operationen: &[Paketoperation],
    pfad: &str,
    quelle: &Quellenreferenz,
    code: &str,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    let mut arten = BTreeMap::<String, BTreeSet<&'static str>>::new();
    for operation in operationen {
        let (ziel, art) = match operation {
            Paketoperation::WertAddieren { ziel, .. } => (wertziel(ziel), "addieren"),
            Paketoperation::WertErsetzen { ziel, .. } => (wertziel(ziel), "ersetzen"),
            Paketoperation::EigenschaftsmodifikatorenErsetzen { .. } => {
                ("eigenschaftsmodifikatoren".to_owned(), "ersetzen")
            }
            Paketoperation::GrundwertmodifikatorenErsetzen { .. } => {
                ("grundwertmodifikatoren".to_owned(), "ersetzen")
            }
            Paketoperation::TalentmodifikatorenErsetzen { .. } => {
                ("talentmodifikatoren".to_owned(), "ersetzen")
            }
            Paketoperation::GroessenformelErsetzen { .. } => {
                ("groessenformel".to_owned(), "ersetzen")
            }
            Paketoperation::GewichtsformelErsetzen { .. } => {
                ("gewichtsformel".to_owned(), "ersetzen")
            }
            _ => continue,
        };
        arten.entry(ziel).or_default().insert(art);
    }
    for (ziel, arten) in arten {
        if arten.len() > 1 {
            problem(
                probleme,
                code,
                pfad,
                quelle,
                &format!("Das Ziel {ziel} wird zugleich addiert und ersetzt."),
            );
        }
    }
}

fn wertziel(ziel: &Wertziel) -> String {
    let art = match ziel.art {
        Wertzielart::Eigenschaft => "eigenschaft",
        Wertzielart::Grundwert => "grundwert",
        Wertzielart::SozialstatusMinimum => "sozialstatus-minimum",
        Wertzielart::SozialstatusMaximum => "sozialstatus-maximum",
        Wertzielart::Talentwert => "talentwert",
        Wertzielart::Sprachwert => "sprachwert",
        Wertzielart::Asp => "asp",
        Wertzielart::Kap => "kap",
    };
    format!(
        "{art}:{}:{}",
        ziel.id.as_ref().map_or("", |id| id.as_str()),
        ziel.eigenschaft
            .map_or_else(String::new, |wert| format!("{wert:?}"))
    )
}

pub(crate) fn problem(
    probleme: &mut Vec<Regeldatenproblem>,
    code: &str,
    pfad: &str,
    quelle: &Quellenreferenz,
    meldung: &str,
) {
    probleme.push(Regeldatenproblem {
        code: Pruefcode::neu(code).expect("stabiler Prüfcode"),
        pfad: Pruefpfad::neu(pfad).expect("gültiger JSON-Pointer"),
        quelle: quelle.clone(),
        meldung: meldung.to_owned(),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::Wertausdruck;

    fn paket() -> Regelpaket {
        serde_json::from_str(include_str!(
            "../../rule-engine/tests/fixtures/neutral.rulepack.json"
        ))
        .unwrap()
    }

    #[test]
    fn akzeptiert_neutrales_paket() {
        assert!(pruefe_regeldaten(&paket()).is_empty());
    }

    #[test]
    fn ohne_parameter_erfordert_schema_77_und_eindeutige_sonderfertigkeit() {
        use crate::{
            Schemaversion, Sonderfertigkeitsparameterbindung, Sonderfertigkeitsvergabeart,
        };
        let mut p = paket();
        let sf = p.kataloge.sonderfertigkeit.values().next().unwrap();
        let op = Paketoperation::SonderfertigkeitVergeben {
            id: heldenprogramm_domain::KatalogId::neu("neutrale-vergabe").unwrap(),
            sonderfertigkeit: RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Sonderfertigkeit,
                id: sf.id.clone(),
            },
            vergabe: Sonderfertigkeitsvergabeart::Verbilligt,
            variante: Sonderfertigkeitsparameterbindung::OhneParameter,
            quelle: sf.quelle.clone(),
        };
        p.kataloge
            .kultur
            .values_mut()
            .next()
            .unwrap()
            .modifikationen = vec![op];
        let ungueltig = |p: &Regelpaket, code: &str| {
            pruefe_regeldaten(p).iter().any(|e| e.code.as_str() == code)
        };
        let schema = "SF_OHNE_PARAMETER_SCHEMA_UNGUELTIG";
        assert!(ungueltig(&p, schema));
        p.manifest.schema_version = Schemaversion::V77;
        assert!(ungueltig(&p, schema));
        p.referenzindex
            .kultur
            .values_mut()
            .next()
            .unwrap()
            .ursprungs_schema_version = Some(Schemaversion::V77);
        assert!(!ungueltig(&p, schema));
        assert!(!ungueltig(&p, "SF_VERGABE_UNGUELTIG"));
        p.kataloge
            .sonderfertigkeit
            .values_mut()
            .next()
            .unwrap()
            .freie_auspraegung = Some("Neutrale Benennung".into());
        assert!(ungueltig(&p, "SF_VERGABE_UNGUELTIG"));
    }

    #[test]
    fn paketvergaben_verlangen_bekannte_parameter_und_lokale_eindeutige_ids() {
        use crate::{
            Sonderfertigkeitsparameterbindung, Sonderfertigkeitsvariante,
            Sonderfertigkeitsvergabeart,
        };
        let mut paket = paket();
        let sf = paket.kataloge.sonderfertigkeit.values_mut().next().unwrap();
        let id = sf.id.clone();
        let quelle = sf.quelle.clone();
        let parameter = heldenprogramm_domain::KatalogId::neu("neutraler-parameter").unwrap();
        sf.varianten.push(Sonderfertigkeitsvariante {
            id: parameter.clone(),
            anzeig_name: "Neutraler Parameter".into(),
            voraussetzungen: vec![],
            verbreitung: None,
            kosten: None,
            wirkungen: Vec::new(),
            quelle: quelle.clone(),
        });
        let operation = Paketoperation::SonderfertigkeitVergeben {
            id: heldenprogramm_domain::KatalogId::neu("neutrale-vergabe").unwrap(),
            sonderfertigkeit: RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Sonderfertigkeit,
                id,
            },
            vergabe: Sonderfertigkeitsvergabeart::Automatisch,
            variante: Sonderfertigkeitsparameterbindung::Fest {
                id: parameter.clone(),
            },
            quelle,
        };
        paket
            .kataloge
            .kultur
            .values_mut()
            .next()
            .unwrap()
            .modifikationen = vec![operation.clone()];
        assert!(pruefe_regeldaten(&paket).is_empty());
        paket
            .kataloge
            .kultur
            .values_mut()
            .next()
            .unwrap()
            .modifikationen
            .push(operation);
        assert!(pruefe_regeldaten(&paket)
            .iter()
            .any(|p| p.code.as_str() == "SF_VERGABE_UNGUELTIG"));
        paket
            .kataloge
            .kultur
            .values_mut()
            .next()
            .unwrap()
            .modifikationen
            .truncate(1);
        if let Paketoperation::SonderfertigkeitVergeben { variante, .. } = &mut paket
            .kataloge
            .kultur
            .values_mut()
            .next()
            .unwrap()
            .modifikationen[0]
        {
            *variante = Sonderfertigkeitsparameterbindung::Auswahl {
                optionen: BTreeSet::from([parameter]),
                ausschluss_slots: vec![heldenprogramm_domain::KatalogId::neu("unbekannt").unwrap()],
            };
        }
        assert!(pruefe_regeldaten(&paket)
            .iter()
            .any(|p| p.code.as_str() == "SF_VERGABE_UNGUELTIG"));
    }

    #[test]
    fn erkennt_luecke_und_ueberschneidung_stabil() {
        let mut luecke = paket();
        let rasse = luecke.kataloge.rasse.values_mut().next().unwrap();
        rasse.aussehen.wuerfeltabellen[0].eintraege[0].bis = 5;
        assert_eq!(
            pruefe_regeldaten(&luecke)[0].code.as_str(),
            "WUERFELTABELLE_UNVOLLSTAENDIG"
        );

        let mut ueberlappung = paket();
        let rasse = ueberlappung.kataloge.rasse.values_mut().next().unwrap();
        let mut zweiter = rasse.aussehen.wuerfeltabellen[0].eintraege[0].clone();
        zweiter.von = 5;
        rasse.aussehen.wuerfeltabellen[0].eintraege.push(zweiter);
        assert!(pruefe_regeldaten(&ueberlappung)
            .iter()
            .any(|problem| problem.code.as_str() == "WUERFELTABELLE_UEBERSCHNEIDUNG"));
    }

    #[test]
    fn erkennt_widerspruechliche_operationen() {
        let mut paket = paket();
        let variante = paket.kataloge.rassenvariante.values_mut().next().unwrap();
        let ziel = Wertziel {
            art: Wertzielart::Eigenschaft,
            id: None,
            eigenschaft: Some(RegelEigenschaft::Mu),
        };
        variante.operationen = vec![
            Paketoperation::WertAddieren {
                ziel: ziel.clone(),
                wert: Wertausdruck::Ganzzahl { wert: 1 },
            },
            Paketoperation::WertErsetzen {
                ziel,
                wert: Wertausdruck::Ganzzahl { wert: 2 },
            },
        ];

        assert!(pruefe_regeldaten(&paket)
            .iter()
            .any(|problem| { problem.code.as_str() == "RASSENVARIANTE_VERERBUNG_UNEINDEUTIG" }));
    }
}
