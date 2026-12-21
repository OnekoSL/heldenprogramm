use super::*;

fn id(s: &str) -> KatalogId {
    KatalogId::neu(s).unwrap()
}
fn vorbereitet() -> (Regelpaket, Heldenentwurf) {
    let mut p = paket();
    p.manifest.schema_version = Schemaversion::V30;
    p.referenzindex
        .merkmal
        .get_mut(&id("neutrales-merkmal"))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V30);
    let m = p
        .kataloge
        .merkmal
        .get_mut(&id("neutrales-merkmal"))
        .unwrap();
    m.art = Merkmalsart::Vorteil;
    m.auspraegung = Merkmalsdefinitionauspraegung::Binaer;
    m.gp_berechnung = Wertausdruck::Ganzzahl { wert: 4 };
    m.marker.gabe = false;
    m.marker.magisch = false;
    m.marker.schlechte_eigenschaft = false;
    m.voraussetzungen.clear();
    m.wirkungen = vec![Merkmalswirkung::Talentbegabung {
        talent: RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Fertigkeit,
            id: id("neutrales-talent"),
        },
    }];
    let mut h = vollstaendiger_held(&p);
    p.kataloge
        .kultur
        .get_mut(&id("neutrale-kultur"))
        .unwrap()
        .modifikationen
        .push(Paketoperation::WertAddieren {
            ziel: Wertziel {
                art: Wertzielart::Talentwert,
                id: Some(id("neutrales-talent")),
                eigenschaft: None,
            },
            wert: Wertausdruck::Ganzzahl { wert: 2 },
        });
    h.vorteile.as_mut().unwrap().push(Merkmalswahl {
        katalog: referenz(&p, Katalogart::Merkmal, "neutrales-merkmal"),
        instanz_id: InstanzId::neu("eigene-begabung").unwrap(),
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
    // Der neutrale Rassenbonus enthält denselben Vorteil; für den eigenen Kauf entfernen.
    p.kataloge
        .rasse
        .get_mut(&id("neutrale-rasse"))
        .unwrap()
        .automatische_vorteile
        .clear();
    (p, h)
}
fn aus(h: &Heldenentwurf, p: &Regelpaket) -> Heldenentwurf {
    werte_heldenentwurf_aus(h, p).unwrap()
}
fn talent(h: &Heldenentwurf) -> &Fertigkeitszustand {
    &h.talente.as_ref().unwrap()[&id("neutrales-talent")]
}

#[test]
fn talentbegabung_gibt_einmal_startpunkt_und_guenstigere_spalte_und_entfaellt_wieder() {
    let (p, h) = vorbereitet();
    let mut ohne = h.clone();
    ohne.vorteile = Some(vec![]);
    let ohne = aus(&ohne, &p);
    let mit = aus(&h, &p);
    assert_eq!(talent(&mit).endwert, talent(&ohne).endwert + 1);
    assert_eq!(talent(&mit).steigerungsspalte, Steigerungsspalte::A);
    assert!(talent(&mit).begabung);
    assert_eq!(mit, aus(&mit, &p));
    let mut weg = mit;
    weg.vorteile = Some(vec![]);
    let weg = aus(&weg, &p);
    assert_eq!(talent(&weg), talent(&ohne));
}

#[test]
fn talentbegabung_prueft_eigenschaftsmaximum_und_berechnet_wirkliche_lernkosten() {
    let (p, h) = vorbereitet();
    let h = aus(&h, &p);
    let maximum = h.eigenschaften.as_ref().unwrap()[&Eigenschaft::Klugheit]
        .endwert
        .wert() as i32
        + 5;
    for (ziel, fehler) in [(maximum, false), (maximum + 1, true)] {
        let mut h = h.clone();
        let t = h
            .talente
            .as_mut()
            .unwrap()
            .get_mut(&id("neutrales-talent"))
            .unwrap();
        t.steigerungen.push(Steigerung {
            von: Some(t.endwert),
            auf: ziel,
            ap_kosten: 999,
            grund: Steigerungsgrund::Wertsteigerung,
            quelle: quelle_fuer(TALENT_REGEL),
        });
        let h = aus(&h, &p);
        assert_eq!(
            h.pruefergebnisse
                .iter()
                .any(|e| e.code.as_str() == "FERTIGKEITSWERT_UEBER_MAXIMUM"
                    && e.pfad.as_str().contains("neutrales-talent")),
            fehler
        );
        assert_ne!(talent(&h).steigerungen[0].ap_kosten, 999);
    }
}

#[test]
fn talentbegabung_kumuliert_nicht_mit_billigerer_spalte_oder_zweitem_paket() {
    let (mut p, mut h) = vorbereitet();
    h.vorteile = Some(vec![]);
    let r = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Merkmal,
        id: id("neutrales-merkmal"),
    };
    p.kataloge
        .rasse
        .get_mut(&id("neutrale-rasse"))
        .unwrap()
        .automatische_vorteile = vec![r.clone()];
    p.kataloge
        .kultur
        .get_mut(&id("neutrale-kultur"))
        .unwrap()
        .automatische_merkmale = vec![r];
    let einmal = aus(&h, &p);
    p.kataloge
        .kultur
        .get_mut(&id("neutrale-kultur"))
        .unwrap()
        .automatische_merkmale
        .clear();
    let einmal2 = aus(&h, &p);
    assert_eq!(talent(&einmal), talent(&einmal2));
    let mut g = p.kataloge.merkmal[&id("neutrales-merkmal")].clone();
    g.id = id("lernerleichterung");
    g.anzeig_name = "Lernerleichterung".into();
    g.wirkungen = vec![Merkmalswirkung::Talentmodifikation {
        fertigkeiten: vec![RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Fertigkeit,
            id: id("neutrales-talent"),
        }],
        wert: 0,
        spaltenverschiebung: -2,
    }];
    p.kataloge.merkmal.insert(g.id.clone(), g);
    p.manifest.eintragsanzahlen.merkmal = p.kataloge.merkmal.len() as u32;
    let mut ix = p.referenzindex.merkmal[&id("neutrales-merkmal")].clone();
    ix.anzeig_name = "Lernerleichterung".into();
    p.referenzindex.merkmal.insert(id("lernerleichterung"), ix);
    p.kataloge
        .rasse
        .get_mut(&id("neutrale-rasse"))
        .unwrap()
        .automatische_vorteile
        .push(RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Merkmal,
            id: id("lernerleichterung"),
        });
    assert_eq!(
        talent(&aus(&h, &p)).steigerungsspalte,
        Steigerungsspalte::APlus
    );
}

