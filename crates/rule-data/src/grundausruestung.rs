use super::*;

pub(crate) fn pruefe(paket: &Regelpaket, probleme: &mut Vec<Regeldatenproblem>) {
    for (id, gegenstand) in &paket.kataloge.ausruestung {
        if let Some(betrag) = gegenstand.paketgeld_silbertaler {
            if betrag == 0
                || gegenstand.art != Ausruestungsart::Gegenstand
                || gegenstand.preis_silbertaler.is_some()
                || gegenstand.als_besonderer_besitz_zulaessig
                || paket.manifest.schema_version.wert() < 64
                || paket
                    .referenzindex
                    .ausruestung
                    .get(id)
                    .and_then(|i| i.ursprungs_schema_version)
                    .is_none_or(|v| v.wert() < 64)
            {
                validation::problem(probleme,"PAKETGELD_UNGUELTIG",&format!("/kataloge/ausruestung/{}/paketgeld_silbertaler",id.as_str()),&gegenstand.quelle,
                "Ein fester Geldbetrag gehört zu einem nicht käuflichen Gegenstand der Grundausrüstung ab Schema 64.");
            }
        }
    }
    for ursprung in paketsonderfertigkeitsurspruenge(paket) {
        if ursprung.art == Katalogart::Professionsvariante
            && paket.manifest.schema_version.wert() >= 40
            && ursprung.schema_version.is_some_and(|v| v.wert() >= 40)
        {
            let profil = &paket.kataloge.professionsvariante[ursprung.id];
            if !kontextausruestung_gueltig(paket, profil) {
                validation::problem(probleme, "KONTEXTAUSRUESTUNG_UNGUELTIG",
                    &format!("/kataloge/professionsvariante/{}/kontextregeln", ursprung.id.as_str()),
                    &profil.quelle, "Zusätzliche Ausrüstung benötigt eine eindeutige Gegenstandsreferenz und einen Geschlechtsvergleich im Profil.");
            }
        }
        let mut definitionen = ursprung.operationen.iter().filter_map(|operation| {
            if let Paketoperation::Grundausruestung { definition } = operation {
                Some(definition)
            } else {
                None
            }
        });
        let Some(definition) = definitionen.next() else {
            continue;
        };
        let braucht_v24 = definition
            .gegenstaende
            .iter()
            .any(|g| !g.voraussetzungen.is_empty())
            || definition.wahlen.iter().any(|w| w.optional);
        let gueltig = ursprung.art == Katalogart::Profession
            && paket.manifest.schema_version.wert() >= 18
            && ursprung.schema_version.is_some_and(|v| v.wert() >= 18)
            && (!braucht_v24
                || (paket.manifest.schema_version.wert() >= 24
                    && ursprung.schema_version.is_some_and(|v| v.wert() >= 24)))
            && definitionen.next().is_none()
            && paket.kataloge.profession.get(ursprung.id).is_some_and(|p| {
                p.operationen
                    .iter()
                    .any(|op| matches!(op, Paketoperation::Grundausruestung { .. }))
                    && p.ausruestung.is_empty()
                    && definition_gueltig(paket, p, definition)
            });
        if !gueltig {
            validation::problem(
                probleme,
                "GRUNDAUSRUESTUNG_DEFINITION_UNGUELTIG",
                &format!("/kataloge/operationen/{}", ursprung.id.as_str()),
                &definition.quelle,
                "Grundausrüstung benötigt Schema 18 und eine gültige Basisprofession. Auswahlbedingungen und freiwillige Wahlen benötigen Schema 24.",
            );
        }
    }
}

