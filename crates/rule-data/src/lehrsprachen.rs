use super::*;

pub(crate) fn pruefe(paket: &Regelpaket, probleme: &mut Vec<Regeldatenproblem>) {
    for (art, eintraege, index) in [
        (
            "profession",
            &paket.kataloge.profession,
            &paket.referenzindex.profession,
        ),
        (
            "professionsvariante",
            &paket.kataloge.professionsvariante,
            &paket.referenzindex.professionsvariante,
        ),
    ] {
        for (id, beruf) in eintraege {
            if beruf.lehrsprachen.is_empty() {
                continue;
            }
            let ursprung = index.get(id).and_then(|i| i.ursprungs_schema_version);
            let fehler = if paket.manifest.schema_version.wert() < 33
                || ursprung.is_none_or(|v| v.wert() < 33)
            {
                Some("Lehrsprachen benötigen mindestens Schema 33 für Paket und Ursprung.")
            } else {
                pruefe_eintrag(paket, beruf).err()
            };
            if let Some(text) = fehler {
                validation::problem(
                    probleme,
                    "LEHRSPRACHEN_UNGUELTIG",
                    &format!("/kataloge/{art}/{}/lehrsprachen", id.as_str()),
                    &beruf.quelle,
                    text,
                );
            }
        }
    }
}

fn pruefe_eintrag(paket: &Regelpaket, beruf: &Professionseintrag) -> Result<(), &'static str> {
    if beruf.lehrsprachen.len() > 2 {
        return Err("Je Eintrag sind höchstens zwei Lehrsprachen zulässig.");
    }
    let mut sprachen = BTreeSet::new();
    let mut gruppen = BTreeSet::new();
    for eintrag in &beruf.lehrsprachen {
        let ziele = match eintrag {
            Lehrsprache::Referenz { referenz } => std::slice::from_ref(referenz),
            Lehrsprache::Wahl {
                gruppe,
                bonus_andere,
            } => {
                if !sprachprofile::einzelwahl(gruppe)
                    || gruppe.optionen.len() < 2
                    || !matches!(gruppe.wert_je_wahl, Wertausdruck::Ganzzahl { wert: 0 })
                {
                    return Err("Eine Lehrsprachenwahl benötigt genau eine Entscheidung aus mindestens zwei Optionen ohne Zusatzbedingungen, Punktbudget oder eigenen Talentwert.");
                }
                if bonus_andere.is_some_and(|wert| wert == 0 || gruppe.optionen.len() != 2) {
                    return Err("Der Bonus auf die andere Sprache muss positiv sein und setzt genau zwei Optionen voraus.");
                }
                if !gruppen.insert(&gruppe.id) {
                    return Err("Zwei Lehrsprachenwahlen verwenden dieselbe Gruppen-ID.");
                }
                &gruppe.optionen
            }
        };
        for ziel in ziele {
            let Some(id) = sprachprofile::sprachtalent(paket, ziel) else {
                return Err("Das Ziel einer Lehrsprache muss ein vorhandenes Sprachtalent sein.");
            };
            if !sprachen.insert(id) {
                return Err("Jede Sprache darf im selben Eintrag nur einmal als Lehrsprache oder Wahloption vorkommen.");
            }
        }
    }
    if !gruppen.is_empty() {
        let belegt = belegte_ids(beruf);
        if gruppen.iter().any(|id| belegt.contains(id.as_str())) {
            return Err(
                "Die Gruppen-ID einer Lehrsprache wird bereits im selben Eintrag verwendet.",
            );
        }
    }
    Ok(())
}

/// Auch momentan inaktive Wahlen müssen bei einem Kontextwechsel eindeutig bleiben.
pub(super) fn belegte_ids(beruf: &Professionseintrag) -> BTreeSet<String> {
    let mut ids = grundausruestung::belegte_wahl_ids(beruf, true);
    ids.extend(
        beruf
            .variantenwahlgruppen
            .iter()
            .map(|g| g.id.as_str().to_owned()),
    );
    let bedingt = beruf
        .ritualpaket
        .iter()
        .flat_map(|paket| &paket.bedingte_rituale)
        .flat_map(|regel| regel.rituale.iter().chain(&regel.verbilligte_rituale));
    for eintrag in beruf.ausruestung.iter().chain(bedingt) {
        if let ReferenzOderWahlgruppe::Wahl { gruppe } = eintrag {
            ids.insert(gruppe.id.as_str().to_owned());
        }
    }
    sprachprofile::ergaenze_ids(&mut ids, &beruf.operationen, &beruf.kontextregeln);
    ids
}
