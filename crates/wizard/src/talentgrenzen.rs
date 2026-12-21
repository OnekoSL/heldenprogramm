//! Änderungen sind nur an selbst angelegten Steigerungen zulässig.
use super::*;
use heldenprogramm_contracts::{
    WizardLehrzielDto, WizardLerntalentDto, WizardTalentgrenzenDto as Angebot,
};
use heldenprogramm_domain::{Fertigkeitszustand, Pruefpfad, RegelId, Steigerung, Steigerungsgrund};
use heldenprogramm_rule_data::{Fertigkeitseintrag, Merkmalswirkung};
use heldenprogramm_rule_engine::{
    aktive_erschaffungsgrenzen, Folgeentscheidungsart, Verwerfungsgrund,
};

fn stufe(def: &Fertigkeitseintrag, von: i32) -> Steigerung {
    let mut quelle = def.quelle().clone();
    quelle.hinweis = Some("Talent im Erstellungsassistenten gesteigert.".into());
    Steigerung {
        von: Some(von),
        auf: von + 1,
        ap_kosten: 0,
        grund: if von < 0 {
            Steigerungsgrund::Negativausgleich
        } else {
            Steigerungsgrund::Wertsteigerung
        },
        quelle,
    }
}

fn aktivierung(def: &Fertigkeitseintrag) -> Steigerung {
    let mut schritt = stufe(def, 0);
    schritt.von = None;
    schritt.auf = 0;
    schritt.grund = Steigerungsgrund::Aktivierung;
    schritt
}

fn eigene_schritte(t: &Fertigkeitszustand, def: &Fertigkeitseintrag) -> bool {
    let mut stand = t.startwert_aus_paketen.unwrap_or_default();
    for (i, s) in t.steigerungen.iter().enumerate() {
        if i == 0 && stand == 0 && !t.basis_talent && s.grund == Steigerungsgrund::Aktivierung {
            let mut erwartet = aktivierung(def);
            erwartet.ap_kosten = s.ap_kosten;
            if *s != erwartet {
                return false;
            }
            continue;
        }
        if stand >= 20 {
            return false;
        }
        let mut erwartet = stufe(def, stand);
        erwartet.ap_kosten = s.ap_kosten;
        if s != &erwartet {
            return false;
        }
        stand += 1;
    }
    stand == t.endwert
}

pub(super) fn formular(held: &Heldenentwurf, paket: &Regelpaket) -> Option<Angebot> {
    if paket.manifest.schema_version.wert() < 45 {
        return None;
    }
    let aktiv = aktive_erschaffungsgrenzen(held, paket).next();
    // Bei Abwahl bleiben bezahlte Punkte erhalten und lassen sich zurücknehmen.
    let (merkmal, maximum, plus, gruppen) = match aktiv {
        Some((
            m,
            Merkmalswirkung::Erschaffungsgrenzen {
                anzahl_talente,
                zuwachs_je_talent,
                talentgruppen,
                ..
            },
        )) => (
            m.anzeig_name.clone(),
            *anzahl_talente,
            i32::from(*zuwachs_je_talent),
            talentgruppen.as_slice(),
        ),
        _ => (String::new(), 0, 0, &[][..]),
    };
    let mut fehlend = heldenprogramm_rule_engine::talentgrundlagen(held, paket);
    let mut grundlagen = vec![];
    let mut belegt = BTreeSet::new();
    let mut talente = vec![];
    for (t, normal) in held
        .talente
        .iter()
        .flat_map(|m| m.values().map(|t| (t, true)))
        .chain(held.weitere_fertigkeiten.iter().map(|t| (t, false)))
    {
        let Some(id) = referenz_id(&t.katalog).map(katalog_id) else {
            continue;
        };
        let Some(
            def @ Fertigkeitseintrag::Talent {
                gruppe,
                anzeig_name,
                ..
            },
        ) = paket.kataloge.fertigkeit.get(&id)
        else {
            continue;
        };
        let start = t.startwert_aus_paketen.unwrap_or_default();
        let betroffen = gruppen.contains(gruppe);
        let ziel = fehlend.remove(&id);
        let grundlage = matches!(
            gruppe,
            heldenprogramm_rule_data::Talentgruppe::Wissen
                | heldenprogramm_rule_data::Talentgruppe::Handwerk
        );
        // Bei einer Erschaffungsgrenze bleibt die betroffene Gruppe im
        // begrenzten Angebot. Ein zweites Feld dürfte die Grenze umgehen.
        let runentalent = paket.manifest.schema_version.wert() >= 63
            && !betroffen
            && t.aktiviert
            && (ziel.is_some() || !t.steigerungen.is_empty());
        if paket.manifest.schema_version.wert() >= 53
            && (grundlage || runentalent)
            && normal
            && eigene_schritte(t, def)
            && (ziel.is_some_and(|min| start < min) || !t.steigerungen.is_empty())
        {
            grundlagen.push(WizardLerntalentDto {
                talent: id,
                name: anzeig_name.clone(),
                start,
                wert: t.endwert,
                ziele: (start..=ziel.unwrap_or_default().max(t.endwert)).collect(),
                ap: t.steigerungen.iter().map(|s| s.ap_kosten).sum(),
            });
            continue;
        }
        if betroffen && t.endwert > start {
            belegt.insert(id.clone());
        }
        if !normal
            || !t.aktiviert
            || (!betroffen && t.steigerungen.is_empty())
            || !eigene_schritte(t, def)
        {
            continue;
        }
        let max = if betroffen {
            start.saturating_add(plus).min(20)
        } else {
            t.endwert
        };
        talente.push(WizardLerntalentDto {
            talent: id,
            name: anzeig_name.clone(),
            start,
            wert: t.endwert,
            ziele: (start..=max).collect(),
            ap: t.steigerungen.iter().map(|s| s.ap_kosten).sum(),
        });
    }
    talente.sort_by(|a, b| a.name.cmp(&b.name));
    for (id, mindestwert) in fehlend {
        let Some(Fertigkeitseintrag::Talent { anzeig_name, .. }) =
            paket.kataloge.fertigkeit.get(&id)
        else {
            continue;
        };
        grundlagen.push(WizardLerntalentDto {
            talent: id,
            name: anzeig_name.clone(),
            start: 0,
            wert: 0,
            ziele: (0..=mindestwert).collect(),
            ap: 0,
        });
    }
    grundlagen.sort_by(|a, b| a.name.cmp(&b.name));
    (!talente.is_empty() || !grundlagen.is_empty()).then_some(Angebot {
        grundlagen,
        merkmal,
        maximum,
        belegt: belegt.len(),
        talente,
    })
}

