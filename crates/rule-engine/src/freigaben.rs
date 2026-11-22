use super::*;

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