// Vor Schema 40 wurden Verweise auf Ausrüstung in Operationen nur geprüft.
fn kontextausruestung_gueltig(paket: &Regelpaket, profil: &Professionseintrag) -> bool {
    let zuteilung = |op: &Paketoperation| {
        matches!(
            op,
            Paketoperation::ReferenzHinzufuegen {
                ziel: Sammlungsziel::Ausruestung,
                ..
            }
        )
    };
    if profil.operationen.iter().any(zuteilung) {
        return false;
    }
    let mut ids = BTreeSet::new();
    for r in &profil.kontextregeln {
        if !r.dann.iter().chain(&r.sonst).any(zuteilung) {
            continue;
        }
        let [Paketoperation::ReferenzHinzufuegen {
            ziel: Sammlungsziel::Ausruestung,
            referenz:
                RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Ausruestung,
                    id,
                },
        }] = r.dann.as_slice()
        else {
            return false;
        };
        let geschlechtswahl = matches!(
            &r.wenn,
            Bedingung::Vergleich {
                links: Wertausdruck::Geschlecht,
                operator: Vergleichsoperator::Gleich,
                rechts: Wertausdruck::Text { wert },
            } if matches!(wert.as_str(), "maennlich" | "weiblich" | "divers")
        );
        let derselbe = |referenz: &RegeldatenKatalogreferenz| matches!(referenz, RegeldatenKatalogreferenz::Aufgeloest { id: ziel, .. } if ziel == id);
        let bereits_enthalten = profil.ausruestung.iter().any(|a| match a {
            ReferenzOderWahlgruppe::Referenz { referenz } => derselbe(referenz),
            ReferenzOderWahlgruppe::Wahl { gruppe } => gruppe.optionen.iter().any(derselbe),
        });
        if !geschlechtswahl
            || !r.sonst.is_empty()
            || r.status != Katalogauswahlstatus::Standard
            || !matches!(r.regel, Regelreferenz::Aufgeloest { .. })
            || bereits_enthalten
            || !ids.insert(id)
            || !paket.referenzindex.ausruestung.contains_key(id)
            || paket
                .kataloge
                .ausruestung
                .get(id)
                .is_none_or(|e| e.art != Ausruestungsart::Gegenstand)
        {
            return false;
        }
    }
    true
}

fn definition_gueltig(
    paket: &Regelpaket,
    profession: &Professionseintrag,
    definition: &Grundausruestung,
) -> bool {
    let mut gegenstaende = BTreeSet::new();
    let mut eindeutiger_gegenstand = |referenz: &RegeldatenKatalogreferenz| {
        let RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Ausruestung,
            id,
        } = referenz
        else {
            return false;
        };
        paket.kataloge.ausruestung.get(id).is_some_and(|e| {
            e.art == Ausruestungsart::Gegenstand && paket.referenzindex.ausruestung.contains_key(id)
        }) && gegenstaende.insert(id.clone())
    };
    if definition.gegenstaende.is_empty()
        || !definition.gegenstaende.iter().all(|position| {
            (1..=1000).contains(&position.anzahl)
                && eindeutiger_gegenstand(&position.gegenstand)
                && position
                    .voraussetzungen
                    .iter()
                    .all(|bedingung| auswahlbedingung_gueltig(paket, bedingung))
        })
    {
        return false;
    }

    let mut ids = belegte_wahl_und_wirkungs_ids(profession, true);
    definition.wahlen.iter().all(|wahl| {
        !wahl.titel.trim().is_empty()
            && ids.insert(wahl.id.as_str().to_owned())
            && !wahl.optionen.is_empty()
            && wahl
                .optionen
                .iter()
                .all(|option| eindeutiger_gegenstand(&option.gegenstand))
            && talentbindung_gueltig(paket, profession, wahl)
    })
}

fn auswahlbedingung_gueltig(paket: &Regelpaket, bedingung: &Bedingung) -> bool {
    match bedingung {
        Bedingung::Alle { bedingungen } | Bedingung::MindestensEine { bedingungen } => {
            !bedingungen.is_empty()
                && bedingungen
                    .iter()
                    .all(|b| auswahlbedingung_gueltig(paket, b))
        }
        Bedingung::Nicht { bedingung } => auswahlbedingung_gueltig(paket, bedingung),
        Bedingung::Katalogauswahl {
            referenz: RegeldatenKatalogreferenz::Aufgeloest { katalogart, id },
            ..
        } => match katalogart {
            Katalogart::Rasse => paket.kataloge.rasse.contains_key(id),
            Katalogart::Rassenvariante => paket.kataloge.rassenvariante.contains_key(id),
            Katalogart::Kultur => paket.kataloge.kultur.contains_key(id),
            Katalogart::Kulturvariante => paket.kataloge.kulturvariante.contains_key(id),
            Katalogart::Profession => paket.kataloge.profession.contains_key(id),
            Katalogart::Professionsvariante => paket.kataloge.professionsvariante.contains_key(id),
            _ => false,
        },
        _ => false,
    }
}

