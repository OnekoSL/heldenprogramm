use super::*;
fn id(s: &str) -> KatalogId {
    KatalogId::neu(s).unwrap()
}
fn vorbereitet() -> (Regelpaket, Heldenentwurf) {
    let mut p = paket();
    p.manifest.schema_version = Schemaversion::V31;
    p.referenzindex
        .merkmal
        .get_mut(&id("neutrales-merkmal"))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V31);
    let m = p
        .kataloge
        .merkmal
        .get_mut(&id("neutrales-merkmal"))
        .unwrap();
    m.art = Merkmalsart::Vorteil;
    m.auspraegung = Merkmalsdefinitionauspraegung::Binaer;
    m.punktebereich = None;
    m.gp_berechnung = Wertausdruck::Ganzzahl { wert: 3 };
    m.marker = Merkmalsdefinitionsmarker {
        magisch: true,
        magiestatus: [Magiestatus::Viertelzauberer].into(),
        gabe: false,
        schlechte_eigenschaft: false,
    };
    m.voraussetzungen.clear();
    m.unvereinbar_mit.clear();
    m.wirkungen = vec![
        Merkmalswirkung::ViertelzaubererGrundlage {
            asp_modifikation: -4,
        },
        Merkmalswirkung::Paketgebunden,
    ];
    let h = vollstaendiger_held(&p);
    (p, h)
}
fn aus(h: &Heldenentwurf, p: &Regelpaket) -> Heldenentwurf {
    werte_heldenentwurf_aus(h, p).unwrap()
}
fn asp(h: &Heldenentwurf) -> &Wertzustand {
    h.abgeleitete_werte
        .as_ref()
        .unwrap()
        .astralenergie
        .as_ref()
        .unwrap()
}

#[test]
fn grundlage_rechnet_einmal_ohne_erwerb_und_entfaellt_mit_dem_paket() {
    let (mut p, h) = vorbereitet();
    let h = aus(&h, &p);
    assert_eq!(asp(&h).endwert.wert(), asp(&h).basiswert.wert() - 4.);
    assert_eq!(magiestatus(&p, &h), Some(Magiestatus::Viertelzauberer));
    assert_eq!(h, aus(&h, &p));
    assert!(!h
        .gp_konto
        .buchungen
        .iter()
        .any(|b| b.id.as_str().contains("neutrales-merkmal")));
    p.kataloge
        .rasse
        .get_mut(&id("neutrale-rasse"))
        .unwrap()
        .automatische_vorteile
        .clear();
    let weg = aus(&h, &p);
    assert!(weg
        .abgeleitete_werte
        .as_ref()
        .unwrap()
        .astralenergie
        .is_none());
    assert_eq!(magiestatus(&p, &weg), None);
}

#[test]
fn vorhandene_asp_und_hoehere_professionsmagie_ersetzen_die_grundlage() {
    let (mut p, h) = vorbereitet();
    p.kataloge
        .rasse
        .get_mut(&id("neutrale-rasse"))
        .unwrap()
        .grundwertmodifikatoren
        .insert(id("astralenergie"), -2);
    let a = aus(&h, &p);
    assert_eq!(asp(&a).endwert.wert(), asp(&a).basiswert.wert() - 2.);
    p.kataloge
        .rasse
        .get_mut(&id("neutrale-rasse"))
        .unwrap()
        .grundwertmodifikatoren
        .remove(&id("astralenergie"));
    p.kataloge
        .profession
        .get_mut(&id("neutrale-profession"))
        .unwrap()
        .magiepaket = Some(ProfessionsMagiepaket {
        akademielehre: None,
        fremdzauber: vec![],
        magiestatus: Some(Magiestatus::Halbzauberer),
        asp_modifikation: Some(9),
        repraesentation: None,
        ritualkenntnis: None,
        merkmale: vec![],
        hauszauber: vec![],
        zauber: vec![],
        verbilligte_zauber: vec![],
        sonderfertigkeiten: vec![],
    });
    let b = aus(&a, &p);
    assert_eq!(asp(&b).endwert.wert(), asp(&b).basiswert.wert() + 9.);
    assert_eq!(magiestatus(&p, &b), Some(Magiestatus::Halbzauberer));
    assert!(b
        .vorteile
        .as_ref()
        .unwrap()
        .iter()
        .all(|w| heldenreferenz_id(&w.katalog) != Some(&id("neutrales-merkmal"))));
    assert_eq!(b, aus(&b, &p));
    p.kataloge
        .profession
        .get_mut(&id("neutrale-profession"))
        .unwrap()
        .magiepaket = None;
    let c = aus(&b, &p);
    assert_eq!(asp(&c).endwert.wert(), asp(&c).basiswert.wert() - 4.);
}

