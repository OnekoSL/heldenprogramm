use super::*;
use heldenprogramm_contracts::{
    WizardBesitzvorteilDto, WizardBesitzwahlDto, WizardBesitzwahlaenderungDto,
};
use heldenprogramm_domain::Paketwahl;
use heldenprogramm_rule_data::{
    besitzvorteil, RegeldatenKatalogreferenz, BESITZSTUFE_MAXIMUM, BESITZVORTEIL_ID,
};
use heldenprogramm_rule_engine::{
    besitzstufe, besitzwahl_angebot, besitzwahl_verfuegbar, gewaehlter_besitzgegenstand,
    ist_besitzwahl,
};

const PFAD: &str = "/ausruestung/besonderer_besitz";
const VORTEILPFAD: &str = "/vorteile/besonderer-besitz";

pub(super) fn vorteilformular(
    held: &Heldenentwurf,
    paket: &Regelpaket,
) -> Option<WizardBesitzvorteilDto> {
    besitzvorteil(paket)?;
    let stufe = besitzstufe(held).unwrap_or(0);
    let wahl_verfuegbar = besitzwahl_verfuegbar(held, paket);
    if !wahl_verfuegbar && stufe == 0 {
        return None;
    }
    Some(WizardBesitzvorteilDto {
        option: option(paket, Katalogart::Merkmal, BESITZVORTEIL_ID),
        stufe,
        maximum: BESITZSTUFE_MAXIMUM,
        wahl_verfuegbar,
    })
}

pub(super) fn setze_vorteil(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    stufe: i32,
) -> Result<(), WizardAenderungsfehler> {
    if !(0..=BESITZSTUFE_MAXIMUM).contains(&stufe) {
        return Err(eingabefehler(
            "Wähle eine Stufe von 1 bis 5 oder entferne den Vorteil.",
            VORTEILPFAD,
        ));
    }
    let formular = vorteilformular(held, paket)
        .filter(|f| f.wahl_verfuegbar || stufe == 0 || stufe == f.stufe)
        .ok_or_else(|| {
            eingabefehler(
                "Für diese Profession ist die Besitzwahl noch nicht verfügbar.",
                VORTEILPFAD,
            )
        })?;
    if stufe > 0 && formular.stufe == stufe {
        return Ok(());
    }
    let vorteile = held.vorteile.get_or_insert_with(Vec::new);
    vorteile.retain(|m| m.automatisch || referenz_id(&m.katalog) != Some(BESITZVORTEIL_ID));
    if stufe > 0 {
        vorteile.push(merkmal(
            paket,
            BESITZVORTEIL_ID,
            Merkmalsauspraegung::Stufe(stufe),
        )?);
    }
    Ok(())
}

pub(super) fn wahlformular(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    ergebnisse: &[heldenprogramm_domain::Pruefergebnis],
) -> Option<WizardBesitzwahlDto> {
    let stufe = besitzstufe(held)?;
    let angebot = besitzwahl_angebot(held, paket)?;
    let optionen: Vec<_> = angebot
        .gruppe
        .optionen
        .iter()
        .filter_map(|r| {
            if let RegeldatenKatalogreferenz::Aufgeloest { id, .. } = r {
                Some(option(paket, Katalogart::Ausruestung, id.as_str()))
            } else {
                None
            }
        })
        .collect();
    let gewaehlt = gewaehlter_besitzgegenstand(held)
        .and_then(referenz_id)
        .filter(|id| optionen.iter().any(|o| o.id.as_str() == *id))
        .map(katalog_id);
    let freigaben = if stufe > 1 && gewaehlt.is_some() {
        katalog::freigaben_aus_ergebnissen(held, ergebnisse, PFAD)
    } else {
        Vec::new()
    };
    Some(WizardBesitzwahlDto {
        stufe,
        optionen,
        gewaehlt,
        freigaben,
    })
}

pub(super) fn setze_wahl(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    aenderung: WizardBesitzwahlaenderungDto,
) -> Result<(), WizardAenderungsfehler> {
    let angebot = besitzwahl_angebot(held, paket).ok_or_else(|| {
        let meldung = if besitzstufe(held).is_some() {
            "Für das aktive Professionsprofil ist keine Besitzwahl verfügbar."
        } else {
            "Erwirb zuerst den Vorteil Besonderer Besitz."
        };
        eingabefehler(meldung, PFAD)
    })?;
    let gewaehlt = aenderung.gegenstand.map(|id| {
        if !angebot.gruppe.optionen.iter().any(|r| {
            matches!(r, RegeldatenKatalogreferenz::Aufgeloest { id: option, .. } if option == &id)
        }) {
            return Err(eingabefehler("Der Gegenstand gehört nicht zum aktiven Besitzangebot.", PFAD));
        }
        referenz(paket, Katalogart::Ausruestung, id.as_str())
    }).transpose()?;
    let wahlen = &mut held
        .auswahlen
        .as_mut()
        .expect("Auswahl der Profession")
        .paketwahlen;
    wahlen.retain(|w| w.wahlgruppen_id != angebot.gruppe.id || !ist_besitzwahl(w));
    if let Some(gegenstand) = gewaehlt {
        wahlen.push(Paketwahl {
            sonderfertigkeitsvariante: None,
            ursprung: angebot.ursprung,
            wahlgruppen_id: angebot.gruppe.id,
            gewaehlt: vec![gegenstand],
            punkteverteilung: None,
        });
    }
    if !aenderung.freigaben.is_empty() {
        let anlaesse = katalog::freigabeanlaesse_mit_pfad(held, paket, PFAD);
        katalog::setze_freigaben(held, &anlaesse, aenderung.freigaben)?;
    }
    Ok(())
}
