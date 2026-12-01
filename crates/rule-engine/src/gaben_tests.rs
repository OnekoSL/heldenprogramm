use super::*;

fn id(s: &str) -> KatalogId {
    KatalogId::neu(s).unwrap()
}

fn paket_mit_gabe() -> Regelpaket {
    let mut p = paket();
    p.kataloge
        .rasse
        .get_mut(&id("neutrale-rasse"))
        .unwrap()
        .automatische_vorteile
        .clear();
    let quelle = p.kataloge.merkmal[&id("neutrales-merkmal")].quelle.clone();
    for name in ["gebundene-gabe", "ungebundene-gabe"] {
        p.kataloge.fertigkeit.insert(
            id(name),
            Fertigkeitseintrag::Gabe {
                id: id(name),
                anzeig_name: name.into(),
                steigerungsspalte: Steigerungsspalte::F,
                eigenschaftsprobe: vec![
                    RegelEigenschaft::Kl,
                    RegelEigenschaft::In,
                    RegelEigenschaft::In,
                ],
                basis_talent: false,
                quelle: quelle.clone(),
            },
        );
        let mut index = p.referenzindex.merkmal[&id("neutrales-merkmal")].clone();
        index.anzeig_name = name.into();
        p.referenzindex.fertigkeit.insert(id(name), index);
    }
    p.manifest.eintragsanzahlen.fertigkeit = p.kataloge.fertigkeit.len() as u32;
    let m = p
        .kataloge
        .merkmal
        .get_mut(&id("neutrales-merkmal"))
        .unwrap();
    m.art = Merkmalsart::Vorteil;
    m.marker.gabe = true;
    m.voraussetzungen.clear();
    m.wirkungen = vec![Merkmalswirkung::Talentmodifikation {
        fertigkeiten: vec![RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Fertigkeit,
            id: id("gebundene-gabe"),
        }],
        wert: 3,
        spaltenverschiebung: 0,
    }];
    p
}

fn held_mit_gabe(p: &Regelpaket) -> Heldenentwurf {
    let mut h = vollstaendiger_held(p);
    h.vorteile.as_mut().unwrap().push(Merkmalswahl {
        katalog: referenz(p, Katalogart::Merkmal, "neutrales-merkmal"),
        instanz_id: InstanzId::neu("eigene-gabe").unwrap(),
        herkunft: Merkmalsherkunft::Gewaehlt,
        auspraegung: Merkmalsauspraegung::Boolean(true),
        gp_formel: Formeltext::neu("0").unwrap(),
        gp_wert_effektiv: 0,
        auswahlstatus: Auswahlstatus::Standard,
        marker: BTreeSet::new(),
        voraussetzungen_erfuellt: false,
        zaehlt_zum_nachteil_limit: false,
        zaehlt_zum_schlechte_eigenschaft_limit: false,
        automatisch: false,
        quelle: p.kataloge.merkmal[&id("neutrales-merkmal")].quelle.clone(),
    });
    h
}

fn aus(h: &Heldenentwurf, p: &Regelpaket) -> Heldenentwurf {
    werte_heldenentwurf_aus(h, p).unwrap()
}

fn gabe(h: &Heldenentwurf) -> &Fertigkeitszustand {
    &h.talente.as_ref().unwrap()[&id("gebundene-gabe")]
}

fn steigerung(auf: i32) -> Steigerung {
    Steigerung {
        von: Some(3),
        auf,
        ap_kosten: 999,
        grund: Steigerungsgrund::Wertsteigerung,
        quelle: quelle_fuer(TALENT_REGEL),
    }
}

#[test]
fn gaben_werden_aus_aktuellen_vorteilen_abgeleitet_und_idempotent_reaktiviert() {
    let p = paket_mit_gabe();
    let h = aus(&held_mit_gabe(&p), &p);
    assert!(gabe(&h).aktiviert);
    assert_eq!(gabe(&h).startwert_aus_paketen, Some(3));
    assert_eq!(
        gabe(&h).eigenschaftsprobe,
        [
            Eigenschaft::Klugheit,
            Eigenschaft::Intuition,
            Eigenschaft::Intuition
        ]
    );
    assert_eq!(h, aus(&h, &p));
    let mut weg = h.clone();
    weg.vorteile = Some(vec![]);
    let weg = aus(&weg, &p);
    assert!(!gabe(&weg).aktiviert);
    assert_eq!(gabe(&weg).endwert, 0);
    assert_eq!(weg, aus(&weg, &p));
    let mut wieder = weg;
    wieder.vorteile = h.vorteile.clone();
    assert_eq!(h, aus(&wieder, &p));
}

#[test]
fn gabenverlust_erhaelt_steigerungseingaben_ohne_ap_abzubuchen() {
    let p = paket_mit_gabe();
    let mut h = aus(&held_mit_gabe(&p), &p);
    h.talente
        .as_mut()
        .unwrap()
        .get_mut(&id("gebundene-gabe"))
        .unwrap()
        .steigerungen
        .push(steigerung(4));
    let h = aus(&h, &p);
    assert_eq!(gabe(&h).endwert, 4);
    assert_eq!(gabe(&h).steigerungen[0].ap_kosten, 32);
    let mut weg = h.clone();
    weg.vorteile = Some(vec![]);
    let weg = aus(&weg, &p);
    assert_eq!(gabe(&weg).steigerungen[0].auf, 4);
    assert_eq!(gabe(&weg).steigerungen[0].ap_kosten, 0);
    assert_eq!(gabe(&weg).endwert, 0);
    assert!(weg
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "GABE_VORTEIL_FEHLT"));
    assert!(!weg
        .ap_konto
        .as_ref()
        .unwrap()
        .buchungen
        .iter()
        .any(|b| b.ursprung_id.as_str() == "gebundene-gabe"));
    assert_eq!(weg, aus(&weg, &p));
    let mut wieder = weg;
    wieder.vorteile = h.vorteile.clone();
    assert_eq!(h, aus(&wieder, &p));
}