fn talentbindung_gueltig(
    paket: &Regelpaket,
    profession: &Professionseintrag,
    wahl: &Grundausruestungswahl,
) -> bool {
    let Some(id) = &wahl.talentwahl else {
        return wahl
            .optionen
            .iter()
            .all(|option| option.kampftalent.is_none());
    };
    let Some(gruppe) = profession
        .wahlgruppen
        .iter()
        .find(|gruppe| &gruppe.id == id)
    else {
        return false;
    };
    if gruppe.minimum != 1 || gruppe.maximum != 1 || gruppe.punktebudget.is_some() {
        return false;
    }
    let mut talente = BTreeSet::new();
    for option in &gruppe.optionen {
        let RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Fertigkeit,
            id,
        } = option
        else {
            return false;
        };
        if !matches!(
            paket.kataloge.fertigkeit.get(id),
            Some(Fertigkeitseintrag::Talent {
                gruppe: Talentgruppe::Kampf,
                probe: Talentprobe::Kampftechnik {
                    kampfart: Kampftalentart::BewaffneterNahkampf
                },
                ..
            })
        ) || !talente.insert(id)
        {
            return false;
        }
    }
    let bindungen: Option<BTreeSet<_>> = wahl
        .optionen
        .iter()
        .map(|option| option.kampftalent.as_ref())
        .collect();
    bindungen.as_ref() == Some(&talente)
}

pub(crate) fn belegte_wahl_und_wirkungs_ids(
    profession: &Professionseintrag,
    besitz_einbeziehen: bool,
) -> BTreeSet<String> {
    let mut ids = belegte_wahl_ids(profession, besitz_einbeziehen);
    for operation in &profession.operationen {
        sammle_wirkungs_ids(operation, &mut ids);
    }
    ids
}

pub(crate) fn belegte_wahl_ids(
    profession: &Professionseintrag,
    besitz_einbeziehen: bool,
) -> BTreeSet<String> {
    let referenzwahl = |eintraege: &[ReferenzOderWahlgruppe], ids: &mut BTreeSet<String>| {
        for eintrag in eintraege {
            if let ReferenzOderWahlgruppe::Wahl { gruppe } = eintrag {
                ids.insert(gruppe.id.as_str().to_owned());
            }
        }
    };
    let mut ids = profession
        .wahlgruppen
        .iter()
        .map(|g| g.id.as_str().to_owned())
        .collect::<BTreeSet<_>>();
    if besitz_einbeziehen {
        referenzwahl(&profession.besonderer_besitz, &mut ids);
    }
    if let Some(magie) = &profession.magiepaket {
        referenzwahl(&magie.merkmale, &mut ids);
        referenzwahl(&magie.hauszauber, &mut ids);
        referenzwahl(&magie.sonderfertigkeiten, &mut ids);
        for wert in &magie.zauber {
            if let WertOderWahlgruppe::Wahl { gruppe } = wert {
                ids.insert(gruppe.id.as_str().to_owned());
            }
        }
    }
    if let Some(liturgie) = &profession.liturgiepaket {
        referenzwahl(&liturgie.liturgien, &mut ids);
        referenzwahl(&liturgie.verbilligte_liturgien, &mut ids);
    }
    if let Some(ritual) = &profession.ritualpaket {
        referenzwahl(&ritual.rituale, &mut ids);
        referenzwahl(&ritual.verbilligte_rituale, &mut ids);
        referenzwahl(&ritual.ritualgegenstaende, &mut ids);
    }
    ids
}

pub(crate) fn sammle_wirkungs_ids(operation: &Paketoperation, ids: &mut BTreeSet<String>) {
    match operation {
        Paketoperation::MerkmalVergeben { definition } => {
            ids.insert(definition.id.as_str().to_owned());
        }
        Paketoperation::SprachSchriftwahl { definition } => ids.extend(
            definition
                .fremdsprachen
                .iter()
                .map(|stufe| stufe.id.as_str().to_owned())
                .chain([
                    definition.mutterschrift.id.as_str().to_owned(),
                    definition.weitere_schrift.id.as_str().to_owned(),
                ]),
        ),
        Paketoperation::TalentwahlUmverteilung { definition } => ids.extend(
            definition
                .stufen
                .iter()
                .map(|stufe| stufe.id.as_str().to_owned())
                .chain(definition.talente.iter().map(|talent| {
                    format!(
                        "{}-umverteilung-{}",
                        definition.id.as_str(),
                        talent.as_str()
                    )
                })),
        ),
        _ => {}
    }
}
