use super::*;

fn bonus(talent: &str, attacke: i16, parade: i16) -> Sonderfertigkeitswirkung {
    Sonderfertigkeitswirkung::WaffenloserStilbonus {
        talent: RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Fertigkeit,
            id: id(talent),
        },
        attacke,
        parade,
    }
}

fn stilpaket() -> Regelpaket {
    let mut p = kampfpaket();
    p.manifest.schema_version = Schemaversion::V28;
    let mut zweites = p.kataloge.fertigkeit[&id("raufen")].clone();
    if let Fertigkeitseintrag::Talent { id: talent, .. } = &mut zweites {
        *talent = id("zweites-waffenloses-talent");
    }
    p.kataloge
        .fertigkeit
        .insert(id("zweites-waffenloses-talent"), zweites);
    let index = p.referenzindex.fertigkeit[&id("raufen")].clone();
    p.referenzindex
        .fertigkeit
        .insert(id("zweites-waffenloses-talent"), index);
    p.manifest.eintragsanzahlen.fertigkeit = p.kataloge.fertigkeit.len() as u32;
    for name in ["neutraler-stil-a", "neutraler-stil-b", "neutraler-stil-c"] {
        let mut sf = p.kataloge.sonderfertigkeit[&id("neutrale-sonderfertigkeit")].clone();
        sf.id = id(name);
        sf.voraussetzungen.clear();
        sf.varianten.clear();
        sf.kosten.ap_berechnung = Wertausdruck::Ganzzahl { wert: 0 };
        sf.kosten.gp_bei_generierung = Wertausdruck::Ganzzahl { wert: 0 };
        sf.kosten.rabattregeln.clear();
        sf.wirkungen = vec![bonus("raufen", 1, 1)];
        p.kataloge.sonderfertigkeit.insert(id(name), sf);
        let mut index = p.referenzindex.sonderfertigkeit[&id("neutrale-sonderfertigkeit")].clone();
        index.ursprungs_schema_version = Some(Schemaversion::V28);
        p.referenzindex.sonderfertigkeit.insert(id(name), index);
    }
    p.manifest.eintragsanzahlen.sonderfertigkeit = p.kataloge.sonderfertigkeit.len() as u32;
    p
}

fn kauf(p: &Regelpaket, name: &str, variante: Option<&str>) -> Sonderfertigkeitszustand {
    let mut sf = parameterkauf(p, "neutraler-parameter");
    sf.katalog = referenz(p, Katalogart::Sonderfertigkeit, name);
    sf.instanz_id =
        InstanzId::neu(format!("gekauft:{name}:{}", variante.unwrap_or("basis"))).unwrap();
    sf.variante = variante.map(|name| {
        let mut referenz = sf.katalog.clone();
        if let Katalogreferenz::Aufgeloest {
            id: varianten_id, ..
        } = &mut referenz
        {
            *varianten_id = id(name);
        }
        referenz
    });
    sf
}

fn held_mit_stilen(p: &Regelpaket, stile: &[(&str, Option<&str>)]) -> Heldenentwurf {
    let mut h = vollstaendiger_held(p);
    h.sonderfertigkeiten = stile
        .iter()
        .map(|(name, variante)| kauf(p, name, *variante))
        .collect();
    h.kampfwerte = Some(vec![]);
    werte_heldenentwurf_aus(&h, p).unwrap()
}

fn variante(p: &mut Regelpaket) {
    let sf = p
        .kataloge
        .sonderfertigkeit
        .get_mut(&id("neutraler-stil-a"))
        .unwrap();
    sf.exklusive_variantenwahl = true;
    sf.wirkungen = vec![bonus("raufen", 1, 0)];
    sf.varianten = [
        ("auspraegung-a", bonus("raufen", 0, 1)),
        ("auspraegung-b", bonus("zweites-waffenloses-talent", 1, 1)),
    ]
    .into_iter()
    .map(|(name, wirkung)| Sonderfertigkeitsvariante {
        id: id(name),
        anzeig_name: name.into(),
        voraussetzungen: vec![],
        verbreitung: None,
        kosten: None,
        wirkungen: vec![wirkung],
        quelle: sf.quelle.clone(),
    })
    .collect();
}

