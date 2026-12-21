use super::*;
fn id(s: &str) -> KatalogId {
    KatalogId::neu(s).unwrap()
}
fn vorbereitet() -> (Regelpaket, Heldenentwurf) {
    let mut p = paket();
    p.manifest.schema_version = Schemaversion::V30;
    let mut k = p.kataloge.kultur[&id("neutrale-kultur")].clone();
    k.id = id("andere-kultur");
    k.anzeig_name = "Andere Kultur".into();
    p.kataloge.kultur.insert(k.id.clone(), k);
    p.manifest.eintragsanzahlen.kultur = p.kataloge.kultur.len() as u32;
    let mut ix = p.referenzindex.kultur[&id("neutrale-kultur")].clone();
    ix.anzeig_name = "Andere Kultur".into();
    p.referenzindex.kultur.insert(id("andere-kultur"), ix);
    let quelle = p.kataloge.rasse[&id("neutrale-rasse")].quelle.clone();
    let v = Rassenvariante {
        kulturzugaenge: Some(Rassenkulturzugaenge {
            ueblich: vec![BedingteReferenz {
                referenz: RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Kultur,
                    id: id("andere-kultur"),
                },
                bedingung: None,
            }],
            moeglich: vec![],
        }),
        auswahlmetadaten: None,
        id: id("andere-abstammung"),
        anzeig_name: "Andere Abstammung".into(),
        basis_id: id("neutrale-rasse"),
        auswaehlbar_als_eintrag: true,
        kostenart: Kostenart::Gesamt,
        gp_angabe: 0,
        effektive_gp: 0,
        operationen: vec![],
        erbt_unveraendert: BTreeSet::new(),
        kompatibel_mit: BTreeSet::new(),
        unvereinbar_mit: BTreeSet::new(),
        quelle,
    };
    p.kataloge.rassenvariante.insert(v.id.clone(), v);
    p.manifest.eintragsanzahlen.rassenvariante = p.kataloge.rassenvariante.len() as u32;
    let mut ix = p.referenzindex.rasse[&id("neutrale-rasse")].clone();
    ix.anzeig_name = "Andere Abstammung".into();
    ix.ursprungs_schema_version = Some(Schemaversion::V30);
    p.referenzindex
        .rassenvariante
        .insert(id("andere-abstammung"), ix);
    let mut h = vollstaendiger_held(&p);
    h.auswahlen.as_mut().unwrap().rassenvarianten = vec![referenz(
        &p,
        Katalogart::Rassenvariante,
        "andere-abstammung",
    )];
    (p, h)
}
#[test]
fn rassenvariante_ersetzt_kulturzugaenge_und_basis_gilt_nach_entfernung() {
    let (p, mut h) = vorbereitet();
    let code = "KULTUR_NICHT_MIT_RASSE_KOMPATIBEL";
    for mit_variante in [true, false] {
        if !mit_variante {
            h.auswahlen.as_mut().unwrap().rassenvarianten.clear();
        }
        for (name, gesperrt) in [
            ("neutrale-kultur", mit_variante),
            ("andere-kultur", !mit_variante),
        ] {
            h.auswahlen.as_mut().unwrap().kultur = Some(referenz(&p, Katalogart::Kultur, name));
            let hinweise = rkp_zugangshinweise(&h, &p, Katalogart::Kultur, &id(name));
            assert_eq!(hinweise.iter().any(|e| e.code == code), gesperrt);
            let ausgewertet = werte_heldenentwurf_aus(&h, &p).unwrap();
            assert_eq!(
                ausgewertet
                    .pruefergebnisse
                    .iter()
                    .filter(|e| e.code.as_str() == code)
                    .count(),
                usize::from(gesperrt),
                "{name}, mit Variante: {mit_variante}"
            );
        }
    }
}

