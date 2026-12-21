//! Genau die fehlende Stufe einer im Paket enthaltenen Spezialisierung.
//! Fachkern und Paket bestimmen sowohl Schwelle als auch Kosten und Wirkung.
use super::*;
use heldenprogramm_contracts::WizardSpezialisierungDto as Angebot;
use heldenprogramm_domain::{
    Fertigkeitsart, Pruefpfad, RegelId, Sonderfertigkeitsherkunft as Herkunft,
    Sonderfertigkeitszustand as Sf, Steigerung, Steigerungsgrund, Zahlungswaehrung,
};
use heldenprogramm_rule_data::{
    Bedingung, Fertigkeitseintrag, RegeldatenKatalogreferenz, Spezialisierungsregel,
    Vergleichsoperator, Wertausdruck,
};
use heldenprogramm_rule_engine::{
    werte_heldenentwurf_aus, Folgeentscheidungsart, Verwerfungsgrund,
};

fn bindung(held: &Heldenentwurf, paket: &Regelpaket, sf: &Sf) -> Option<(Angebot, Steigerung)> {
    if !sf.erworben
        || sf.zahlungswaehrung != Zahlungswaehrung::Enthalten
        || !matches!(
            sf.herkunft,
            Herkunft::Rasse | Herkunft::Kultur | Herkunft::Profession
        )
    {
        return None;
    }
    let Katalogreferenz::Aufgeloest {
        katalogart: Katalogart::Sonderfertigkeit,
        id,
        ..
    } = &sf.katalog
    else {
        return None;
    };
    let bindung = id.as_str().strip_prefix("talentspezialisierung-")?;
    let definition = paket.kataloge.sonderfertigkeit.get(id)?;
    let [Bedingung::Vergleich {
        links:
            Wertausdruck::Fertigkeitswert {
                fertigkeit:
                    RegeldatenKatalogreferenz::Aufgeloest {
                        katalogart: Katalogart::Fertigkeit,
                        id: talent,
                    },
            },
        operator: Vergleichsoperator::Mindestens,
        rechts: Wertausdruck::Ganzzahl { wert: ziel },
    }] = definition.voraussetzungen.as_slice()
    else {
        return None;
    };
    let variante = referenz_id(sf.variante.as_ref()?)?;
    let gebiet = definition
        .varianten
        .iter()
        .find(|v| v.id.as_str() == variante)?;
    let Fertigkeitseintrag::Talent {
        anzeig_name,
        spezialisierung,
        ..
    } = paket.kataloge.fertigkeit.get(talent)?
    else {
        return None;
    };
    let t = held.talente.as_ref()?.get(talent)?;
    let start = t.startwert_aus_paketen?;
    if bindung != talent.as_str()
        || matches!(spezialisierung, Spezialisierungsregel::NichtErlaubt)
        || !gebiet.voraussetzungen.is_empty()
        || !t.aktiviert
        || t.art != Fertigkeitsart::Talent
        || referenz_id(&t.katalog) != Some(talent.as_str())
        || start.checked_add(1) != Some(*ziel)
    {
        return None;
    }
    let mut quelle = definition.quelle.clone();
    quelle.hinweis = Some(format!(
        "Spezialisierung {} ({variante}) im Erstellungsassistenten gesteigert.",
        talent.as_str()
    ));
    let mut stufe = Steigerung {
        von: Some(start),
        auf: *ziel,
        grund: Steigerungsgrund::Wertsteigerung,
        quelle,
        ap_kosten: 0,
    };
    let gesteigert = match t.steigerungen.as_slice() {
        [] if t.endwert == start && !sf.einsetzbar => false,
        [s] if t.endwert == *ziel => {
            stufe.ap_kosten = s.ap_kosten;
            if s != &stufe {
                return None;
            }
            true
        }
        _ => return None,
    };
    Some((
        Angebot {
            talent: talent.clone(),
            variante: gebiet.id.clone(),
            name: anzeig_name.clone(),
            gebiet: gebiet.anzeig_name.clone(),
            start,
            ziel: *ziel,
            ap: stufe.ap_kosten,
            gesteigert,
        },
        stufe,
    ))
}

