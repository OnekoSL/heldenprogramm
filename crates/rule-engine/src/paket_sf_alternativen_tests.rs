use super::*;

fn id(s: &str) -> KatalogId {
    KatalogId::neu(s).unwrap()
}
fn slot() -> InstanzId {
    InstanzId::neu("paket-sf:kultur:neutrale-kultur:alternative").unwrap()
}
fn beleg(monate: u16) -> Sonderfertigkeitslernbeleg {
    Sonderfertigkeitslernbeleg {
        reisebeleg: false,
        monate,
        laengere_unterbrechungen: false,
        anerkannt: false,
        begruendung: String::new(),
    }
}
fn fall() -> (Regelpaket, Heldenentwurf) {
    let mut p = parameterpaket();
    p.manifest.schema_version = Schemaversion::V14;
    let basis = id("neutrale-sonderfertigkeit");
    p.kataloge
        .sonderfertigkeit
        .get_mut(&basis)
        .unwrap()
        .aufenthalt_monate = Some(12);
    let mut frei = p.kataloge.sonderfertigkeit[&basis].clone();
    frei.id = id("benannte-kenntnis");
    frei.anzeig_name = "Benannte Kenntnis".into();
    frei.varianten.clear();
    frei.freie_auspraegung = Some("Den räumlichen Bezug ausdrücklich benennen.".into());
    frei.reisebeleg_erlaubt = true;
    frei.aufenthalt_monate = Some(6);
    let quelle = frei.quelle.clone();
    p.kataloge.sonderfertigkeit.insert(frei.id.clone(), frei);
    p.manifest.eintragsanzahlen.sonderfertigkeit = 2;
    let mut index = p.referenzindex.sonderfertigkeit[&basis].clone();
    index.anzeig_name = "Benannte Kenntnis".into();
    index.ursprungs_schema_version = Some(Schemaversion::V14);
    p.referenzindex
        .sonderfertigkeit
        .insert(id("benannte-kenntnis"), index);
    p.referenzindex
        .kultur
        .get_mut(&id("neutrale-kultur"))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V14);
    let reference = |name| RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Sonderfertigkeit,
        id: id(name),
    };
    p.kataloge
        .kultur
        .get_mut(&id("neutrale-kultur"))
        .unwrap()
        .modifikationen
        .push(Paketoperation::SonderfertigkeitAlternative {
            id: id("alternative"),
            beschreibung: "Genau ein Angebot, Erwerb bleibt separat.".into(),
            vergabe: Sonderfertigkeitsvergabeart::Verbilligt,
            optionen: vec![
                Sonderfertigkeitsalternative {
                    id: id("katalog"),
                    sonderfertigkeit: reference("neutrale-sonderfertigkeit"),
                    variante: Sonderfertigkeitsparameterbindung::Auswahl {
                        optionen: BTreeSet::from([id("parameter-a"), id("parameter-b")]),
                        ausschluss_slots: vec![],
                    },
                },
                Sonderfertigkeitsalternative {
                    id: id("benannt"),
                    sonderfertigkeit: reference("benannte-kenntnis"),
                    variante: Sonderfertigkeitsparameterbindung::Benannt,
                },
            ],
            quelle,
        });
    assert!(
        pruefe_regeldaten(&p).is_empty(),
        "{:?}",
        pruefe_regeldaten(&p)
    );
    let h = vollstaendiger_held(&p);
    (p, h)
}
fn wahl(h: &mut Heldenentwurf, p: &Regelpaket, option: &str) {
    waehle_paketsonderfertigkeitsalternative(h, p, &slot(), Some(&id(option))).unwrap();
    *h = werte_heldenentwurf_aus(h, p).unwrap();
}
fn sf(h: &mut Heldenentwurf) -> &mut Sonderfertigkeitszustand {
    h.sonderfertigkeiten
        .iter_mut()
        .find(|s| s.instanz_id == slot())
        .unwrap()
}