#[test]
fn fremde_rassenvariante_schaltet_keine_zusaetzliche_kultur_frei() {
    let (mut p, mut h) = vorbereitet();
    let mut andere_rasse = p.kataloge.rasse[&id("neutrale-rasse")].clone();
    andere_rasse.id = id("andere-rasse");
    let index = p.referenzindex.rasse[&id("neutrale-rasse")].clone();
    p.referenzindex.rasse.insert(andere_rasse.id.clone(), index);
    p.kataloge
        .rasse
        .insert(andere_rasse.id.clone(), andere_rasse);
    p.manifest.eintragsanzahlen.rasse += 1;
    let a = h.auswahlen.as_mut().unwrap();
    a.rasse = Some(referenz(&p, Katalogart::Rasse, "andere-rasse"));
    a.kultur = Some(referenz(&p, Katalogart::Kultur, "andere-kultur"));
    let ausgewaehlt = werte_heldenentwurf_aus(&h, &p).unwrap();
    assert!(ausgewaehlt
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "KULTUR_NICHT_MIT_RASSE_KOMPATIBEL"));
}

#[test]
fn rassenkulturzugang_verlangt_neuen_ursprung_eindeutige_ziele_und_kulturart() {
    let (p, _) = vorbereitet();
    for fall in 0..5 {
        let mut p = p.clone();
        match fall {
            0 => {}
            1 => p.manifest.schema_version = Schemaversion::V29,
            2 => {
                p.referenzindex
                    .rassenvariante
                    .get_mut(&id("andere-abstammung"))
                    .unwrap()
                    .ursprungs_schema_version = Some(Schemaversion::V29)
            }
            3 => {
                let z = p
                    .kataloge
                    .rassenvariante
                    .get_mut(&id("andere-abstammung"))
                    .unwrap()
                    .kulturzugaenge
                    .as_mut()
                    .unwrap();
                z.moeglich = z.ueblich.clone();
            }
            _ => {
                p.kataloge
                    .rassenvariante
                    .get_mut(&id("andere-abstammung"))
                    .unwrap()
                    .kulturzugaenge
                    .as_mut()
                    .unwrap()
                    .ueblich[0]
                    .referenz = RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Profession,
                    id: id("neutrale-profession"),
                }
            }
        }
        assert_eq!(
            pruefe_regeldaten(&p)
                .iter()
                .any(|e| e.code.as_str() == "RASSEN_KULTURZUGANG_UNGUELTIG"),
            fall != 0,
            "{fall}"
        );
    }
}

fn mit_zweitem_merkmal() -> (Regelpaket, Heldenentwurf) {
    let (mut p, h) = vorbereitet();
    p.kataloge
        .rassenvariante
        .get_mut(&id("andere-abstammung"))
        .unwrap()
        .kulturzugaenge = None;
    let mut m = p.kataloge.merkmal[&id("neutrales-merkmal")].clone();
    m.id = id("anderes-merkmal");
    m.anzeig_name = "Anderes Merkmal".into();
    m.auspraegung = Merkmalsdefinitionauspraegung::Binaer;
    m.voraussetzungen.clear();
    m.wirkungen = vec![Merkmalswirkung::Geschwindigkeitsmodifikator { wert: -1 }];
    p.kataloge.merkmal.insert(m.id.clone(), m);
    let mut ix = p.referenzindex.merkmal[&id("neutrales-merkmal")].clone();
    ix.anzeig_name = "Anderes Merkmal".into();
    p.referenzindex.merkmal.insert(id("anderes-merkmal"), ix);
    p.manifest.eintragsanzahlen.merkmal = p.kataloge.merkmal.len() as u32;
    (p, h)
}