#[test]
fn stilboni_addieren_nur_aktive_basis_und_gewaehlte_variante_zum_passenden_talent() {
    let mut p = stilpaket();
    variante(&mut p);
    paketwert(&mut p, "raufen", 7);
    let mut eingaben = vollstaendiger_held(&p);
    eingaben.sonderfertigkeiten = vec![kauf(&p, "neutraler-stil-a", Some("auspraegung-a"))];
    eingaben.kampfwerte = Some(vec![eingabe(
        &p,
        "raufen",
        Kampfmodus::Nahkampf,
        Some(4),
        Some(3),
    )]);
    let h = werte_heldenentwurf_aus(&eingaben, &p).unwrap();
    let mut ohne = eingaben.clone();
    ohne.sonderfertigkeiten.clear();
    let ohne = werte_heldenentwurf_aus(&ohne, &p).unwrap();
    assert_eq!(
        waffenlose_stilboni(&h, &p),
        BTreeMap::from([(id("raufen"), (1, 1))])
    );
    for name in [
        "raufen",
        "zweites-waffenloses-talent",
        "nahkampf",
        "wurfmesser",
        "reine-attacke",
    ] {
        let mut erwartet = zeile(&ohne, name).clone();
        if name == "raufen" {
            erwartet.attacke = erwartet.attacke.map(|wert| wert + 1);
            erwartet.parade = erwartet.parade.map(|wert| wert + 1);
        }
        assert_eq!(zeile(&h, name), &erwartet);
        assert_eq!(
            kampfangebote(&h, &p)
                .iter()
                .find(|z| heldenreferenz_id(&z.talent) == Some(&id(name)))
                .unwrap(),
            &erwartet
        );
    }
    assert_eq!(h.abgeleitete_werte, ohne.abgeleitete_werte);
    assert_eq!(werte_heldenentwurf_aus(&h, &p).unwrap(), h);
    let gewechselt = held_mit_stilen(&p, &[("neutraler-stil-a", Some("auspraegung-b"))]);
    assert_eq!(
        waffenlose_stilboni(&gewechselt, &p),
        BTreeMap::from([
            (id("raufen"), (1, 0)),
            (id("zweites-waffenloses-talent"), (1, 1)),
        ])
    );
}

#[test]
fn stilboni_deckeln_drei_stile_je_talent_und_je_komponente_auf_zwei() {
    let mut p = stilpaket();
    p.kataloge
        .sonderfertigkeit
        .get_mut(&id("neutraler-stil-b"))
        .unwrap()
        .wirkungen = vec![
        bonus("raufen", 1, 0),
        bonus("zweites-waffenloses-talent", 0, 1),
    ];
    p.kataloge
        .sonderfertigkeit
        .get_mut(&id("neutraler-stil-c"))
        .unwrap()
        .wirkungen = vec![bonus("raufen", 1, 0)];
    let h = held_mit_stilen(
        &p,
        &[
            ("neutraler-stil-a", None),
            ("neutraler-stil-b", None),
            ("neutraler-stil-c", None),
        ],
    );
    assert_eq!(
        waffenlose_stilboni(&h, &p),
        BTreeMap::from([
            (id("raufen"), (2, 1)),
            (id("zweites-waffenloses-talent"), (0, 1))
        ])
    );
    let basis = h.abgeleitete_werte.as_ref().unwrap();
    assert_eq!(
        zeile(&h, "raufen").attacke,
        Some(basis.at_basis.endwert.wert().round() as i32 + 2)
    );
    assert_eq!(
        zeile(&h, "raufen").parade,
        Some(basis.pa_basis.endwert.wert().round() as i32 + 1)
    );
    assert_eq!(werte_heldenentwurf_aus(&h, &p).unwrap(), h);
}

#[test]
fn stilboni_verlangen_erwerb_einsetzbarkeit_und_aktuelle_voraussetzungen() {
    let mut p = stilpaket();
    let h = held_mit_stilen(&p, &[("neutraler-stil-a", None)]);
    let position = h
        .sonderfertigkeiten
        .iter()
        .position(|sf| heldenreferenz_id(&sf.katalog) == Some(&id("neutraler-stil-a")))
        .unwrap();
    for erworben in [false, true] {
        let mut blockiert = h.clone();
        blockiert.sonderfertigkeiten[position].erworben = erworben;
        blockiert.sonderfertigkeiten[position].einsetzbar = !erworben;
        assert!(waffenlose_stilboni(&blockiert, &p).is_empty());
    }
    p.kataloge
        .sonderfertigkeit
        .get_mut(&id("neutraler-stil-a"))
        .unwrap()
        .voraussetzungen = vec![Bedingung::Vergleich {
        links: Wertausdruck::Ganzzahl { wert: 0 },
        operator: Vergleichsoperator::Mindestens,
        rechts: Wertausdruck::Ganzzahl { wert: 1 },
    }];
    assert!(
        waffenlose_stilboni(&h, &p).is_empty(),
        "Gecachte Einsetzbarkeit genügt nicht"
    );
    let blockiert = werte_heldenentwurf_aus(&h, &p).unwrap();
    assert!(waffenlose_stilboni(&blockiert, &p).is_empty());
}