#[test]
fn alternative_hat_keine_stille_wahl_und_keinen_automatischen_erwerb() {
    let (p, mut h) = fall();
    let a = paketsonderfertigkeitsalternativen(&h, &p)
        .unwrap()
        .remove(0);
    assert_eq!(a.optionen.len(), 2);
    assert!(a.aktuelle_wahl.is_none());
    assert!(!werte_heldenentwurf_aus(&h, &p)
        .unwrap()
        .sonderfertigkeiten
        .iter()
        .any(|s| s.instanz_id == slot()));
    wahl(&mut h, &p, "katalog");
    assert!(!sf(&mut h).erworben);
    assert!(sf(&mut h).variante.is_none());
}

#[test]
fn profilwechsel_meldet_nur_ungekaufte_feste_rabattwahl_ohne_beleg_als_entfallen() {
    let (mut p, mut h) = fall();
    let profil = "neutrale-professionsvariante";
    let mut op = p
        .kataloge
        .kultur
        .get_mut(&id("neutrale-kultur"))
        .unwrap()
        .modifikationen
        .pop()
        .unwrap();
    let Paketoperation::SonderfertigkeitAlternative { optionen, .. } = &mut op else {
        unreachable!()
    };
    optionen[0].variante = Sonderfertigkeitsparameterbindung::Fest {
        id: id("parameter-a"),
    };
    p.kataloge
        .professionsvariante
        .get_mut(&id(profil))
        .unwrap()
        .operationen
        .push(op);
    p.referenzindex
        .professionsvariante
        .get_mut(&id(profil))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V14);
    assert!(
        pruefe_regeldaten(&p).is_empty(),
        "{:?}",
        pruefe_regeldaten(&p)
    );
    let platz =
        InstanzId::neu(format!("paket-sf:professionsvariante:{profil}:alternative")).unwrap();
    h.auswahlen
        .as_mut()
        .unwrap()
        .professionsvarianten
        .push(referenz(&p, Katalogart::Professionsvariante, profil));
    waehle_paketsonderfertigkeitsalternative(&mut h, &p, &platz, Some(&id("katalog"))).unwrap();
    let abgleich = |h: &Heldenentwurf| {
        gleiche_heldenentwurf_nach_aenderung_ab(h, &p, Erstellungsschritt::Profession).unwrap()
    };
    let vorhanden =
        |h: &Heldenentwurf| h.sonderfertigkeiten.iter().any(|sf| sf.instanz_id == platz);
    let mut h = werte_heldenentwurf_aus(&h, &p).unwrap();
    assert!(vorhanden(&abgleich(&h).heldenentwurf));
    h.auswahlen.as_mut().unwrap().professionsvarianten.clear();
    assert!(vorhanden(&werte_heldenentwurf_aus(&h, &p).unwrap()));
    let wechsel = abgleich(&h);
    assert!(!vorhanden(&wechsel.heldenentwurf));
    assert!(wechsel.verworfene_folgeentscheidungen.iter().any(|v| v.art
        == Folgeentscheidungsart::Sonderfertigkeitsvariante
        && v.grund == Verwerfungsgrund::UrsprungEntfallen));
    assert!(!wechsel
        .heldenentwurf
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "SF_VERGABE_VERWAIST"));
    for fall in 0..3 {
        let mut erhalten = h.clone();
        let sf = erhalten
            .sonderfertigkeiten
            .iter_mut()
            .find(|s| s.instanz_id == platz)
            .unwrap();
        match fall {
            0 => sf.erworben = true,
            1 => sf.lernbeleg = Some(beleg(12)),
            _ => sf.variante = Some(parameterreferenz(&p, "parameter-b")),
        }
        let neu = abgleich(&erhalten).heldenentwurf;
        assert!(vorhanden(&neu));
        assert!(neu
            .pruefergebnisse
            .iter()
            .any(|e| e.code.as_str() == "SF_VERGABE_VERWAIST"));
    }
}

