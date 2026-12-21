//! Nur die Tiergestalten der aktiven Schule dürfen hier geändert werden.
//! Preise, Lernspalten und Eigenschaftsgrenzen liefert der Fachkern.
use super::*;
use heldenprogramm_contracts::{WizardGestaltzielDto, WizardTiergestaltDto};
use heldenprogramm_domain::{Quellenreferenz, Steigerung, Steigerungsgrund, Zauberzustand};
use heldenprogramm_rule_engine::{historische_ausbildung_im_pfad, tiergestalt_maximum};

fn herkunft(schule: &Quellenreferenz, art: &str) -> Quellenreferenz {
    let mut quelle = schule.clone();
    let hinweis = format!("Tiergestalt „{art}“ im Erstellungsassistenten gesteigert.");
    quelle.hinweis = Some(match &schule.hinweis {
        Some(text) => format!("{text} {hinweis}"),
        None => hinweis,
    });
    quelle
}

fn eigene_stufen(z: &Zauberzustand, start: i32, quelle: &Quellenreferenz) -> bool {
    let mut wert = start;
    for s in &z.steigerungen {
        if s.grund != Steigerungsgrund::Wertsteigerung
            || &s.quelle != quelle
            || s.von != Some(wert)
            || wert.checked_add(1) != Some(s.auf)
        {
            return false;
        }
        wert = s.auf;
    }
    wert == z.endwert
}

pub(super) fn formular(held: &Heldenentwurf, paket: &Regelpaket) -> Vec<WizardTiergestaltDto> {
    let Some((profil, regel)) = historische_ausbildung_im_pfad(held, paket) else {
        return vec![];
    };
    let Some(zeit) = held
        .ausbildungszeit
        .as_ref()
        .filter(|z| z.profil == profil.id)
    else {
        return vec![];
    };
    let wahlen = ausbildungszeit::tierformen(held, regel, zeit);
    let ungeprueft = held.pruefergebnisse.iter().any(|e| {
        wahlen.iter().any(|(_, _, pfad)| e.pfad.as_str() == pfad)
            && matches!(
                e.schweregrad,
                Pruefschweregrad::Fehler | Pruefschweregrad::FreigabeErforderlich
            )
    });
    let mut formen = Vec::new();
    for (id, art, _) in wahlen {
        let Some(z) = held.zauber.as_ref().and_then(|z| z.get(id)) else {
            continue;
        };
        let Some(start) = z.startwert_aus_paketen.filter(|&s| s > 0) else {
            continue;
        };
        if !z.aktiviert || referenz_id(&z.katalog) != Some(id.as_str()) {
            continue;
        }
        let tierart = art.to_owned();
        let maximum = tiergestalt_maximum(held, paket, id);
        let sperrgrund = if !eigene_stufen(z, start, &herkunft(&profil.quelle, &tierart)) {
            Some("Vorhandene Steigerungen stammen aus einem anderen Bearbeitungsweg und bleiben erhalten.".into())
        } else if z.steigerungen.is_empty() && (tierart.is_empty() || ungeprueft) {
            Some("Bitte zuerst alle Tierarten im Schritt Profession klären.".into())
        } else if z.steigerungen.is_empty() && maximum.is_none() {
            Some("Für die Obergrenze fehlen noch Eigenschaftswerte.".into())
        } else {
            None
        };
        formen.push(WizardTiergestaltDto {
            zauber: id.clone(),
            tierart,
            start,
            wert: z.endwert,
            maximum,
            ap: z
                .steigerungen
                .iter()
                .fold(0i32, |a, s| a.saturating_add(s.ap_kosten)),
            sperrgrund,
        });
    }
    formen
}

pub(super) fn setzen(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    ziele: BTreeMap<KatalogId, WizardGestaltzielDto>,
) -> Result<(), WizardAenderungsfehler> {
    let angebote = formular(held, paket);
    let Some((profil, _)) =
        historische_ausbildung_im_pfad(held, paket).filter(|_| !ziele.is_empty())
    else {
        return Err(eingabefehler(
            "Bitte eine Tiergestalt der gewählten Schule bestimmen.",
            "/zauber",
        ));
    };
    for (id, wahl) in ziele {
        let pfad = format!("/zauber/{}/steigerungen", id.as_str());
        let Some(form) = angebote
            .iter()
            .find(|f| f.zauber == id && f.tierart == wahl.tierart && f.wert == wahl.erwartet)
        else {
            return Err(eingabefehler(
                "Die Tiergestalt oder ihr Wert hat sich geändert. Bitte erneut prüfen.",
                &pfad,
            ));
        };
        if let Some(grund) = &form.sperrgrund {
            return Err(eingabefehler(grund, &pfad));
        }
        let maximum = form.maximum.unwrap_or(form.start).max(form.start);
        if !(form.start..=maximum).contains(&wahl.ziel) {
            return Err(eingabefehler(
                format!(
                    "Der Zielwert muss zwischen {} und {maximum} liegen.",
                    form.start
                ),
                &pfad,
            ));
        }
        let z = held
            .zauber
            .as_mut()
            .and_then(|z| z.get_mut(&id))
            .expect("geprüftes Angebot");
        let quelle = herkunft(&profil.quelle, &form.tierart);
        z.steigerungen = (form.start..wahl.ziel)
            .map(|von| Steigerung {
                grund: Steigerungsgrund::Wertsteigerung,
                von: Some(von),
                auf: von + 1,
                ap_kosten: 0,
                quelle: quelle.clone(),
            })
            .collect();
    }
    Ok(())
}
