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
    let gesperrt = |h: &Heldenentwurf, name: &str| {
        rkp_zugangshinweise(h, &p, Katalogart::Kultur, &id(name))
            .iter()
            .any(|e| e.code == "KULTUR_NICHT_MIT_RASSE_KOMPATIBEL")
    };
    assert!(gesperrt(&h, "neutrale-kultur"));
    assert!(!gesperrt(&h, "andere-kultur"));
    h.auswahlen.as_mut().unwrap().rassenvarianten.clear();
    assert!(!gesperrt(&h, "neutrale-kultur"));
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

#[test]
fn rassenvariante_ersetzt_automatische_merkmale_ab_schema_30_und_entfaellt_wieder() {
    let (mut p, mut h) = vorbereitet();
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
