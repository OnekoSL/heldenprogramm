use super::*;

#[path = "stilbonus_tests.rs"]
mod stilbonus;

fn id(s: &str) -> KatalogId {
    KatalogId::neu(s).unwrap()
}

fn kampfpaket() -> Regelpaket {
    let mut p = paket();
    let vorlage = p.kataloge.fertigkeit[&id("neutrales-talent")].clone();
    let index = p.referenzindex.fertigkeit[&id("neutrales-talent")].clone();
    for (name, art, basis) in [
        ("nahkampf", Kampftalentart::BewaffneterNahkampf, true),
        ("raufen", Kampftalentart::WaffenloserKampf, true),
        ("wurfmesser", Kampftalentart::Fernkampf, true),
        ("reine-attacke", Kampftalentart::ReineAttacketechnik, true),
        (
            "spezial-inaktiv",
            Kampftalentart::BewaffneterNahkampf,
            false,
        ),
    ] {
        let mut definition = vorlage.clone();
        let Fertigkeitseintrag::Talent {
            id: talent_id,
            anzeig_name,
            gruppe,
            probe,
            aktivierung,
            ..
        } = &mut definition
        else {
            panic!("Talentfixture");
        };
        *talent_id = id(name);
        *anzeig_name = name.into();
        *gruppe = Talentgruppe::Kampf;
        *probe = Talentprobe::Kampftechnik { kampfart: art };
        *aktivierung = if basis {
            Talentaktivierung::Basis
        } else {
            Talentaktivierung::Spezial
        };
        p.kataloge.fertigkeit.insert(id(name), definition);
        let mut eintrag = index.clone();
        eintrag.anzeig_name = name.into();
        p.referenzindex.fertigkeit.insert(id(name), eintrag);
    }
    p.manifest.eintragsanzahlen.fertigkeit = p.kataloge.fertigkeit.len() as u32;
    p
}

fn paketwert(p: &mut Regelpaket, name: &str, wert: i32) {
    let op = Paketoperation::WertAddieren {
        ziel: Wertziel {
            art: Wertzielart::Talentwert,
            id: Some(id(name)),
            eigenschaft: None,
        },
        wert: Wertausdruck::Ganzzahl { wert },
    };
    p.kataloge
        .profession
        .get_mut(&id("neutrale-profession"))
        .unwrap()
        .operationen
        .push(op);
}

fn eingabe(
    p: &Regelpaket,
    name: &str,
    modus: Kampfmodus,
    at: Option<i32>,
    pa: Option<i32>,
) -> Kampfwert {
    Kampfwert {
        talent: referenz(p, Katalogart::Fertigkeit, name),
        modus,
        talentwert: 999,
        at_anteil: at,
        pa_anteil: pa,
        attacke: Some(999),
        parade: Some(999),
        fernkampf: Some(999),
    }
}

fn zeile<'a>(h: &'a Heldenentwurf, name: &str) -> &'a Kampfwert {
    h.kampfwerte
        .as_ref()
        .unwrap()
        .iter()
        .find(|k| heldenreferenz_id(&k.talent) == Some(&id(name)))
        .unwrap()
}

#[test]
fn kampfangebote_zeigen_aktive_katalogmodi_und_nur_eindeutige_nullaufteilung() {
    let mut p = kampfpaket();
    paketwert(&mut p, "nahkampf", 3);
    paketwert(&mut p, "wurfmesser", 2);
    paketwert(&mut p, "reine-attacke", 4);
    let mut h = vollstaendiger_held(&p);
    h.kampfwerte = None;
    let h = werte_heldenentwurf_aus(&h, &p).unwrap();
    assert!(h.kampfwerte.is_none());
    assert!(!h
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "AT_PA_VERTEILUNG_FEHLT"));
    let angebot = kampfangebote(&h, &p);
    assert_eq!(angebot.len(), 4);
    let z = |s| {
        angebot
            .iter()
            .find(|k| heldenreferenz_id(&k.talent) == Some(&id(s)))
            .unwrap()
    };
    assert_eq!(
        (
            z("nahkampf").at_anteil,
            z("nahkampf").pa_anteil,
            z("nahkampf").attacke
        ),
        (None, None, None)
    );
    assert_eq!(
        (z("raufen").at_anteil, z("raufen").pa_anteil),
        (Some(0), Some(0))
    );
    assert_eq!(z("wurfmesser").modus, Kampfmodus::Fernkampf);
    assert_eq!(z("reine-attacke").modus, Kampfmodus::ReineAttacke);
    assert!(z("wurfmesser").fernkampf.is_some());
    assert!(z("reine-attacke").attacke.is_some());
    assert!(!angebot
        .iter()
        .any(|k| heldenreferenz_id(&k.talent) == Some(&id("spezial-inaktiv"))));
}

