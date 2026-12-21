//! Die Kenntnis wird unabhängig vom Kauf eines Stabzaubers gesteigert.
use super::*;
use heldenprogramm_contracts::WizardRitualkenntnisDto as Angebot;
use heldenprogramm_domain::{Fertigkeitsart, Pruefpfad, RegelId, Steigerung, Steigerungsgrund};
use heldenprogramm_rule_engine::{ritualunterricht, Folgeentscheidungsart, Verwerfungsgrund};

fn bindung(held: &Heldenentwurf, paket: &Regelpaket) -> Option<(Angebot, Steigerung)> {
    let (id, maximum) = ritualunterricht(held, paket)?;
    let eintrag = paket.kataloge.fertigkeit.get(id)?;
    let t = held.talente.as_ref()?.get(id)?;
    let start = t.startwert_aus_paketen?;
    if !t.aktiviert
        || start <= 0
        || t.art != Fertigkeitsart::Ritualkenntnis
        || referenz_id(&t.katalog) != Some(id.as_str())
    {
        return None;
    }
    let mut quelle = eintrag.quelle().clone();
    quelle.hinweis = Some("Ritualkenntnis im Erstellungsassistenten gesteigert.".into());
    let mut stufe = Steigerung {
        von: Some(start),
        auf: t.endwert,
        ap_kosten: 0,
        grund: Steigerungsgrund::Wertsteigerung,
        quelle,
    };
    let fremd = match t.steigerungen.as_slice() {
        [] => t.endwert != start,
        [s] => {
            stufe.ap_kosten = s.ap_kosten;
            s != &stufe || t.endwert <= start
        }
        _ => true,
    };
    Some((
        Angebot {
            talent: id.clone(),
            name: eintrag.anzeig_name().clone(),
            start,
            wert: t.endwert,
            maximum,
            ap: stufe.ap_kosten,
            sperrgrund: fremd
                .then(|| "Vorhandene individuelle Steigerungen bleiben erhalten.".into()),
        },
        stufe,
    ))
}

pub(super) fn formular(held: &Heldenentwurf, paket: &Regelpaket) -> Option<Angebot> {
    Some(bindung(held, paket)?.0)
}

pub(super) fn setzen(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    talent: KatalogId,
    erwartet: i32,
    ziel: i32,
) -> Result<(), WizardAenderungsfehler> {
    let Some((angebot, mut stufe)) = bindung(held, paket).filter(|(a, _)| {
        a.sperrgrund.is_none()
            && a.talent == talent
            && a.wert == erwartet
            && (a.start..=a.maximum).contains(&ziel)
    }) else {
        return Err(eingabefehler("Die Ritualkenntnis oder ihr zulässiger Bereich hat sich geändert. Bitte erneut prüfen.",format!("/talente/{}/steigerungen",talent.as_str())));
    };
    stufe.auf = ziel;
    stufe.ap_kosten = 0;
    held.talente
        .as_mut()
        .unwrap()
        .get_mut(&talent)
        .unwrap()
        .steigerungen = if ziel == angebot.start {
        vec![]
    } else {
        vec![stufe]
    };
    Ok(())
}

pub(super) fn entferne_entfallene(
    vorher: &Heldenentwurf,
    held: &mut Heldenentwurf,
    aktuell: &Heldenentwurf,
    paket: &Regelpaket,
) -> Option<VerworfeneFolgeentscheidung> {
    let (a, stufe) = bindung(vorher, paket)?;
    if a.sperrgrund.is_some()
        || a.wert == a.start
        || formular(aktuell, paket).is_some_and(|b| b.talent == a.talent && b.start == a.start)
    {
        return None;
    }
    let t = held.talente.as_mut()?.get_mut(&a.talent)?;
    if t.steigerungen.as_slice() != std::slice::from_ref(&stufe) {
        return None;
    }
    t.steigerungen.clear();
    Some(VerworfeneFolgeentscheidung {
        schritt: Erstellungsschritt::StartApFertigkeitenZauberUndAlter,
        art: Folgeentscheidungsart::Katalogauswahl,
        grund: Verwerfungsgrund::UrsprungEntfallen,
        urspruenglicher_pfad: Pruefpfad::neu(format!(
            "/talente/{}/steigerungen/0",
            a.talent.as_str()
        ))
        .unwrap(),
        anzeig_name: a.name,
        regel_id: RegelId::neu("gen-talent-aktivierung").unwrap(),
        quelle: stufe.quelle,
        meldung: "Die Steigerung der Ritualkenntnis entfällt durch den Wechsel der Ausbildung."
            .into(),
    })
}