#[test]
fn stilboni_zaehlen_identischen_besitz_einmal_und_sperren_exklusive_doppelwahl() {
    let mut p = stilpaket();
    variante(&mut p);
    let mut h = held_mit_stilen(&p, &[("neutraler-stil-a", Some("auspraegung-a"))]);
    let sf = h
        .sonderfertigkeiten
        .iter()
        .find(|sf| heldenreferenz_id(&sf.katalog) == Some(&id("neutraler-stil-a")))
        .unwrap()
        .clone();
    h.sonderfertigkeiten.push(sf);
    assert_eq!(
        waffenlose_stilboni(&h, &p).get(&id("raufen")),
        Some(&(1, 1))
    );
    let doppelt = held_mit_stilen(
        &p,
        &[
            ("neutraler-stil-a", Some("auspraegung-a")),
            ("neutraler-stil-a", Some("auspraegung-b")),
        ],
    );
    assert!(waffenlose_stilboni(&doppelt, &p).is_empty());
    assert!(doppelt
        .pruefergebnisse
        .iter()
        .any(|p| p.code.as_str() == "SF_DOPPELT"));
    let offen = held_mit_stilen(&p, &[("neutraler-stil-a", None)]);
    assert!(waffenlose_stilboni(&offen, &p).is_empty());
}

#[test]
fn stilboni_heilen_keine_fehlende_oder_ungueltige_aufteilung() {
    let mut p = stilpaket();
    paketwert(&mut p, "raufen", 7);
    for (at, pa) in [
        (None, None),
        (Some(7), Some(0)),
        (Some(4), Some(4)),
        (Some(-1), Some(8)),
    ] {
        let mut h = vollstaendiger_held(&p);
        h.sonderfertigkeiten = vec![kauf(&p, "neutraler-stil-a", None)];
        h.kampfwerte = Some(vec![eingabe(&p, "raufen", Kampfmodus::Nahkampf, at, pa)]);
        let h = werte_heldenentwurf_aus(&h, &p).unwrap();
        assert_eq!(
            (zeile(&h, "raufen").attacke, zeile(&h, "raufen").parade),
            (None, None)
        );
        let angebot = kampfangebote(&h, &p)
            .into_iter()
            .find(|z| heldenreferenz_id(&z.talent) == Some(&id("raufen")))
            .unwrap();
        assert_eq!((angebot.attacke, angebot.parade), (None, None));
        assert_eq!(
            (angebot.at_anteil, angebot.pa_anteil, angebot.talentwert),
            (at, pa, 7)
        );
    }
}

#[test]
fn stilboni_lassen_ueberlaufende_endwerte_unbekannt() {
    let p = stilpaket();
    for (at, pa) in [(i32::MAX, i32::MAX), (i32::MAX, 0), (0, i32::MAX)] {
        let mut h = held_mit_stilen(&p, &[("neutraler-stil-a", None)]);
        let basis = h.abgeleitete_werte.as_mut().unwrap();
        basis.at_basis.endwert = Fachzahl::neu(f64::from(at)).unwrap();
        basis.pa_basis.endwert = Fachzahl::neu(f64::from(pa)).unwrap();
        let angebot = kampfangebote(&h, &p)
            .into_iter()
            .find(|z| heldenreferenz_id(&z.talent) == Some(&id("raufen")))
            .unwrap();
        assert_eq!((angebot.attacke, angebot.parade), (None, None));
        let mut auswertung = Auswertung::neu(h);
        auswertung.werte_kampf_aus(&p);
        assert_eq!(
            (
                zeile(&auswertung.held, "raufen").attacke,
                zeile(&auswertung.held, "raufen").parade
            ),
            (None, None)
        );
        assert!(auswertung
            .held
            .pruefergebnisse
            .iter()
            .any(|p| p.code.as_str() == "KAMPFWERT_AUSSERHALB_BEREICH"));
    }
}