fn angebot(held: &Heldenentwurf, paket: &Regelpaket, sf: &Sf) -> Option<(Angebot, Steigerung)> {
    let (mut form, stufe) = bindung(held, paket, sf)?;
    if !form.gesteigert {
        let mut probe = held.clone();
        stelle_ap_konto_bereit(&mut probe);
        probe
            .talente
            .as_mut()?
            .get_mut(&form.talent)?
            .steigerungen
            .push(stufe.clone());
        let ausgewertet = werte_heldenentwurf_aus(&probe, paket).ok()?;
        let t = ausgewertet.talente.as_ref()?.get(&form.talent)?;
        if t.startwert_aus_paketen != Some(form.start)
            || t.endwert != form.ziel
            || !ausgewertet.sonderfertigkeiten.iter().any(|a| {
                a.instanz_id == sf.instanz_id
                    && a.katalog == sf.katalog
                    && a.variante == sf.variante
                    && a.einsetzbar
            })
        {
            return None;
        }
        form.ap = t.steigerungen.first()?.ap_kosten;
        if form.ap <= 0 {
            return None;
        }
    }
    Some((form, stufe))
}

pub(super) fn formular(held: &Heldenentwurf, paket: &Regelpaket) -> Vec<Angebot> {
    held.sonderfertigkeiten
        .iter()
        .filter_map(|sf| angebot(held, paket, sf).map(|(f, _)| f))
        .collect()
}

pub(super) fn setzen(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    talent: KatalogId,
    variante: KatalogId,
    steigern: bool,
) -> Result<(), WizardAenderungsfehler> {
    let Some((_, stufe)) = held
        .sonderfertigkeiten
        .iter()
        .filter_map(|sf| angebot(held, paket, sf))
        .find(|(f, _)| f.talent == talent && f.variante == variante && f.gesteigert != steigern)
    else {
        return Err(eingabefehler(
            "Die Spezialisierung oder ihr Talentwert hat sich geändert. Bitte erneut prüfen.",
            format!("/talente/{}/steigerungen", talent.as_str()),
        ));
    };
    let t = held
        .talente
        .as_mut()
        .and_then(|t| t.get_mut(&talent))
        .expect("geprüftes Talent");
    t.steigerungen = if steigern { vec![stufe] } else { vec![] };
    Ok(())
}

pub(super) fn entferne_entfallene(
    vorher: &Heldenentwurf,
    held: &mut Heldenentwurf,
    aktuell: &Heldenentwurf,
    paket: &Regelpaket,
) -> Vec<VerworfeneFolgeentscheidung> {
    let mut verluste = vec![];
    // Nach einer Paketwahl ist die frühere Spezialisierung bereits aus der SF-Liste entfernt.
    for sf in &vorher.sonderfertigkeiten {
        let Some((f, stufe)) = bindung(vorher, paket, sf).filter(|(f, _)| f.gesteigert) else {
            continue;
        };
        if aktuell.sonderfertigkeiten.iter().any(|s| {
            bindung(aktuell, paket, s).is_some_and(|(a, _)| {
                a.gesteigert && a.talent == f.talent && a.variante == f.variante
            })
        }) {
            continue;
        }
        let Some(t) = held
            .talente
            .as_mut()
            .and_then(|t| t.get_mut(&f.talent))
            .filter(|t| t.steigerungen.as_slice() == std::slice::from_ref(&stufe))
        else {
            continue;
        };
        t.steigerungen.clear();
        verluste.push(VerworfeneFolgeentscheidung {
            schritt: Erstellungsschritt::StartApFertigkeitenZauberUndAlter,
            art: Folgeentscheidungsart::Katalogauswahl,
            grund: Verwerfungsgrund::UrsprungEntfallen,
            urspruenglicher_pfad: Pruefpfad::neu(format!("/talente/{}/steigerungen/0",f.talent.as_str())).unwrap(),
            anzeig_name: f.name.clone(),
            regel_id: RegelId::neu("gen-talent-aktivierung").unwrap(),
            quelle: stufe.quelle,
            meldung: format!("Die Steigerung für {} ({}) entfällt, da sich die Spezialisierung oder der Startwert geändert hat.",f.name,f.gebiet)
        });
    }
    verluste
}