#[test]
fn optionen_vergeben_keine_zauber_und_regulaere_kenntnisse_sind_unzulaessig() {
    let (mut p, h) = vorbereitet();
    p.referenzindex
        .kultur
        .get_mut(&id("neutrale-kultur"))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V31);
    let k = p.kataloge.kultur.get_mut(&id("neutrale-kultur")).unwrap();
    k.automatische_merkmale = vec![RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Merkmal,
        id: id("neutrales-merkmal"),
    }];
    k.magiepaket = Some(Magiepaket {
        optionale_uebernatuerliche_begabungen: vec![RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Zauber,
            id: id("neutraler-zauber"),
        }],
        zauberlisten: vec![],
        hauszauber_wahlen: vec![],
        leittalent_wahlen: vec![],
        magische_sonderfertigkeiten: vec![],
        ausruestung: vec![],
        besonderer_besitz: vec![],
    });
    let mut a = aus(&h, &p);
    assert!(a.zauber.as_ref().is_none_or(|z| z.is_empty()));
    assert_eq!(asp(&a).endwert.wert(), asp(&a).basiswert.wert() - 4.);
    a.zauber = Some(
        [(
            id("neutraler-zauber"),
            Zauberzustand {
                katalog: referenz(&p, Katalogart::Zauber, "neutraler-zauber"),
                aktiviert: true,
                startwert_aus_paketen: Some(0),
                steigerungen: vec![],
                endwert: 0,
                komplexitaet: Zauberkomplexitaet::A,
                effektive_steigerungsspalte: Steigerungsspalte::A,
                repraesentation: referenz(
                    &p,
                    Katalogart::Repraesentation,
                    "neutrale-repraesentation",
                ),
                eigene_repraesentation: false,
                hauszauber: false,
                merkmale: vec![],
                begabung_zauber: false,
            },
        )]
        .into(),
    );
    assert!(aus(&a, &p)
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "VIERTELZAUBERER_REGULAERE_ZAUBER"));
    let options = &mut p
        .kataloge
        .kultur
        .get_mut(&id("neutrale-kultur"))
        .unwrap()
        .magiepaket
        .as_mut()
        .unwrap()
        .optionale_uebernatuerliche_begabungen;
    options.push(options[0].clone());
    assert!(pruefe_regeldaten(&p)
        .iter()
        .any(|e| e.code.as_str() == "BEGABUNGSOPTIONEN_UNGUELTIG"));
}

#[test]
fn neue_grundlage_verlangt_neuen_ursprung_und_keinen_freien_kauf() {
    let (mut p, h) = vorbereitet();
    p.referenzindex
        .merkmal
        .get_mut(&id("neutrales-merkmal"))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V30);
    assert!(pruefe_regeldaten(&p)
        .iter()
        .any(|e| e.code.as_str() == "VIERTELZAUBERER_GRUNDLAGE_UNGUELTIG"));
    p.referenzindex
        .merkmal
        .get_mut(&id("neutrales-merkmal"))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V31);
    let mut a = aus(&h, &p);
    p.kataloge
        .rasse
        .get_mut(&id("neutrale-rasse"))
        .unwrap()
        .automatische_vorteile
        .clear();
    for w in a.vorteile.as_mut().unwrap() {
        w.automatisch = false;
        w.herkunft = Merkmalsherkunft::Gewaehlt;
    }
    assert!(aus(&a, &p)
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "MERKMAL_NICHT_FREI_WAEHLBAR"));
}
