use super::*;

pub(super) const TALENTGRUPPE: &str =
    "Eine freiwillige Unfähigkeit für eine Talentgruppe benötigt die Zustimmung der Spielleitung.";

/// Bindet ausschließlich freigabepflichtige Hinweise an ihre konkrete Auswahl.
/// Regelverletzungen können durch diese Schnittstelle nicht freigegeben werden.
pub fn freigabekontext(
    held: &Heldenentwurf,
    ergebnis: &Pruefergebnis,
) -> Option<Entscheidungskontext> {
    if ergebnis.schweregrad != Pruefschweregrad::FreigabeErforderlich {
        return None;
    }
    let mut auswahl = Vec::new();
    if let Some(a) = &held.auswahlen {
        let pfad = ergebnis.pfad.as_str();
        if pfad.starts_with("/auswahlen/rasse") {
            auswahl.extend(a.rasse.iter().chain(&a.rassenvarianten).cloned());
        } else if pfad.starts_with("/auswahlen/kultur") {
            auswahl.extend(
                a.rasse
                    .iter()
                    .chain(&a.rassenvarianten)
                    .chain(a.kultur.iter())
                    .chain(&a.kulturvarianten)
                    .cloned(),
            );
        } else if pfad.starts_with("/auswahlen/profession") {
            auswahl.extend(
                a.rasse
                    .iter()
                    .chain(&a.rassenvarianten)
                    .chain(a.kultur.iter())
                    .chain(&a.kulturvarianten)
                    .chain(a.profession.iter())
                    .chain(&a.professionsvarianten)
                    .cloned(),
            );
        } else if ergebnis.code.as_str() == "UNFAEHIGKEIT_FREIGABE"
            && ergebnis.regel_id.as_str() == MERKMAL_REGEL
            && ergebnis.meldung == TALENTGRUPPE
        {
            let index = pfad.strip_prefix("/nachteile/")?.parse::<usize>().ok()?;
            let wahl = held.nachteile.as_ref()?.get(index)?;
            if wahl.automatisch
                || !wahl.voraussetzungen_erfuellt
                || !matches!(wahl.auspraegung, Merkmalsauspraegung::Boolean(true))
            {
                return None;
            }
            auswahl.push(wahl.katalog.clone());
            auswahl.extend(a.profession.iter().chain(&a.professionsvarianten).cloned());
        } else if ergebnis.code.as_str() == "MERKMAL_FREIGABE_ERFORDERLICH"
            && ergebnis.regel_id.as_str() == MERKMAL_REGEL
        {
            let (liste, index) = pfad.strip_prefix('/')?.split_once('/')?;
            let merkmale = match liste {
                "vorteile" => held.vorteile.as_ref()?,
                "nachteile" => held.nachteile.as_ref()?,
                _ => return None,
            };
            let merkmal = merkmale.get(index.parse::<usize>().ok()?)?;
            if merkmal.automatisch
                || ![
                    merkmalsdetails::freigabe(held, merkmal),
                    merkmalsdetails::vereinbarung(merkmal, merkmal.gp_wert_effektiv),
                    konzil::freigabetext(merkmal, true),
                    konzil::freigabetext(merkmal, false),
                ]
                .into_iter()
                .flatten()
                .any(|text| text == ergebnis.meldung)
            {
                return None;
            }
            auswahl.push(merkmal.katalog.clone());
            if heldenreferenz_id(&merkmal.katalog).is_some_and(|id| id.as_str() == "stubenhocker") {
                auswahl.extend(
                    a.rasse
                        .iter()
                        .chain(&a.rassenvarianten)
                        .chain(&a.kultur)
                        .chain(&a.kulturvarianten)
                        .cloned(),
                );
            }
            auswahl.extend(a.profession.iter().chain(&a.professionsvarianten).cloned());
        } else if ergebnis.code.as_str() == besonderer_besitz::STUFE_FREIGABE
            && pfad == besonderer_besitz::PFAD
        {
            auswahl.push(a.profession.as_ref()?.clone());
            auswahl.push(
                besonderer_besitz::entscheidung(held)
                    .ok()
                    .flatten()?
                    .clone(),
            );
        } else {
            // Unbekannte Freigabearten sind ohne explizite Kontextprojektion
            // nicht automatisch freigebbar.
            return None;
        }
    }
    auswahl.sort_by_key(referenz_sortierschluessel);
    Some(Entscheidungskontext {
        code: ergebnis.code.clone(),
        pfad: ergebnis.pfad.clone(),
        anlass: ergebnis.meldung.clone(),
        auswahl,
    })
}

pub fn entscheidung_gilt(
    held: &Heldenentwurf,
    entscheidung: &Entscheidung,
    ergebnis: &Pruefergebnis,
) -> bool {
    entscheidung.regel_id == ergebnis.regel_id
        && entscheidung.entscheidung == Entscheidungswert::Akzeptiert
        && !entscheidung.begruendung.trim().is_empty()
        && !entscheidung.entschieden_von.trim().is_empty()
        && held
            .regelprofil
            .spielleiterentscheidungen
            .contains(&entscheidung.id)
        && entscheidung.kontext.is_some()
        && entscheidung.kontext == freigabekontext(held, ergebnis)
}