#[test]
fn rassenvariante_ersetzt_automatische_merkmale_ab_schema_30_und_entfaellt_wieder() {
    let (mut p, mut h) = mit_zweitem_merkmal();
    p.kataloge
        .rassenvariante
        .get_mut(&id("andere-abstammung"))
        .unwrap()
        .operationen
        .push(Paketoperation::SammlungErsetzen {
            ziel: Sammlungsziel::Vorteile,
            referenzen: vec![RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Merkmal,
                id: id("anderes-merkmal"),
            }],
        });
    let eval = |h: &Heldenentwurf, p: &Regelpaket| werte_heldenentwurf_aus(h, p).unwrap();
    let neu = eval(&h, &p);
    let ids = |h: &Heldenentwurf| {
        h.vorteile
            .iter()
            .flatten()
            .filter(|m| m.automatisch && m.herkunft == Merkmalsherkunft::Rasse)
            .map(|m| heldenreferenz_id(&m.katalog).unwrap().as_str().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&neu), vec!["anderes-merkmal"]);
    assert_eq!(eval(&neu, &p), neu);
    h = neu.clone();
    h.auswahlen.as_mut().unwrap().rassenvarianten.clear();
    let weg = eval(&h, &p);
    assert_eq!(ids(&weg), vec!["neutrales-merkmal"]);
    assert_eq!(
        neu.abgeleitete_werte
            .as_ref()
            .unwrap()
            .geschwindigkeit
            .endwert
            .wert()
            + 1.,
        weg.abgeleitete_werte
            .as_ref()
            .unwrap()
            .geschwindigkeit
            .endwert
            .wert()
    );
    let mut alt = p.clone();
    alt.manifest.schema_version = Schemaversion::V29;
    alt.referenzindex
        .rassenvariante
        .get_mut(&id("andere-abstammung"))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V29);
    assert_eq!(ids(&eval(&neu, &alt)), vec!["neutrales-merkmal"]);
    p.kataloge
        .rassenvariante
        .get_mut(&id("andere-abstammung"))
        .unwrap()
        .operationen[0] = Paketoperation::SammlungErsetzen {
        ziel: Sammlungsziel::Nachteile,
        referenzen: vec![RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Merkmal,
            id: id("anderes-merkmal"),
        }],
    };
    assert!(eval(&neu, &p)
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "AUTOMATISCHES_RASSENMERKMAL_UNGUELTIG"));
}

#[test]
fn einzelnes_rassenmerkmal_wird_ab_schema_32_nur_einmal_ausgetauscht() {
    let (mut paket, held) = mit_zweitem_merkmal();
    let merkmal = |name| RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Merkmal,
        id: id(name),
    };
    let hinzufuegen = Paketoperation::ReferenzHinzufuegen {
        ziel: Sammlungsziel::Vorteile,
        referenz: merkmal("anderes-merkmal"),
    };
    paket
        .kataloge
        .rassenvariante
        .get_mut(&id("andere-abstammung"))
        .unwrap()
        .operationen = vec![
        Paketoperation::ReferenzEntfernen {
            ziel: Sammlungsziel::Vorteile,
            referenz: merkmal("neutrales-merkmal"),
        },
        hinzufuegen.clone(),
        hinzufuegen,
    ];
    paket
        .kataloge
        .merkmal
        .get_mut(&id("anderes-merkmal"))
        .unwrap()
        .wirkungen
        .push(Merkmalswirkung::MagiestatusSetzen {
            status: Magiestatus::Vollzauberer,
        });
    let automatik = |auswertung: &Heldenentwurf| {
        auswertung
            .vorteile
            .iter()
            .flatten()
            .filter(|m| m.automatisch && m.herkunft == Merkmalsherkunft::Rasse)
            .map(|m| heldenreferenz_id(&m.katalog).unwrap().clone())
            .collect::<Vec<_>>()
    };
    for (manifest, ursprung) in [
        (Schemaversion::V31, Schemaversion::V32),
        (Schemaversion::V32, Schemaversion::V31),
        (Schemaversion::V32, Schemaversion::V32),
    ] {
        paket.manifest.schema_version = manifest;
        paket
            .referenzindex
            .rassenvariante
            .get_mut(&id("andere-abstammung"))
            .unwrap()
            .ursprungs_schema_version = Some(ursprung);
        let aktiv = manifest == Schemaversion::V32 && ursprung == Schemaversion::V32;
        let mut ausgewertet = werte_heldenentwurf_aus(&held, &paket).unwrap();
        assert_eq!(
            magiestatus(&paket, &held) == Some(Magiestatus::Vollzauberer),
            aktiv
        );
        assert_eq!(
            automatik(&ausgewertet),
            vec![id(if aktiv {
                "anderes-merkmal"
            } else {
                "neutrales-merkmal"
            })]
        );
        assert_eq!(
            werte_heldenentwurf_aus(&ausgewertet, &paket).unwrap(),
            ausgewertet
        );
        ausgewertet
            .auswahlen
            .as_mut()
            .unwrap()
            .rassenvarianten
            .clear();
        let ohne = werte_heldenentwurf_aus(&ausgewertet, &paket).unwrap();
        assert_eq!(automatik(&ohne), vec![id("neutrales-merkmal")]);
    }
}