#[test]
fn gaben_sind_keine_freien_talentaktivierungen_und_ungebundene_bleiben_erhalten() {
    let p = paket_mit_gabe();
    let mut h = aus(&held_mit_gabe(&p), &p);
    let mut ungebunden = gabe(&h).clone();
    ungebunden.katalog = referenz(&p, Katalogart::Fertigkeit, "ungebundene-gabe");
    h.weitere_fertigkeiten.push(ungebunden);
    let mut aktivierung = steigerung(0);
    aktivierung.grund = Steigerungsgrund::Aktivierung;
    h.talente
        .as_mut()
        .unwrap()
        .get_mut(&id("gebundene-gabe"))
        .unwrap()
        .steigerungen
        .push(aktivierung);
    let mit = aus(&h, &p);
    assert!(mit
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "GABE_NICHT_AKTIVIERBAR"));
    assert_eq!(gabe(&mit).endwert, 3);
    h.vorteile = Some(vec![]);
    let ohne = aus(&h, &p);
    assert!(!gabe(&ohne).aktiviert);
    assert!(ohne.weitere_fertigkeiten[0].aktiviert);
}

#[test]
fn gabenmaximum_folgt_hoechster_tatsaechlicher_probeeigenschaft() {
    let p = paket_mit_gabe();
    for (kl, ziel, fehler) in [
        (12, 15, false),
        (12, 16, true),
        (14, 17, false),
        (14, 18, true),
    ] {
        let mut h = held_mit_gabe(&p);
        h.eigenschaften
            .as_mut()
            .unwrap()
            .insert(Eigenschaft::Klugheit, wert(kl.into()));
        let mut h = aus(&h, &p);
        h.talente
            .as_mut()
            .unwrap()
            .get_mut(&id("gebundene-gabe"))
            .unwrap()
            .steigerungen
            .push(steigerung(ziel));
        let h = aus(&h, &p);
        assert_eq!(
            h.pruefergebnisse
                .iter()
                .any(|e| e.code.as_str() == "FERTIGKEITSWERT_UEBER_MAXIMUM"
                    && e.pfad.as_str().contains("gebundene-gabe")),
            fehler,
            "KL{kl}/Ziel{ziel}"
        );
    }
}

#[test]
fn gleiche_gabe_aus_eigenem_vorteil_und_paket_hat_nur_einen_startwert() {
    let mut p = paket_mit_gabe();
    p.kataloge
        .kultur
        .get_mut(&id("neutrale-kultur"))
        .unwrap()
        .automatische_merkmale
        .push(RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Merkmal,
            id: id("neutrales-merkmal"),
        });
    let h = aus(&held_mit_gabe(&p), &p);
    assert_eq!(gabe(&h).startwert_aus_paketen, Some(3));
    assert_eq!(h, aus(&h, &p));
    let mut wechsel = h;
    wechsel.auswahlen.as_mut().unwrap().kultur = None;
    let wechsel = aus(&wechsel, &p);
    assert!(gabe(&wechsel).aktiviert);
    assert_eq!(gabe(&wechsel).startwert_aus_paketen, Some(3));
}

#[test]
fn falsche_gabenmerkmalswahl_aktiviert_keine_gabe() {
    let p = paket_mit_gabe();
    for als_nachteil in [false, true] {
        let mut h = held_mit_gabe(&p);
        if als_nachteil {
            h.nachteile = h.vorteile.take();
            h.vorteile = Some(vec![]);
        } else {
            h.vorteile.as_mut().unwrap()[0].auspraegung = Merkmalsauspraegung::Boolean(false);
        }
        let h = aus(&h, &p);
        assert!(!h
            .talente
            .as_ref()
            .unwrap()
            .contains_key(&id("gebundene-gabe")));
        assert!(h
            .pruefergebnisse
            .iter()
            .any(|e| e.code.as_str() == "GABE_VORTEIL_UNGUELTIG"));
    }
}

#[test]
fn gebundene_gabe_in_zusaetzlicher_liste_behaelt_steigerung_und_ablage() {
    let p = paket_mit_gabe();
    let mut h = aus(&held_mit_gabe(&p), &p);
    let mut g = h
        .talente
        .as_mut()
        .unwrap()
        .remove(&id("gebundene-gabe"))
        .unwrap();
    g.steigerungen.push(steigerung(4));
    h.weitere_fertigkeiten.push(g);
    let h = aus(&h, &p);
    assert!(!h
        .talente
        .as_ref()
        .unwrap()
        .contains_key(&id("gebundene-gabe")));
    assert_eq!(h.weitere_fertigkeiten.len(), 1);
    assert_eq!(h.weitere_fertigkeiten[0].endwert, 4);
    assert_eq!(h.weitere_fertigkeiten[0].steigerungen[0].ap_kosten, 32);
    assert_eq!(h, aus(&h, &p));
    let mut weg = h.clone();
    weg.vorteile = Some(vec![]);
    let mut weg = aus(&weg, &p);
    assert!(!weg.weitere_fertigkeiten[0].aktiviert);
    assert_eq!(weg.weitere_fertigkeiten[0].steigerungen[0].ap_kosten, 0);
    weg.vorteile = h.vorteile.clone();
    assert_eq!(h, aus(&weg, &p));
}
