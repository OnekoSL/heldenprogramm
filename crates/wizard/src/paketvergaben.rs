use heldenprogramm_contracts::{
    WizardPaketkenntnisDto, WizardPaketvergabeDto, WizardPaketvergabenDto,
};
use heldenprogramm_domain::{
    Heldenentwurf, Katalogreferenz, Sonderfertigkeitsherkunft, Zahlungswaehrung,
};
use heldenprogramm_rule_data::{RegeldatenKatalogreferenz, Regelpaket};

pub(super) fn formular(held: &Heldenentwurf, paket: &Regelpaket) -> Option<WizardPaketvergabenDto> {
    let Katalogreferenz::Aufgeloest { id, .. } = held.auswahlen.as_ref()?.profession.as_ref()?
    else {
        return None;
    };
    let profession = paket.kataloge.profession.get(id)?;
    let liturgiepaket = profession.liturgiepaket.as_ref()?;
    let liturgiekenntnis = match &liturgiepaket.liturgiekenntnis.referenz {
        RegeldatenKatalogreferenz::Aufgeloest { id, .. } => held
            .talente
            .as_ref()
            .and_then(|talente| talente.get(id))
            .and_then(|wert| {
                Some(WizardPaketkenntnisDto {
                    katalog: wert.katalog.clone(),
                    paketwert: wert.startwert_aus_paketen?,
                    quelle: profession.quelle.clone(),
                })
            }),
        _ => None,
    };
    let mut liturgien = Vec::new();
    let mut verbilligte_liturgien = Vec::new();
    for vergabe in heldenprogramm_rule_engine::paketliturgien(held, paket) {
        let Katalogreferenz::Aufgeloest { quelle, .. } = vergabe.ursprung else {
            continue;
        };
        let eintrag = WizardPaketvergabeDto {
            katalog: vergabe.liturgie,
            auspraegung: None,
            quelle,
        };
        if vergabe.verbilligt {
            verbilligte_liturgien.push(eintrag);
        } else {
            liturgien.push(eintrag);
        }
    }
    let sonderfertigkeiten: Vec<_> = held
        .sonderfertigkeiten
        .iter()
        .filter(|wahl| {
            wahl.erworben
                && wahl.herkunft == Sonderfertigkeitsherkunft::Profession
                && wahl.zahlungswaehrung == Zahlungswaehrung::Enthalten
        })
        .filter_map(|wahl| {
            let Katalogreferenz::Aufgeloest { quelle, .. } = &wahl.katalog else {
                return None;
            };
            let auspraegung = match &wahl.variante {
                Some(Katalogreferenz::Aufgeloest { anzeig_name, .. }) => Some(anzeig_name.clone()),
                _ => wahl.freie_auspraegung.clone(),
            };
            Some(WizardPaketvergabeDto {
                katalog: wahl.katalog.clone(),
                auspraegung,
                quelle: quelle.clone(),
            })
        })
        .collect();
    (liturgiekenntnis.is_some()
        || !liturgien.is_empty()
        || !verbilligte_liturgien.is_empty()
        || !sonderfertigkeiten.is_empty())
    .then_some(WizardPaketvergabenDto {
        liturgiekenntnis,
        liturgien,
        verbilligte_liturgien,
        sonderfertigkeiten,
    })
}
