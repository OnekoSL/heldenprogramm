//! Der Fachkern gibt Lernspalte, AP und Obergrenze vor. Der Assistent
//! besitzt nur die einzelnen, im gewählten Schulprofil erzeugten Stufen.
use super::*;
use heldenprogramm_contracts::{
    WizardLehrsteigerungDto as Angebot, WizardLehrzauberDto, WizardLehrzielDto,
};
use heldenprogramm_domain::{
    Pruefpfad, Quellenreferenz, RegelId, Steigerung, Steigerungsgrund, Zauberzustand,
};
use heldenprogramm_rule_data::{HistorischeAusbildung, Professionseintrag};
use heldenprogramm_rule_engine::{
    historische_ausbildung_im_pfad, im_selbststudium, lehrzauber_maximum, Folgeentscheidungsart,
    Verwerfungsgrund,
};

fn lehrplan<'a>(
    held: &Heldenentwurf,
    paket: &'a Regelpaket,
) -> Option<(&'a Professionseintrag, &'a HistorischeAusbildung)> {
    historische_ausbildung_im_pfad(held, paket).filter(|(_, r)| {
        r.elementarschule.is_some() || r.konzil.is_some() || r.regulaere_lehre.is_some()
    })
}

fn quelle(schule: &Quellenreferenz, profil: &KatalogId, id: &KatalogId) -> Quellenreferenz {
    let mut q = schule.clone();
    q.hinweis = Some(format!(
        "Lehrzauber {} im Erstellungsassistenten gesteigert ({}).",
        id.as_str(),
        profil.as_str()
    ));
    q
}

fn eigene_stufen(z: &Zauberzustand, start: i32, q: &Quellenreferenz) -> bool {
    let mut wert = start;
    let stufen = z.steigerungen.iter().skip(usize::from(start == 0));
    for s in stufen {
        if s.grund != Steigerungsgrund::Wertsteigerung
            || &s.quelle != q
            || s.von != Some(wert)
            || wert.checked_add(1) != Some(s.auf)
        {
            return false;
        }
        wert = s.auf;
    }
    wert == z.endwert
}

fn aktivierung(z: &Zauberzustand) -> Option<&Steigerung> {
    z.steigerungen
        .first()
        .filter(|s| s.grund == Steigerungsgrund::Aktivierung && s.von.is_none() && s.auf == 0)
}

pub(super) fn eigene_zusatzstufen(z: &Zauberzustand, profil: &KatalogId, id: &KatalogId) -> bool {
    !z.begabung_zauber
        && z.aktiviert
        && z.startwert_aus_paketen.unwrap_or_default() == 0
        && referenz_id(&z.katalog) == Some(id.as_str())
        && aktivierung(z).is_some_and(|s| eigene_stufen(z, 0, &quelle(&s.quelle, profil, id)))
}

