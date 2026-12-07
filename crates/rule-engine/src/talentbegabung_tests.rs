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