#[test]
fn zweigwechsel_loescht_nur_eigene_unbezahlte_parameter_und_belege() {
    let (p, mut h) = fall();
    wahl(&mut h, &p, "katalog");
    sf(&mut h).variante = Some(parameterreferenz(&p, "parameter-a"));
    sf(&mut h).lernbeleg = Some(beleg(12));
    let eigener = parameterkauf(&p, "parameter-b");
    h.sonderfertigkeiten.push(eigener.clone());
    wahl(&mut h, &p, "benannt");
    assert!(sf(&mut h).variante.is_none());
    assert!(sf(&mut h).lernbeleg.is_none());
    assert!(sf(&mut h).freie_auspraegung.is_none());
    assert!(h
        .sonderfertigkeiten
        .iter()
        .any(|s| s.instanz_id == eigener.instanz_id && s.erworben));
    assert_eq!(
        h.sonderfertigkeiten
            .iter()
            .filter(|s| s.instanz_id == slot())
            .count(),
        1
    );
}

#[test]
fn bezahlter_zweig_bleibt_bei_abgelehntem_wechsel_bytegleich() {
    let (p, mut h) = fall();
    wahl(&mut h, &p, "benannt");
    sf(&mut h).freie_auspraegung = Some("Nordbezirk".into());
    sf(&mut h).lernbeleg = Some(beleg(6));
    sf(&mut h).erworben = true;
    let vorher = h.clone();
    assert!(
        waehle_paketsonderfertigkeitsalternative(&mut h, &p, &slot(), Some(&id("katalog")))
            .is_err()
    );
    assert_eq!(h, vorher);
    assert!(waehle_paketsonderfertigkeitsalternative(&mut h, &p, &slot(), None).is_err());
}

#[test]
fn benannte_auspraegung_verlangt_eigenen_beleg_und_erwerb() {
    let (p, mut h) = fall();
    wahl(&mut h, &p, "benannt");
    sf(&mut h).freie_auspraegung = Some("Nordbezirk".into());
    sf(&mut h).lernbeleg = Some(beleg(6));
    h = werte_heldenentwurf_aus(&h, &p).unwrap();
    assert!(!sf(&mut h).einsetzbar);
    sf(&mut h).erworben = true;
    sf(&mut h).zahlungswaehrung = Zahlungswaehrung::Ap;
    h = werte_heldenentwurf_aus(&h, &p).unwrap();
    assert!(sf(&mut h).einsetzbar);
    assert_eq!(sf(&mut h).effektive_ap_kosten, 60);
    sf(&mut h).lernbeleg = Some(beleg(5));
    h = werte_heldenentwurf_aus(&h, &p).unwrap();
    assert!(!sf(&mut h).einsetzbar);
}

#[test]
fn reisebeleg_braucht_zulaessige_definition_entscheidung_und_begruendung() {
    let (p, mut h) = fall();
    wahl(&mut h, &p, "benannt");
    sf(&mut h).freie_auspraegung = Some("Wegabschnitt".into());
    sf(&mut h).erworben = true;
    let mut b = beleg(0);
    b.reisebeleg = true;
    b.anerkannt = true;
    sf(&mut h).lernbeleg = Some(b.clone());
    h = werte_heldenentwurf_aus(&h, &p).unwrap();
    assert!(!sf(&mut h).einsetzbar);
    b.begruendung = "Regelmäßige Reisen von der Spielleitung bestätigt".into();
    sf(&mut h).lernbeleg = Some(b.clone());
    h = werte_heldenentwurf_aus(&h, &p).unwrap();
    assert!(sf(&mut h).einsetzbar);
    let mut falsch = parameterkauf(&p, "parameter-a");
    falsch.lernbeleg = Some(b);
    h.sonderfertigkeiten.push(falsch);
    h = werte_heldenentwurf_aus(&h, &p).unwrap();
    assert!(!h.sonderfertigkeiten.last().unwrap().einsetzbar);
}