#[test]
fn talentbegabung_verlangt_neuen_ursprung_und_passendes_talent() {
    let (p, _) = vorbereitet();
    assert!(pruefe_regeldaten(&p)
        .iter()
        .all(|e| e.code.as_str() != "TALENTBEGABUNG_UNGUELTIG"));
    for art in 0..5 {
        let mut p = p.clone();
        match art {
            0 => p.manifest.schema_version = Schemaversion::V29,
            1 => {
                p.referenzindex
                    .merkmal
                    .get_mut(&id("neutrales-merkmal"))
                    .unwrap()
                    .ursprungs_schema_version = Some(Schemaversion::V29)
            }
            2 => p
                .kataloge
                .merkmal
                .get_mut(&id("neutrales-merkmal"))
                .unwrap()
                .wirkungen
                .push(Merkmalswirkung::FertigkeitsmaximumBonus { bonus: 2 }),
            3 => {
                p.kataloge
                    .merkmal
                    .get_mut(&id("neutrales-merkmal"))
                    .unwrap()
                    .art = Merkmalsart::Nachteil
            }
            _ => {
                p.kataloge
                    .merkmal
                    .get_mut(&id("neutrales-merkmal"))
                    .unwrap()
                    .wirkungen = vec![Merkmalswirkung::Talentbegabung {
                    talent: RegeldatenKatalogreferenz::Aufgeloest {
                        katalogart: Katalogart::Fertigkeit,
                        id: id("neutrale-kenntnis"),
                    },
                }]
            }
        }
        assert!(
            pruefe_regeldaten(&p)
                .iter()
                .any(|e| e.code.as_str() == "TALENTBEGABUNG_UNGUELTIG"),
            "{art}"
        );
    }
}

fn unfaehigkeit() -> (Regelpaket, Heldenentwurf) {
    let (mut p, mut h) = vorbereitet();
    p.manifest.schema_version = Schemaversion::V42;
    let key = id("neutrales-merkmal");
    p.referenzindex
        .merkmal
        .get_mut(&key)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V42);
    let Fertigkeitseintrag::Talent { gruppe, .. } = &p.kataloge.fertigkeit[&id("neutrales-talent")]
    else {
        panic!()
    };
    let m = p.kataloge.merkmal.get_mut(&key).unwrap();
    m.art = Merkmalsart::Nachteil;
    m.wirkungen = vec![Merkmalswirkung::Talentgruppenunfaehigkeit { gruppe: *gruppe }];
    h.nachteile = Some(vec![h.vorteile.as_mut().unwrap().pop().unwrap()]);
    (p, h)
}