#[test]
fn kampfberechnung_nutzt_echte_talente_basiswerte_und_katalogmodus_statt_cache() {
    let mut p = kampfpaket();
    for (name, wert) in [
        ("nahkampf", 9),
        ("raufen", 5),
        ("wurfmesser", 9),
        ("reine-attacke", 9),
    ] {
        paketwert(&mut p, name, wert);
    }
    let mut h = vollstaendiger_held(&p);
    h.kampfwerte = Some(vec![
        eingabe(&p, "nahkampf", Kampfmodus::Nahkampf, Some(7), Some(2)),
        eingabe(&p, "raufen", Kampfmodus::Nahkampf, Some(3), Some(2)),
        eingabe(&p, "wurfmesser", Kampfmodus::ReineAttacke, None, None),
        eingabe(&p, "reine-attacke", Kampfmodus::Fernkampf, None, None),
    ]);
    let e = werte_heldenentwurf_aus(&h, &p).unwrap();
    let b = e.abgeleitete_werte.as_ref().unwrap();
    let at = b.at_basis.endwert.wert().round() as i32;
    let pa = b.pa_basis.endwert.wert().round() as i32;
    let fk = b.fk_basis.endwert.wert().round() as i32;
    assert_eq!(
        (zeile(&e, "nahkampf").attacke, zeile(&e, "nahkampf").parade),
        (Some(at + 7), Some(pa + 2))
    );
    assert_eq!(zeile(&e, "raufen").attacke, Some(at + 3));
    assert_eq!(zeile(&e, "wurfmesser").fernkampf, Some(fk + 9));
    assert_eq!(zeile(&e, "wurfmesser").modus, Kampfmodus::Fernkampf);
    assert_eq!(zeile(&e, "reine-attacke").attacke, Some(at + 9));
    assert_eq!(zeile(&e, "reine-attacke").parade, None);
    assert!(e
        .kampfwerte
        .as_ref()
        .unwrap()
        .iter()
        .all(|k| k.talentwert != 999));
    assert_eq!(werte_heldenentwurf_aus(&e, &p).unwrap(), e);
}

#[test]
fn kampf_ungueltige_aufteilungen_erzeugen_keine_scheinbaren_endwerte() {
    let mut p = kampfpaket();
    paketwert(&mut p, "nahkampf", 9);
    for (at, pa, code) in [
        (None, Some(2), "AT_PA_VERTEILUNG_FEHLT"),
        (Some(6), Some(2), "AT_PA_SUMME_FALSCH"),
        (Some(8), Some(1), "AT_PA_DIFFERENZ_UEBER_5"),
        (Some(-1), Some(10), "AT_PA_ANTEIL_NEGATIV"),
        (Some(i32::MAX), Some(i32::MIN), "AT_PA_SUMME_FALSCH"),
    ] {
        let mut h = vollstaendiger_held(&p);
        h.kampfwerte = Some(vec![eingabe(&p, "nahkampf", Kampfmodus::Nahkampf, at, pa)]);
        let e = werte_heldenentwurf_aus(&h, &p).unwrap();
        assert!(
            e.pruefergebnisse.iter().any(|e| e.code.as_str() == code),
            "{code}"
        );
        assert_eq!(
            (
                zeile(&e, "nahkampf").at_anteil,
                zeile(&e, "nahkampf").pa_anteil
            ),
            (at, pa)
        );
        assert_eq!(
            (zeile(&e, "nahkampf").attacke, zeile(&e, "nahkampf").parade),
            (None, None)
        );
    }
}

#[test]
fn kampf_bestaetigte_leere_liste_erfordert_positive_anteile_und_ergaenzt_basis_null() {
    let mut p = kampfpaket();
    paketwert(&mut p, "nahkampf", 3);
    let h = vollstaendiger_held(&p);
    let e = werte_heldenentwurf_aus(&h, &p).unwrap();
    assert!(e
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "AT_PA_VERTEILUNG_FEHLT"));
    assert_eq!(
        (zeile(&e, "raufen").at_anteil, zeile(&e, "raufen").pa_anteil),
        (Some(0), Some(0))
    );
    assert!(e.talente.as_ref().unwrap().contains_key(&id("raufen")));
}

#[test]
fn kampf_negative_basiswerte_werden_nicht_gekappt_oder_frei_aufgeteilt() {
    let mut p = kampfpaket();
    for name in ["nahkampf", "wurfmesser", "reine-attacke"] {
        paketwert(&mut p, name, -2);
    }
    let h = vollstaendiger_held(&p);
    let e = werte_heldenentwurf_aus(&h, &p).unwrap();
    let b = e.abgeleitete_werte.as_ref().unwrap();
    assert_eq!(
        zeile(&e, "wurfmesser").fernkampf,
        Some(b.fk_basis.endwert.wert().round() as i32 - 2)
    );
    assert_eq!(
        zeile(&e, "reine-attacke").attacke,
        Some(b.at_basis.endwert.wert().round() as i32 - 2)
    );
    assert_eq!(
        (
            zeile(&e, "nahkampf").talentwert,
            zeile(&e, "nahkampf").attacke
        ),
        (-2, None)
    );
    assert!(e
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "NEGATIVER_NAHKAMPF_TALENTWERT_UNGEKLAERT"));
}