#[test]
fn benannte_kenntnisse_staffeln_und_duplikate_erzeugen_keinen_zweiten_rabatt() {
    let (p, mut h) = fall();
    wahl(&mut h, &p, "benannt");
    sf(&mut h).freie_auspraegung = Some("Nordbezirk".into());
    sf(&mut h).lernbeleg = Some(beleg(6));
    sf(&mut h).erworben = true;
    sf(&mut h).zahlungswaehrung = Zahlungswaehrung::Ap;
    let mut zweite = sf(&mut h).clone();
    zweite.instanz_id = InstanzId::neu("eigener-suedbezirk").unwrap();
    zweite.herkunft = Sonderfertigkeitsherkunft::Gekauft;
    zweite.freie_auspraegung = Some("Südbezirk".into());
    h.sonderfertigkeiten.push(zweite);
    h = werte_heldenentwurf_aus(&h, &p).unwrap();
    assert_eq!(sf(&mut h).effektive_ap_kosten, 60);
    let zweite = h
        .sonderfertigkeiten
        .iter()
        .find(|s| s.instanz_id.as_str() == "eigener-suedbezirk")
        .unwrap();
    assert_eq!(zweite.effektive_ap_kosten, 80);
    let mut doppelt = zweite.clone();
    doppelt.instanz_id = InstanzId::neu("duplikat").unwrap();
    doppelt.freie_auspraegung = Some("  NORDBEZIRK  ".into());
    h.sonderfertigkeiten.push(doppelt);
    h = werte_heldenentwurf_aus(&h, &p).unwrap();
    assert!(h
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "SF_DOPPELT"));
    assert!(
        !h.sonderfertigkeiten
            .iter()
            .find(|s| s.instanz_id.as_str() == "duplikat")
            .unwrap()
            .einsetzbar
    );
}

#[test]
fn zwei_eingeschleuste_zweige_sind_keine_zwei_angebote() {
    let (p, mut h) = fall();
    wahl(&mut h, &p, "katalog");
    sf(&mut h).variante = Some(parameterreferenz(&p, "parameter-a"));
    let mut anderer = sf(&mut h).clone();
    anderer.katalog = referenz(&p, Katalogart::Sonderfertigkeit, "benannte-kenntnis");
    anderer.variante = None;
    anderer.freie_auspraegung = Some("Ort".into());
    h.sonderfertigkeiten.push(anderer);
    h = werte_heldenentwurf_aus(&h, &p).unwrap();
    assert!(paketsonderfertigkeitsalternativen(&h, &p).unwrap()[0]
        .aktuelle_wahl
        .is_none());
    assert!(h
        .sonderfertigkeiten
        .iter()
        .filter(|s| s.instanz_id == slot())
        .all(|s| !s.einsetzbar && s.rabattquellen.is_empty()));
}

#[test]
fn alternative_und_freie_auspraegung_benoetigen_neues_quellschema() {
    let (mut p, _) = fall();
    p.manifest.schema_version = Schemaversion::V13;
    assert!(pruefe_regeldaten(&p)
        .iter()
        .any(|e| e.code.as_str() == "SF_ALTERNATIVE_SCHEMA_UNGUELTIG"));
    assert!(pruefe_regeldaten(&p)
        .iter()
        .any(|e| e.code.as_str() == "SF_PARAMETERDEFINITION_UNGUELTIG"));
}

#[test]
fn alternative_weist_doppelte_ids_familien_und_fremde_parameter_zurueck() {
    for mutation in 0..4 {
        let (mut p, _) = fall();
        let operation = p
            .kataloge
            .kultur
            .get_mut(&id("neutrale-kultur"))
            .unwrap()
            .modifikationen
            .last_mut()
            .unwrap();
        let Paketoperation::SonderfertigkeitAlternative { optionen, .. } = operation else {
            unreachable!()
        };
        match mutation {
            0 => optionen[1].id = optionen[0].id.clone(),
            1 => optionen[1].sonderfertigkeit = optionen[0].sonderfertigkeit.clone(),
            2 => optionen[0].variante = Sonderfertigkeitsparameterbindung::Benannt,
            _ => {
                optionen.pop();
            }
        }
        assert!(!pruefe_regeldaten(&p).is_empty());
    }
}