pub(super) fn formular(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    lehre: &[WizardLehrzauberDto],
) -> Vec<Angebot> {
    let Some((profil, regel)) = lehrplan(held, paket) else {
        return vec![];
    };
    let zeit = held
        .ausbildungszeit
        .as_ref()
        .filter(|a| a.profil == profil.id);
    let offen = (regel.schliessung_bf.is_some() && zeit.is_none())
        || held.pruefergebnisse.iter().any(|e| {
            e.code.as_str().starts_with("AUSBILDUNGSZEIT_")
                && e.schweregrad == Pruefschweregrad::Fehler
        });
    let mut angebote = vec![];
    for (id, z) in held.zauber.iter().flatten() {
        let start = z.startwert_aus_paketen.unwrap_or_default();
        let markiert = zeit.is_some_and(|a| a.zusatzzauber.contains(id));
        if !z.aktiviert
            || (!z.eigene_repraesentation && !markiert && regel.konzil.is_none())
            || referenz_id(&z.katalog) != Some(id.as_str())
            || start < 0
            || (start == 0) != markiert
        {
            continue;
        }
        let Some(spruch) = paket.kataloge.zauber.get(id) else {
            continue;
        };
        let Katalogreferenz::Aufgeloest {
            anzeig_name: repraesentation,
            ..
        } = &z.repraesentation
        else {
            continue;
        };
        let maximum = lehrzauber_maximum(held, paket, id)
            .filter(|_| !offen && (!markiert || lehre.iter().any(|s| s.id == *id)));
        let eigen = if markiert {
            eigene_zusatzstufen(z, &profil.id, id)
                && aktivierung(z).is_some_and(|a| a.quelle == profil.quelle)
        } else {
            !z.begabung_zauber && eigene_stufen(z, start, &quelle(&profil.quelle, &profil.id, id))
        };
        let sperrgrund = if !eigen {
            Some("Vorhandene Steigerungen oder Begabungen bleiben unverändert.".into())
        } else if maximum.is_none() && z.endwert == start {
            Some("Bitte den Lehrplan und die für die Probe benötigten Eigenschaften prüfen.".into())
        } else {
            None
        };
        let aktivierung_ap = aktivierung(z).map_or(0, |s| s.ap_kosten);
        let steigerung_ap = z
            .steigerungen
            .iter()
            .filter(|s| s.grund == Steigerungsgrund::Wertsteigerung)
            .fold(0i32, |ap, s| ap.saturating_add(s.ap_kosten));
        angebote.push(Angebot {
            zauber: id.clone(),
            name: spruch.anzeig_name.clone(),
            repraesentation: repraesentation.clone(),
            eigene_repraesentation: z.eigene_repraesentation,
            start,
            hauszauber: z.hauszauber,
            wert: z.endwert,
            maximum,
            aktivierung_ap,
            steigerung_ap,
            spalte: z.effektive_steigerungsspalte,
            selbststudium: im_selbststudium(held, paket, id),
            sperrgrund,
        });
    }
    angebote.sort_by(|a, b| {
        (
            a.start > 0,
            a.eigene_repraesentation,
            !a.selbststudium,
            &a.name,
        )
            .cmp(&(
                b.start > 0,
                b.eigene_repraesentation,
                !b.selbststudium,
                &b.name,
            ))
    });
    angebote
}

pub(super) fn setzen(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    ziele: BTreeMap<KatalogId, WizardLehrzielDto>,
) -> Result<(), WizardAenderungsfehler> {
    let Some(schule) = ausbildungszeit::formular(held, paket)
        .filter(|s| !ziele.is_empty() && !s.lehrsteigerungen.is_empty())
    else {
        return Err(eingabefehler(
            "Bitte eine aktivierte Formel der gewählten Schule bestimmen.",
            "/zauber",
        ));
    };
    let (profil, _) = historische_ausbildung_im_pfad(held, paket).expect("geprüftes Schulprofil");
    for (id, wahl) in ziele {
        let pfad = format!("/zauber/{}/steigerungen", id.as_str());
        let Some(form) = schule
            .lehrsteigerungen
            .iter()
            .find(|f| f.zauber == id && f.wert == wahl.erwartet)
        else {
            return Err(eingabefehler(
                "Die Formel oder ihr Wert hat sich geändert. Bitte erneut prüfen.",
                pfad,
            ));
        };
        if let Some(grund) = &form.sperrgrund {
            return Err(eingabefehler(grund, pfad));
        }
        let max = form.maximum.unwrap_or(form.start).max(form.start);
        if !(form.start..=max).contains(&wahl.ziel) {
            return Err(eingabefehler(
                format!(
                    "Der Zielwert muss zwischen {} und {max} liegen.",
                    form.start
                ),
                pfad,
            ));
        }
        let z = held
            .zauber
            .as_mut()
            .and_then(|z| z.get_mut(&id))
            .expect("geprüfte Formel");
        z.steigerungen.truncate(usize::from(form.start == 0));
        let q = quelle(&profil.quelle, &profil.id, &id);
        z.steigerungen
            .extend((form.start..wahl.ziel).map(|von| Steigerung {
                grund: Steigerungsgrund::Wertsteigerung,
                von: Some(von),
                auf: von + 1,
                ap_kosten: 0,
                quelle: q.clone(),
            }));
    }
    Ok(())
}