#[test]
fn kampf_negative_spezialtalente_gelten_nicht_als_aktiviert() {
    let mut p = kampfpaket();
    paketwert(&mut p, "spezial-inaktiv", -2);
    let mut h = vollstaendiger_held(&p);
    h.kampfwerte = Some(vec![eingabe(
        &p,
        "spezial-inaktiv",
        Kampfmodus::Nahkampf,
        None,
        None,
    )]);
    let e = werte_heldenentwurf_aus(&h, &p).unwrap();
    assert!(e
        .pruefergebnisse
        .iter()
        .any(|p| p.code.as_str() == "KAMPFTALENT_UNGUELTIG"));
    assert!(!kampfangebote(&e, &p)
        .iter()
        .any(|k| heldenreferenz_id(&k.talent) == Some(&id("spezial-inaktiv"))));
}

#[test]
fn kampf_fremde_referenzen_doppelte_und_fk_anteile_bleiben_sichtbare_konflikte() {
    let mut p = kampfpaket();
    paketwert(&mut p, "wurfmesser", 2);
    let mut h = vollstaendiger_held(&p);
    h.kampfwerte = Some(vec![
        eingabe(&p, "wurfmesser", Kampfmodus::Fernkampf, Some(1), Some(1)),
        eingabe(&p, "nahkampf", Kampfmodus::Nahkampf, Some(2), Some(4)),
        eingabe(&p, "nahkampf", Kampfmodus::Nahkampf, Some(0), Some(0)),
        eingabe(&p, "neutrales-talent", Kampfmodus::Fernkampf, None, None),
    ]);
    let e = werte_heldenentwurf_aus(&h, &p).unwrap();
    assert_eq!(
        (
            e.kampfwerte.as_ref().unwrap()[1].at_anteil,
            e.kampfwerte.as_ref().unwrap()[1].pa_anteil
        ),
        (Some(2), Some(4))
    );
    for code in [
        "KAMPFTALENT_UNGUELTIG",
        "KAMPFWERT_DOPPELT",
        "KAMPFANTEILE_NICHT_ANWENDBAR",
    ] {
        assert!(
            e.pruefergebnisse.iter().any(|e| e.code.as_str() == code),
            "{code}"
        );
    }
    assert_eq!(
        (
            zeile(&e, "wurfmesser").at_anteil,
            zeile(&e, "wurfmesser").pa_anteil
        ),
        (Some(1), Some(1))
    );
    assert_eq!(zeile(&e, "wurfmesser").fernkampf, None);
    assert_eq!(werte_heldenentwurf_aus(&e, &p).unwrap(), e);
}

#[test]
fn kampf_abgleich_bewahrt_aufteilung_bei_tawwechsel_und_entfernt_nur_verwaiste_ziele() {
    let mut p = kampfpaket();
    paketwert(&mut p, "nahkampf", 9);
    let mut h = vollstaendiger_held(&p);
    h.kampfwerte = Some(vec![eingabe(
        &p,
        "nahkampf",
        Kampfmodus::Nahkampf,
        Some(7),
        Some(2),
    )]);
    let h = werte_heldenentwurf_aus(&h, &p).unwrap();
    paketwert(&mut p, "nahkampf", 1);
    let e =
        gleiche_heldenentwurf_nach_aenderung_ab(&h, &p, Erstellungsschritt::Profession).unwrap();
    assert!(e.verworfene_folgeentscheidungen.is_empty());
    assert_eq!(
        (
            zeile(&e.heldenentwurf, "nahkampf").at_anteil,
            zeile(&e.heldenentwurf, "nahkampf").pa_anteil
        ),
        (Some(7), Some(2))
    );
    assert!(e
        .heldenentwurf
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "AT_PA_SUMME_FALSCH"));
    p.kataloge.fertigkeit.remove(&id("nahkampf"));
    p.referenzindex.fertigkeit.remove(&id("nahkampf"));
    p.manifest.eintragsanzahlen.fertigkeit = p.kataloge.fertigkeit.len() as u32;
    p.kataloge.profession.get_mut(&id("neutrale-profession")).unwrap().operationen.retain(|op| !matches!(op, Paketoperation::WertAddieren { ziel, .. } if ziel.id.as_ref() == Some(&id("nahkampf"))));
    let e =
        gleiche_heldenentwurf_nach_aenderung_ab(&h, &p, Erstellungsschritt::Profession).unwrap();
    assert!(e
        .verworfene_folgeentscheidungen
        .iter()
        .any(|e| e.art == Folgeentscheidungsart::Kampfwert));
    assert!(!e
        .heldenentwurf
        .kampfwerte
        .unwrap()
        .iter()
        .any(|k| heldenreferenz_id(&k.talent) == Some(&id("nahkampf"))));
}