#[test]
fn ausstehende_rassenmerkmale_bleiben_offen_ohne_falschen_typfehler() {
    let (mut paket, held) = vorbereitet();
    paket.manifest.schema_version = Schemaversion::V32;
    paket
        .referenzindex
        .rassenvariante
        .get_mut(&id("andere-abstammung"))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V32);
    let offen = RegeldatenKatalogreferenz::Ausstehend {
        katalogart: Katalogart::Merkmal,
        erwartete_id: Some(id("noch-offen")),
        anzeig_name: "Noch offen".into(),
        grund: AusstehenderReferenzgrund::KatalogeintragFehlt,
        detail: Some("Ausstehendes Rassenmerkmal".into()),
        quelle: None,
    };
    for (basis, operationen) in [
        (vec![offen.clone()], vec![]),
        (
            vec![],
            vec![Paketoperation::ReferenzHinzufuegen {
                ziel: Sammlungsziel::Vorteile,
                referenz: offen.clone(),
            }],
        ),
        (
            vec![offen.clone()],
            vec![Paketoperation::SammlungErsetzen {
                ziel: Sammlungsziel::Vorteile,
                referenzen: vec![offen],
            }],
        ),
    ] {
        paket
            .kataloge
            .rasse
            .get_mut(&id("neutrale-rasse"))
            .unwrap()
            .automatische_vorteile = basis;
        paket
            .kataloge
            .rassenvariante
            .get_mut(&id("andere-abstammung"))
            .unwrap()
            .operationen = operationen;
        let ausgewertet = werte_heldenentwurf_aus(&held, &paket).unwrap();
        let meldungen = &ausgewertet.pruefergebnisse;
        assert_eq!(
            meldungen
                .iter()
                .filter(|m| m.code.as_str() == "REFERENZ_AUSSTEHEND"
                    && m.meldung == "Ausstehendes Rassenmerkmal")
                .count(),
            1,
            "{meldungen:?}"
        );
        assert!(!meldungen
            .iter()
            .any(|m| m.code.as_str() == "AUTOMATISCHES_RASSENMERKMAL_UNGUELTIG"));
    }
}

#[test]
fn kulturvariante_ist_nur_bei_passender_basis_nachholbar_und_bleibt_pflicht() {
    let (mut paket, mut held) = vorbereitet();
    let kultur = id("neutrale-kultur");
    let variante = id("neutrale-kulturvariante");
    let eintrag = paket
        .kataloge
        .rassenvariante
        .get_mut(&id("andere-abstammung"))
        .unwrap();
    let zugang = &mut eintrag.kulturzugaenge.as_mut().unwrap().ueblich[0];
    zugang.referenz = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Kultur,
        id: kultur.clone(),
    };
    zugang.bedingung = Some(Bedingung::Katalogauswahl {
        referenz: RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Kulturvariante,
            id: variante.clone(),
        },
        gewaehlt: true,
    });
    let code = "KULTUR_ZUGANGSBEDINGUNG";
    let status = |h: &Heldenentwurf, p: &Regelpaket| {
        rkp_zugangshinweise(h, p, Katalogart::Kultur, &kultur)
            .into_iter()
            .find(|e| e.code == code)
            .map(|e| e.status)
    };
    held.auswahlen.as_mut().unwrap().kulturvarianten.clear();
    paket
        .kataloge
        .kultur
        .get_mut(&kultur)
        .unwrap()
        .varianten
        .clear();
    assert_eq!(status(&held, &paket), Some(RkpZugangsstatus::Gesperrt));
    paket
        .kataloge
        .kultur
        .get_mut(&kultur)
        .unwrap()
        .varianten
        .push(variante.clone());
    assert_eq!(status(&held, &paket), Some(RkpZugangsstatus::Offen));
    let fehler = |h: &Heldenentwurf| {
        werte_heldenentwurf_aus(h, &paket)
            .unwrap()
            .pruefergebnisse
            .iter()
            .any(|e| e.code.as_str() == code)
    };
    assert!(fehler(&held));
    held.auswahlen
        .as_mut()
        .unwrap()
        .kulturvarianten
        .push(referenz(
            &paket,
            Katalogart::Kulturvariante,
            variante.as_str(),
        ));
    assert_eq!(status(&held, &paket), None);
    assert!(!fehler(&held));
}