// Die Abwahl von Zusatzaktivierungen behandelt das Schulformular. Bei
// Paketformeln darf eine frühere Stufe keinen neuen Grundwert ersetzen.
pub(super) fn entferne_entfallene(
    vorher: &Heldenentwurf,
    held: &mut Heldenentwurf,
    aktuell: &Heldenentwurf,
    paket: &Regelpaket,
) -> Vec<VerworfeneFolgeentscheidung> {
    let Some((profil, regel)) = lehrplan(vorher, paket) else {
        return vec![];
    };
    let gleich =
        historische_ausbildung_im_pfad(aktuell, paket).is_some_and(|(p, _)| p.id == profil.id);
    let mut verluste = vec![];
    // Beim Wechsel des Elements kann eine bisherige Zusatzaktivierung
    // bereits im neuen Paket enthalten sein. Dann gilt dessen Startwert.
    if gleich && regel.konzil.is_some() {
        verluste.extend(ersetze_aktivierungen(held, aktuell, &profil.id));
    }
    for (id, z) in vorher.zauber.iter().flatten() {
        let start = z.startwert_aus_paketen.unwrap_or_default();
        if start <= 0
            || z.steigerungen.is_empty()
            || z.begabung_zauber
            || !eigene_stufen(z, start, &quelle(&profil.quelle, &profil.id, id))
        {
            continue;
        }
        if gleich
            && aktuell
                .zauber
                .as_ref()
                .and_then(|z| z.get(id))
                .is_some_and(|neu| {
                    neu.startwert_aus_paketen == Some(start)
                        && neu.repraesentation == z.repraesentation
                })
        {
            continue;
        }
        let Some(alt) = held
            .zauber
            .as_mut()
            .and_then(|z| z.get_mut(id))
            .filter(|neu| neu.steigerungen == z.steigerungen)
        else {
            continue;
        };
        let Katalogreferenz::Aufgeloest {
            anzeig_name,
            quelle,
            ..
        } = &z.katalog
        else {
            continue;
        };
        alt.steigerungen.clear();
        verluste.push(VerworfeneFolgeentscheidung {
            schritt: Erstellungsschritt::StartApFertigkeitenZauberUndAlter,
            art: Folgeentscheidungsart::Katalogauswahl,
            grund: Verwerfungsgrund::UrsprungEntfallen,
            urspruenglicher_pfad: Pruefpfad::neu(format!("/zauber/{}/steigerungen",id.as_str())).unwrap(),
            anzeig_name: anzeig_name.clone(),
            regel_id: RegelId::neu("gen-schritt-04-profession").unwrap(),
            quelle: quelle.clone(),
            meldung: format!("Für {anzeig_name} ändern sich die Ausbildung oder der Startwert. Die im Assistenten eingetragenen Steigerungen entfallen, ihre Start-AP werden wieder frei."),
        });
    }
    verluste
}

fn ersetze_aktivierungen(
    held: &mut Heldenentwurf,
    aktuell: &Heldenentwurf,
    profil: &KatalogId,
) -> Vec<VerworfeneFolgeentscheidung> {
    let (Some(zeit), Some(zauber), Some(neu)) =
        (&mut held.ausbildungszeit, &mut held.zauber, &aktuell.zauber)
    else {
        return vec![];
    };
    let mut verluste = vec![];
    zeit.zusatzzauber.retain(|id| {
        if neu.get(id).is_none_or(|z| z.startwert_aus_paketen.unwrap_or_default() <= 0) {
            return true;
        }
        let Some(z) = zauber.get(id).filter(|z| eigene_zusatzstufen(z, profil, id)) else {
            return true;
        };
        let Katalogreferenz::Aufgeloest { anzeig_name, quelle, .. } = &z.katalog else {
            return true;
        };
        verluste.push(VerworfeneFolgeentscheidung {
            schritt: Erstellungsschritt::Profession,
            art: Folgeentscheidungsart::Katalogauswahl,
            grund: Verwerfungsgrund::NichtMehrKompatibel,
            urspruenglicher_pfad: Pruefpfad::neu(format!("/zauber/{}", id.as_str())).unwrap(),
            anzeig_name: anzeig_name.clone(),
            regel_id: RegelId::neu("gen-schritt-04-profession").unwrap(),
            quelle: quelle.clone(),
            meldung: format!(
                "{anzeig_name} ist im neuen Paket enthalten. Die zusätzliche Aktivierung und ihre Steigerungen entfallen. Die Start-AP werden wieder frei."
            ),
        });
        zauber.remove(id);
        false
    });
    verluste
}