#[test]
fn gruppenunfaehigkeit_erhaelt_startwerte_und_sperrt_steigerungen() {
    let (p, h) = unfaehigkeit();
    let mut ohne = h.clone();
    ohne.nachteile = Some(vec![]);
    let normal = aus(&ohne, &p);
    let mut mit = aus(&h, &p);
    let hat =
        |h: &Heldenentwurf, code: &str| h.pruefergebnisse.iter().any(|e| e.code.as_str() == code);
    assert!(
        hat(&mit, "UNFAEHIGKEIT_FREIGABE"),
        "{:?}",
        mit.pruefergebnisse
    );
    let anlass = mit
        .pruefergebnisse
        .iter()
        .find(|e| e.code.as_str() == "UNFAEHIGKEIT_FREIGABE")
        .unwrap();
    let kontext =
        freigabekontext(&mit, anlass).expect("Zustimmung zur freiwilligen Gruppenunfähigkeit");
    assert!(kontext
        .auswahl
        .contains(&mit.nachteile.as_ref().unwrap()[0].katalog));
    let mut automatisch = mit.clone();
    automatisch.nachteile.as_mut().unwrap()[0].automatisch = true;
    assert!(freigabekontext(&automatisch, anlass).is_none());
    assert_eq!(talent(&normal).endwert, talent(&mit).endwert);
    assert_eq!(talent(&mit).steigerungsspalte, Steigerungsspalte::C);
    assert_eq!(talent(&mit), talent(&aus(&mit, &p)));
    assert!(!hat(&mit, "UNFAEHIGKEIT_TALENTGRUPPE"));
    let t = mit
        .talente
        .as_mut()
        .unwrap()
        .get_mut(&id("neutrales-talent"))
        .unwrap();
    t.steigerungen.push(Steigerung {
        von: Some(t.endwert),
        auf: t.endwert + 1,
        ap_kosten: 0,
        grund: Steigerungsgrund::Wertsteigerung,
        quelle: quelle_fuer(TALENT_REGEL),
    });
    let neu = aus(&mit, &p);
    assert!(hat(&neu, "UNFAEHIGKEIT_TALENTGRUPPE"));
    mit.nachteile = Some(vec![]);
    let weg = aus(&mit, &p);
    assert_eq!(talent(&weg).steigerungsspalte, Steigerungsspalte::B);
    assert!(!hat(&weg, "UNFAEHIGKEIT_TALENTGRUPPE"));
}

#[test]
fn gruppenunfaehigkeit_erfordert_neuen_ursprung_und_eindeutige_gruppe() {
    let (p, _) = unfaehigkeit();
    let fehler = |p: &Regelpaket| {
        pruefe_regeldaten(p)
            .iter()
            .any(|e| e.code.as_str() == "TALENTGRUPPENUNFAEHIGKEIT_UNGUELTIG")
    };
    assert!(!fehler(&p));
    for n in 0..4 {
        let mut p = p.clone();
        let k = id("neutrales-merkmal");
        let m = p.kataloge.merkmal.get_mut(&k).unwrap();
        match n {
            0 => p.manifest.schema_version = Schemaversion::V41,
            1 => {
                p.referenzindex
                    .merkmal
                    .get_mut(&k)
                    .unwrap()
                    .ursprungs_schema_version = Some(Schemaversion::V41)
            }
            2 => m.art = Merkmalsart::Vorteil,
            _ => m.wirkungen.push(m.wirkungen[0].clone()),
        }
        assert!(fehler(&p));
    }
}

#[test]
fn paketwechsel_erhaelt_gekaufte_aktivierungen_und_meldet_verwaiste_steigerungen() {
    let (mut p, mut h) = unfaehigkeit();
    h.nachteile = Some(vec![]);
    let key = id("neutrales-talent");
    let Fertigkeitseintrag::Talent { aktivierung, .. } =
        p.kataloge.fertigkeit.get_mut(&key).unwrap()
    else {
        panic!()
    };
    *aktivierung = Talentaktivierung::Spezial;
    let start = aus(&h, &p);
    assert!(talent(&start).aktiviert);
    p.kataloge
        .kultur
        .get_mut(&id("neutrale-kultur"))
        .unwrap()
        .modifikationen
        .pop();
    let mut neu = Auswertung::neu(start.clone());
    neu.bereinige_pakettalente(&p);
    assert!(!neu.held.talente.unwrap().contains_key(&key));
    for gekauft in [true, false] {
        let mut h = start.clone();
        let t = h.talente.as_mut().unwrap().get_mut(&key).unwrap();
        t.steigerungen.push(Steigerung {
            von: if gekauft { None } else { Some(t.endwert) },
            auf: if gekauft { 0 } else { t.endwert + 1 },
            ap_kosten: 0,
            grund: if gekauft {
                Steigerungsgrund::Aktivierung
            } else {
                Steigerungsgrund::Wertsteigerung
            },
            quelle: quelle_fuer(TALENT_REGEL),
        });
        let h = aus(&h, &p);
        assert_eq!(talent(&h).aktiviert, gekauft);
        assert_eq!(talent(&h).steigerungen.len(), 1);
        assert_eq!(talent(&h).steigerungen[0].ap_kosten > 0, gekauft);
        assert_eq!(
            h.pruefergebnisse
                .iter()
                .any(|e| e.code.as_str() == "TALENT_AKTIVIERUNG_FEHLT"),
            !gekauft
        );
    }
}