pub(super) fn setzen(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    ziele: BTreeMap<KatalogId, WizardLehrzielDto>,
) -> Result<(), WizardAenderungsfehler> {
    let angebot = formular(held, paket);
    for (id, z) in ziele {
        let fehler = || {
            eingabefehler(
                "Die Talentwahl oder der zulässige Bereich hat sich geändert. Bitte erneut prüfen.",
                format!("/talente/{}/steigerungen", id.as_str()),
            )
        };
        let t = angebot
            .as_ref()
            .and_then(|a| {
                a.talente
                    .iter()
                    .chain(&a.grundlagen)
                    .find(|t| t.talent == id && t.wert == z.erwartet && t.ziele.contains(&z.ziel))
            })
            .ok_or_else(fehler)?;
        if z.ziel == t.wert {
            continue;
        }
        let def = paket.kataloge.fertigkeit.get(&id).ok_or_else(fehler)?;
        let talente = held.talente.get_or_insert_with(BTreeMap::new);
        let neu = t.start == 0
            && !def.basis_talent()
            && angebot
                .as_ref()
                .is_some_and(|a| a.grundlagen.iter().any(|g| g.talent == id));
        if neu
            && z.ziel == 0
            && talente.get(&id).is_some_and(|f| {
                f.steigerungen
                    .first()
                    .is_some_and(|s| s.grund == Steigerungsgrund::Aktivierung)
            })
        {
            talente.remove(&id);
            continue;
        }
        let wert = match talente.entry(id.clone()) {
            std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::btree_map::Entry::Vacant(e) => {
                e.insert(heldenprogramm_rule_engine::neues_talent(paket, &id).ok_or_else(fehler)?)
            }
        };
        let bezahlen = neu && z.ziel > 0;
        wert.aktiviert = true;
        wert.steigerungen = bezahlen
            .then(|| aktivierung(def))
            .into_iter()
            .chain((t.start..z.ziel).map(|v| stufe(def, v)))
            .collect();
    }
    Ok(())
}

pub(super) fn entferne_entfallene(
    held: &mut Heldenentwurf,
    aktuell: &Heldenentwurf,
    paket: &Regelpaket,
) -> Vec<VerworfeneFolgeentscheidung> {
    let mut verluste = vec![];
    if paket.manifest.schema_version.wert() < 45 {
        return verluste;
    }
    for (id, t) in held.talente.iter_mut().flatten() {
        if t.steigerungen.is_empty()
            || aktuell
                .talente
                .as_ref()
                .and_then(|m| m.get(id))
                .is_some_and(|neu| {
                    neu.aktiviert && neu.startwert_aus_paketen == t.startwert_aus_paketen
                })
        {
            continue;
        }
        let Some(def @ Fertigkeitseintrag::Talent { anzeig_name, .. }) =
            paket.kataloge.fertigkeit.get(id)
        else {
            continue;
        };
        if !eigene_schritte(t, def) {
            continue;
        }
        verluste.push(VerworfeneFolgeentscheidung{
            schritt:Erstellungsschritt::StartApFertigkeitenZauberUndAlter,art:Folgeentscheidungsart::Katalogauswahl,
            grund:Verwerfungsgrund::UrsprungEntfallen,
            urspruenglicher_pfad:Pruefpfad::neu(format!("/talente/{}/steigerungen/0",id.as_str())).unwrap(),
            anzeig_name:anzeig_name.clone(),regel_id:RegelId::neu("gen-talent-aktivierung").unwrap(),quelle:t.steigerungen[0].quelle.clone(),
            meldung:"Die Talentsteigerung entfällt, da sich der Paketwert oder die Aktivierung geändert hat.".into(),
        });
        t.steigerungen.clear();
    }
    verluste
}
