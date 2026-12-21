use super::*;
fn id(s: &str) -> KatalogId {
    KatalogId::neu(s).unwrap()
}
fn testpaket() -> Regelpaket {
    serde_json::from_slice(include_bytes!(
        "../tests/fixtures/sprachschriftwahl.rulepack.json"
    ))
    .unwrap()
}
fn definition(p: &mut Regelpaket) -> &mut SprachSchriftwahl {
    let Paketoperation::SprachSchriftwahl { definition } = &mut p
        .kataloge
        .profession
        .get_mut(&id("neutrale-profession"))
        .unwrap()
        .operationen[0]
    else {
        panic!()
    };
    definition
}
fn wahl(p: &Regelpaket, g: &str, ziele: &[&str]) -> Paketwahl {
    Paketwahl {
        sonderfertigkeitsvariante: None,
        ursprung: referenz(p, Katalogart::Profession, "neutrale-profession"),
        wahlgruppen_id: id(&format!("sprachblock-{g}")),
        gewaehlt: ziele
            .iter()
            .map(|t| referenz(p, Katalogart::Fertigkeit, t))
            .collect(),
        punkteverteilung: None,
    }
}
fn held(p: &Regelpaket) -> Heldenentwurf {
    let mut h = vollstaendiger_held(p);
    h.auswahlen.as_mut().unwrap().paketwahlen = vec![
        wahl(p, "hoch", &["sprache-b", "sprache-c"]),
        wahl(p, "niedrig", &["sprache-e", "sprache-f"]),
        wahl(p, "mutter", &["schrift-x"]),
        wahl(p, "weitere", &["schrift-y"]),
    ];
    h
}
fn wert(h: &Heldenentwurf, s: &str) -> i32 {
    h.talente
        .as_ref()
        .and_then(|t| t.get(&id(s)))
        .and_then(|t| t.startwert_aus_paketen)
        .unwrap_or(0)
}
fn aus(h: &Heldenentwurf, p: &Regelpaket) -> Heldenentwurf {
    werte_heldenentwurf_aus(h, p).unwrap()
}
fn atomar(h: &Heldenentwurf, p: &Regelpaket, code: &str) {
    let h = aus(h, p);
    assert!(
        h.pruefergebnisse.iter().any(|e| e.code.as_str() == code),
        "{:?}",
        h.pruefergebnisse
    );
    assert_eq!(wert(&h, "sprache-f"), 0);
    assert_eq!(wert(&h, "schrift-x"), 0);
}
#[test]
fn sprachwahl_addiert_boni_zu_kultur_und_ist_idempotent() {
    let p = testpaket();
    let h = aus(&held(&p), &p);
    assert_eq!(
        [
            wert(&h, "sprache-a"),
            wert(&h, "sprache-b"),
            wert(&h, "sprache-c"),
            wert(&h, "sprache-e"),
            wert(&h, "sprache-f"),
            wert(&h, "schrift-x"),
            wert(&h, "schrift-y")
        ],
        [10, 13, 6, 2, 2, 6, 4]
    );
    assert_eq!(h, aus(&h, &p));
}
#[test]
fn sprachwahl_gleiche_schrift_erhaelt_beide_boni() {
    let p = testpaket();
    let mut h = held(&p);
    h.auswahlen.as_mut().unwrap().paketwahlen[3] = wahl(&p, "weitere", &["schrift-x"]);
    assert_eq!(wert(&aus(&h, &p), "schrift-x"), 10);
}
#[test]
fn sprachwahl_leer_falsch_und_doppelt_vergibt_keine_teilboni() {
    let p = testpaket();
    for (ziele, code) in [
        (vec![], "SPRACHSCHRIFTWAHL_UNVOLLSTAENDIG"),
        (
            vec!["sprache-a", "sprache-b"],
            "SPRACHSCHRIFTWAHL_ZIEL_UNGUELTIG",
        ),
        (vec!["sprache-b", "sprache-b"], "SPRACHSCHRIFTWAHL_DOPPELT"),
        (vec!["sprache-b"], "SPRACHSCHRIFTWAHL_UNGUELTIG"),
        (
            vec!["schrift-x", "sprache-b"],
            "SPRACHSCHRIFTWAHL_ZIEL_UNGUELTIG",
        ),
    ] {
        let mut h = held(&p);
        h.auswahlen.as_mut().unwrap().paketwahlen[0] = wahl(&p, "hoch", &ziele);
        atomar(&h, &p, code);
    }
    let mut h = held(&p);
    h.auswahlen.as_mut().unwrap().paketwahlen[1] = wahl(&p, "niedrig", &["sprache-b", "sprache-g"]);
    atomar(&h, &p, "SPRACHSCHRIFTWAHL_DOPPELT");
}
#[test]
fn sprachwahl_doppelte_gruppen_freie_punkte_und_falsche_arten_scheitern() {
    let p = testpaket();
    let mut h = held(&p);
    let w = h.auswahlen.as_ref().unwrap().paketwahlen[0].clone();
    h.auswahlen.as_mut().unwrap().paketwahlen.push(w);
    atomar(&h, &p, "SPRACHSCHRIFTWAHL_UNGUELTIG");
    let mut h = held(&p);
    h.auswahlen.as_mut().unwrap().paketwahlen[0].punkteverteilung = Some(BTreeMap::new());
    atomar(&h, &p, "SPRACHSCHRIFTWAHL_UNGUELTIG");
    let mut h = held(&p);
    let Katalogreferenz::Aufgeloest { katalogart, .. } =
        &mut h.auswahlen.as_mut().unwrap().paketwahlen[0].gewaehlt[0]
    else {
        panic!()
    };
    *katalogart = Katalogart::Merkmal;
    atomar(&h, &p, "SPRACHSCHRIFTWAHL_UNGUELTIG");
}
#[test]
fn sprachwahl_schriftbindung_benutzt_einzelsprachen_statt_familien() {
    let p = testpaket();
    let mut h = held(&p);
    h.auswahlen.as_mut().unwrap().paketwahlen[2] = wahl(&p, "mutter", &["schrift-y"]);
    atomar(&h, &p, "SPRACHSCHRIFTWAHL_ZIEL_UNGUELTIG");
    let mut h = held(&p);
    h.auswahlen.as_mut().unwrap().paketwahlen[0] = wahl(&p, "hoch", &["sprache-c", "sprache-d"]);
    // Kultur-Zweitsprache b legitimiert y/z auch ohne Professionsbonus.
    h.auswahlen.as_mut().unwrap().paketwahlen[3] = wahl(&p, "weitere", &["schrift-z"]);
    assert_eq!(wert(&aus(&h, &p), "schrift-z"), 4);
}
#[test]
fn sprachwahl_mehrdeutige_mutterschrift_wird_nicht_vorausgewaehlt() {
    let mut p = testpaket();
    definition(&mut p)
        .schriftbindungen
        .get_mut(&id("sprache-a"))
        .unwrap()
        .schriften
        .insert(id("schrift-z"));
    let mut h = held(&p);
    h.auswahlen.as_mut().unwrap().paketwahlen.remove(2);
    let g = aktive_paketwahlgruppen(&h, &p)
        .into_iter()
        .find(|g| g.gruppe.id == id("sprachblock-mutter"))
        .unwrap();
    assert_eq!(g.gruppe.optionen.len(), 2);
    atomar(&h, &p, "SPRACHSCHRIFTWAHL_UNVOLLSTAENDIG");
    h.auswahlen
        .as_mut()
        .unwrap()
        .paketwahlen
        .push(wahl(&p, "mutter", &["schrift-z"]));
    assert_eq!(wert(&aus(&h, &p), "schrift-z"), 6);
}
#[test]
fn sprachwahl_schriftlos_ungeklaert_und_muttersprache_fehlt_bleiben_sichtbar() {
    for (s, code) in [
        ("sprache-c", "SPRACHSCHRIFTWAHL_MUTTERSPRACHE_SCHRIFTLOS"),
        ("sprache-d", "SPRACHSCHRIFTWAHL_SCHRIFTBINDUNG_UNGEKLAERT"),
    ] {
        let mut p = testpaket();
        p.kataloge
            .kultur
            .get_mut(&id("neutrale-kultur"))
            .unwrap()
            .sprachwerte[0]
            .sprache = RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Fertigkeit,
            id: id(s),
        };
        atomar(&held(&p), &p, code);
    }
    let p = testpaket();
    let mut h = held(&p);
    h.auswahlen.as_mut().unwrap().kultur = None;
    atomar(&h, &p, "SPRACHSCHRIFTWAHL_MUTTERSPRACHE_FEHLT");
}
#[test]
fn sprachwahl_schema_und_katalogbindung_sind_verbindlich() {
    for fall in 0..5 {
        let mut p = testpaket();
        match fall {
            0 => p.manifest.schema_version = Schemaversion::V16,
            1 => {
                p.referenzindex
                    .profession
                    .get_mut(&id("neutrale-profession"))
                    .unwrap()
                    .ursprungs_schema_version = Some(Schemaversion::V16)
            }
            2 => {
                definition(&mut p).schriftbindungen.remove(&id("sprache-a"));
            }
            3 => {
                definition(&mut p)
                    .schriftbindungen
                    .get_mut(&id("sprache-a"))
                    .unwrap()
                    .schriften
                    .insert(id("sprache-b"));
            }
            _ => {
                let d = definition(&mut p);
                d.weitere_schrift.id = d.mutterschrift.id.clone();
            }
        }
        assert!(pruefe_regeldaten(&p)
            .iter()
            .any(|e| e.code.as_str() == "SPRACHSCHRIFTWAHL_DEFINITION_UNGUELTIG"));
    }
}
#[test]
fn sprachwahl_abgleich_entfernt_erst_nach_sprachwechsel_ungueltige_ziele() {
    let mut p = testpaket();
    let mut h = aus(&held(&p), &p);
    // Dieselbe Kultur mit neuem Muttersprachenstand simuliert den Quellenwechsel.
    p.kataloge
        .kultur
        .get_mut(&id("neutrale-kultur"))
        .unwrap()
        .sprachwerte[0]
        .sprache = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Fertigkeit,
        id: id("sprache-b"),
    };
    h.auswahlen.as_mut().unwrap().paketwahlen[3] = wahl(&p, "weitere", &["schrift-x"]);
    let a = gleiche_heldenentwurf_nach_aenderung_ab(&h, &p, Erstellungsschritt::Kultur).unwrap();
    assert!(!a.verworfene_folgeentscheidungen.is_empty());
    let w = &a.heldenentwurf.auswahlen.as_ref().unwrap().paketwahlen;
    assert!(!w
        .iter()
        .find(|w| w.wahlgruppen_id == id("sprachblock-hoch"))
        .unwrap()
        .gewaehlt
        .iter()
        .any(|r| heldenreferenz_id(r) == Some(&id("sprache-b"))));
    assert_eq!(wert(&a.heldenentwurf, "schrift-x"), 0);
}

const REGION: &str = "neutrale-sonderfertigkeit";
const KULTUR: &str = "neutrale-kultur";
const VARIANTE: &str = "neutrale-kulturvariante";

fn regionale_definition(p: &mut Regelpaket) -> &mut RegionaleSprachSchriftwahl {
    let Paketoperation::RegionaleSprachSchriftwahl { definition } = &mut p
        .kataloge
        .profession
        .get_mut(&id("neutrale-profession"))
        .unwrap()
        .operationen[0]
    else {
        unreachable!()
    };
    definition
}

fn regionale_testpaket() -> Regelpaket {
    let mut p = testpaket();
    let mut sprachen = definition(&mut p).clone();
    sprachen.fremdsprachen.clear();
    p.manifest.schema_version = Schemaversion::V22;
    p.referenzindex
        .profession
        .get_mut(&id("neutrale-profession"))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V22);
    p.referenzindex
        .kultur
        .get_mut(&id(KULTUR))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V22);
    let quelle = sprachen.quelle;
    let beruf = p
        .kataloge
        .profession
        .get_mut(&id("neutrale-profession"))
        .unwrap();
    beruf.operationen[0] = Paketoperation::RegionaleSprachSchriftwahl {
        definition: Box::new(RegionaleSprachSchriftwahl {
            id: id("sprachblock"),
            fremdsprache: Schriftwahlbonus {
                id: id("sprachblock-fremd"),
                bonus: 6,
            },
            mutterschrift: Schriftwahlbonus {
                id: id("sprachblock-mutter"),
                bonus: 4,
            },
            regionen: BTreeMap::from([(
                id(REGION),
                RegionaleSprachbindung {
                    kultur: id(KULTUR),
                    sprachen: ["sprache-a", "sprache-b", "sprache-f"]
                        .into_iter()
                        .map(id)
                        .collect(),
                    ausgeschlossene_kulturvarianten: BTreeSet::from([id(VARIANTE)]),
                    quelle: quelle.clone(),
                },
            )]),
            schriftbindungen: sprachen.schriftbindungen,
            quelle: quelle.clone(),
        }),
    };
    let sf = p.kataloge.sonderfertigkeit.get_mut(&id(REGION)).unwrap();
    sf.varianten.push(Sonderfertigkeitsvariante {
        id: id("heimat"),
        anzeig_name: "Neutrale Heimat".into(),
        voraussetzungen: vec![],
        verbreitung: None,
        kosten: None,
        wirkungen: Vec::new(),
        quelle: quelle.clone(),
    });
    p.kataloge
        .kultur
        .get_mut(&id(KULTUR))
        .unwrap()
        .kontextregeln
        .push(BedingteRegel {
            regel: Regelreferenz::Aufgeloest {
                id: RegelId::neu("gen-schritt-03-kultur").unwrap(),
            },
            status: Katalogauswahlstatus::Standard,
            wenn: Bedingung::Vergleich {
                links: Wertausdruck::Wahrheitswert { wert: true },
                operator: Vergleichsoperator::Gleich,
                rechts: Wertausdruck::Wahrheitswert { wert: true },
            },
            dann: vec![Paketoperation::SonderfertigkeitVergeben {
                id: id("heimat"),
                sonderfertigkeit: RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Sonderfertigkeit,
                    id: id(REGION),
                },
                vergabe: Sonderfertigkeitsvergabeart::Automatisch,
                variante: Sonderfertigkeitsparameterbindung::Fest { id: id("heimat") },
                quelle: quelle.clone(),
            }],
            sonst: vec![],
            quelle,
        });
    p
}

fn regionale_wahl(p: &Regelpaket, sprache: &[&str], schrift: &[&str]) -> Heldenentwurf {
    let mut h = vollstaendiger_held(p);
    h.auswahlen.as_mut().unwrap().paketwahlen =
        vec![wahl(p, "fremd", sprache), wahl(p, "mutter", schrift)];
    h
}

#[test]
fn regionale_sprachschriftwahl_vergibt_unabhaengige_quellgebundene_boni() {
    let p = regionale_testpaket();
    let h = regionale_wahl(&p, &[], &[]);
    let angebote = aktive_paketwahlgruppen(&h, &p);
    let ids = |gruppe| {
        angebote
            .iter()
            .find(|a| a.gruppe.id == id(gruppe))
            .unwrap()
            .gruppe
            .optionen
            .iter()
            .map(|r| regeldatenreferenz_id(r).unwrap().as_str())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids("sprachblock-fremd"), ["sprache-b", "sprache-f"]);
    assert_eq!(ids("sprachblock-mutter"), ["schrift-x"]);

    for (sprache, schrift, erwartet_sprache, erwartet_schrift) in [
        (&["sprache-b"][..], &["schrift-x"][..], 13, 4),
        (&["sprache-b"][..], &[][..], 13, 0),
        (&[][..], &["schrift-x"][..], 7, 4),
        (&["sprache-a"][..], &["schrift-x"][..], 7, 4),
        (&["sprache-b"][..], &["schrift-y"][..], 13, 0),
    ] {
        let h = aus(&regionale_wahl(&p, sprache, schrift), &p);
        assert_eq!(wert(&h, "sprache-a"), 10);
        assert_eq!(wert(&h, "sprache-b"), erwartet_sprache);
        assert_eq!(wert(&h, "schrift-x"), erwartet_schrift);
        assert_eq!(h, aus(&h, &p));
    }
}

#[test]
fn regionale_sprachschriftwahl_verwirft_nur_entfallene_zieloptionen() {
    let p = regionale_testpaket();
    let mut h = aus(&regionale_wahl(&p, &["sprache-b"], &["schrift-x"]), &p);
    h.auswahlen.as_mut().unwrap().kulturvarianten.push(referenz(
        &p,
        Katalogart::Kulturvariante,
        VARIANTE,
    ));
    let begrenzt =
        gleiche_heldenentwurf_nach_aenderung_ab(&h, &p, Erstellungsschritt::Kultur).unwrap();
    assert_eq!(wert(&begrenzt.heldenentwurf, "sprache-b"), 7);
    assert_eq!(wert(&begrenzt.heldenentwurf, "schrift-x"), 4);
    assert!(begrenzt
        .heldenentwurf
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "REGIONALE_SPRACHWAHL_REGION_OFFEN"));
    assert_eq!(begrenzt.verworfene_folgeentscheidungen.len(), 1);
    let wahlen = &begrenzt
        .heldenentwurf
        .auswahlen
        .as_ref()
        .unwrap()
        .paketwahlen;
    assert!(wahlen
        .iter()
        .any(|w| w.wahlgruppen_id == id("sprachblock-mutter") && w.gewaehlt.len() == 1));
    assert!(!wahlen
        .iter()
        .any(|w| w.wahlgruppen_id == id("sprachblock-fremd") && !w.gewaehlt.is_empty()));

    h.auswahlen.as_mut().unwrap().kulturvarianten.clear();
    let mut p = p;
    p.kataloge
        .kultur
        .get_mut(&id(KULTUR))
        .unwrap()
        .kontextregeln[0]
        .wenn = Bedingung::Vergleich {
        links: Wertausdruck::Wahrheitswert { wert: false },
        operator: Vergleichsoperator::Gleich,
        rechts: Wertausdruck::Wahrheitswert { wert: true },
    };
    assert!(h
        .sonderfertigkeiten
        .iter()
        .any(|sf| heldenreferenz_id(&sf.katalog) == Some(&id(REGION))));
    let h = aus(&h, &p);
    assert_eq!(wert(&h, "sprache-b"), 7);
    assert_eq!(wert(&h, "schrift-x"), 4);
    assert!(h
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "REGIONALE_SPRACHWAHL_REGION_OFFEN"));
}

#[test]
fn regionale_sprachschriftwahl_prueft_komplexitaet_ohne_kuerzung() {
    let mut p = regionale_testpaket();
    let Some(Fertigkeitseintrag::Talent {
        probe: Talentprobe::Sprache { komplexitaet, .. },
        ..
    }) = p.kataloge.fertigkeit.get_mut(&id("sprache-b"))
    else {
        unreachable!()
    };
    *komplexitaet = 12;
    let h = aus(&regionale_wahl(&p, &["sprache-b"], &["schrift-x"]), &p);
    assert_eq!(wert(&h, "sprache-b"), 13);
    assert_eq!(wert(&h, "schrift-x"), 4);
    assert!(h.pruefergebnisse.iter().any(|e| {
        e.code.as_str() == "SPRACHSCHRIFTWAHL_KOMPLEXITAET_UEBERSCHRITTEN"
            && e.pfad.as_str() == "/talente/sprache-b/endwert"
    }));
}

#[test]
fn regionale_sprachschriftwahl_verlangt_belegten_ursprung_und_typgerechte_ziele() {
    for fall in 0..5 {
        let mut p = regionale_testpaket();
        match fall {
            0 => p.manifest.schema_version = Schemaversion::V21,
            1 => {
                p.referenzindex
                    .profession
                    .get_mut(&id("neutrale-profession"))
                    .unwrap()
                    .ursprungs_schema_version = Some(Schemaversion::V21);
            }
            2 => {
                regionale_definition(&mut p)
                    .regionen
                    .get_mut(&id(REGION))
                    .unwrap()
                    .sprachen
                    .insert(id("schrift-y"));
            }
            3 => {
                regionale_definition(&mut p)
                    .regionen
                    .get_mut(&id(REGION))
                    .unwrap()
                    .ausgeschlossene_kulturvarianten
                    .insert(id("fremde-variante"));
            }
            _ => {
                p.kataloge
                    .kultur
                    .get_mut(&id(KULTUR))
                    .unwrap()
                    .kontextregeln
                    .clear();
            }
        }
        assert!(
            pruefe_regeldaten(&p)
                .iter()
                .any(|e| e.code.as_str() == "REGIONALE_SPRACHSCHRIFTWAHL_DEFINITION_UNGUELTIG"),
            "{fall}"
        );
    }
}

const PROFIL: &str = "neutrale-professionsvariante";
const ZWEITSPRACHE: &str = "neutrale-zweitsprache";

fn zusatz_testpaket() -> Regelpaket {
    let mut p = regionale_testpaket();
    p.manifest.schema_version = Schemaversion::V23;
    p.referenzindex
        .professionsvariante
        .get_mut(&id(PROFIL))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V23);
    let beruf = p
        .kataloge
        .profession
        .get_mut(&id("neutrale-profession"))
        .unwrap();
    beruf.paketrolle = Paketrolle::BasisMitPflichtprofil;
    beruf.variantenwahlgruppen = vec![Variantenwahlgruppe {
        id: id("neutrales-pflichtprofil"),
        minimum: 1,
        maximum: 1,
        optionen: BTreeSet::from([id(PROFIL)]),
    }];
    let variante = p.kataloge.professionsvariante.get_mut(&id(PROFIL)).unwrap();
    variante.paketrolle = Paketrolle::Pflichtprofil;
    variante
        .operationen
        .push(Paketoperation::RegionalerSprachSchriftzusatz {
            definition: Box::new(RegionalerSprachSchriftzusatz {
                basiswahl: id("sprachblock"),
                fremdsprache: Schriftwahlbonus {
                    id: id(ZWEITSPRACHE),
                    bonus: 3,
                },
                mutterschrift_bonus: 2,
                quelle: variante.quelle.clone(),
            }),
        });
    p
}

fn zusatz_held(p: &Regelpaket, erste: &[&str], schrift: &[&str], zweite: &[&str]) -> Heldenentwurf {
    let mut h = regionale_wahl(p, erste, schrift);
    let a = h.auswahlen.as_mut().unwrap();
    let ursprung = referenz(p, Katalogart::Professionsvariante, PROFIL);
    a.professionsvarianten = vec![ursprung.clone()];
    a.paketwahlen.push(Paketwahl {
        sonderfertigkeitsvariante: None,
        ursprung,
        wahlgruppen_id: id(ZWEITSPRACHE),
        gewaehlt: zweite
            .iter()
            .map(|id| referenz(p, Katalogart::Fertigkeit, id))
            .collect(),
        punkteverteilung: None,
    });
    h
}

#[test]
fn regionaler_sprachschriftzusatz_vergibt_zweite_sprache_und_dieselbe_schrift() {
    let p = zusatz_testpaket();
    let h = zusatz_held(&p, &["sprache-b"], &["schrift-x"], &["sprache-e"]);
    let angebote = aktive_paketwahlgruppen(&h, &p);
    let zweitwahl = angebote
        .iter()
        .find(|a| a.gruppe.id == id(ZWEITSPRACHE))
        .unwrap();
    assert_eq!(heldenreferenz_id(&zweitwahl.ursprung), Some(&id(PROFIL)));
    assert_eq!((zweitwahl.gruppe.minimum, zweitwahl.gruppe.maximum), (1, 1));
    let ziele: BTreeSet<_> = zweitwahl
        .gruppe
        .optionen
        .iter()
        .filter_map(regeldatenreferenz_id)
        .collect();
    for ausgeschlossen in ["sprache-a", "sprache-b", "schrift-x"] {
        assert!(!ziele.contains(&id(ausgeschlossen)));
    }
    assert!(ziele.contains(&id("sprache-e")));
    assert_eq!(
        angebote
            .iter()
            .filter(|a| a.gruppe.id == id("sprachblock-mutter"))
            .count(),
        1
    );
    let h = aus(&h, &p);
    assert_eq!(wert(&h, "sprache-b"), 13);
    assert_eq!(wert(&h, "sprache-e"), 3);
    assert_eq!(wert(&h, "schrift-x"), 6);
    assert_eq!(wert(&h, "schrift-y"), 0);
    assert_eq!(h, aus(&h, &p));

    for zweite in [
        &[][..],
        &["sprache-a"][..],
        &["sprache-b"][..],
        &["schrift-x"][..],
        &["sprache-e", "sprache-e"][..],
    ] {
        let h = aus(&zusatz_held(&p, &["sprache-b"], &["schrift-x"], zweite), &p);
        assert_eq!(wert(&h, "sprache-a"), 10);
        assert_eq!(wert(&h, "sprache-b"), 13);
        assert_eq!(wert(&h, "sprache-e"), 0);
        assert_eq!(wert(&h, "schrift-x"), 6);
        assert!(h
            .pruefergebnisse
            .iter()
            .any(|p| p.meldung.contains(ZWEITSPRACHE)));
    }
    let h = aus(&zusatz_held(&p, &[], &["schrift-x"], &["sprache-e"]), &p);
    assert_eq!(wert(&h, "sprache-e"), 0);
    assert_eq!(wert(&h, "schrift-x"), 6);
    assert!(h
        .pruefergebnisse
        .iter()
        .any(|p| p.code.as_str() == "REGIONALER_SPRACHZUSATZ_BASISWAHL_FEHLT"));
    let h = aus(
        &zusatz_held(&p, &["sprache-b"], &["schrift-y"], &["sprache-e"]),
        &p,
    );
    assert_eq!(wert(&h, "sprache-e"), 3);
    assert_eq!(wert(&h, "schrift-x"), 0);
    assert_eq!(wert(&h, "schrift-y"), 0);
}

#[test]
fn regionaler_sprachschriftzusatz_bereinigt_abhaengige_wahlen() {
    let p = zusatz_testpaket();
    let h = aus(
        &zusatz_held(&p, &["sprache-b"], &["schrift-x"], &["sprache-f"]),
        &p,
    );
    let mut gewechselt = h.clone();
    gewechselt.auswahlen.as_mut().unwrap().paketwahlen[0] = wahl(&p, "fremd", &["sprache-f"]);
    let neu =
        gleiche_heldenentwurf_nach_aenderung_ab(&gewechselt, &p, Erstellungsschritt::Profession)
            .unwrap();
    assert!(!neu.verworfene_folgeentscheidungen.is_empty());
    let h_neu = neu.heldenentwurf;
    assert_eq!(wert(&h_neu, "sprache-b"), 7);
    assert_eq!(wert(&h_neu, "sprache-f"), 6);
    assert_eq!(wert(&h_neu, "schrift-x"), 6);
    assert!(!h_neu
        .auswahlen
        .unwrap()
        .paketwahlen
        .iter()
        .any(|w| w.wahlgruppen_id == id(ZWEITSPRACHE) && !w.gewaehlt.is_empty()));

    let mut gewechselt = h;
    gewechselt
        .auswahlen
        .as_mut()
        .unwrap()
        .professionsvarianten
        .clear();
    let neu =
        gleiche_heldenentwurf_nach_aenderung_ab(&gewechselt, &p, Erstellungsschritt::Profession)
            .unwrap();
    assert!(!neu.verworfene_folgeentscheidungen.is_empty());
    let h_neu = neu.heldenentwurf;
    assert_eq!(wert(&h_neu, "sprache-b"), 13);
    assert_eq!(wert(&h_neu, "sprache-f"), 0);
    assert_eq!(wert(&h_neu, "schrift-x"), 4);
    assert!(!h_neu
        .auswahlen
        .unwrap()
        .paketwahlen
        .iter()
        .any(|w| w.wahlgruppen_id == id(ZWEITSPRACHE)));
}

#[test]
fn regionaler_sprachschriftzusatz_prueft_herkunft_und_maxima() {
    let mut p = zusatz_testpaket();
    for (talent, maximum) in [("sprache-e", 2), ("schrift-x", 5)] {
        match p.kataloge.fertigkeit.get_mut(&id(talent)).unwrap() {
            Fertigkeitseintrag::Talent {
                probe:
                    Talentprobe::Schrift { komplexitaet, .. }
                    | Talentprobe::Sprache { komplexitaet, .. },
                ..
            } => *komplexitaet = maximum,
            _ => unreachable!(),
        }
    }
    let mut h = zusatz_held(&p, &["sprache-b"], &["schrift-x"], &["sprache-e"]);
    h.auswahlen
        .as_mut()
        .unwrap()
        .professionsvarianten
        .push(referenz(&p, Katalogart::Professionsvariante, PROFIL));
    let gewertet = aus(&h, &p);
    assert_eq!(wert(&gewertet, "sprache-e"), 3);
    assert_eq!(wert(&gewertet, "schrift-x"), 6);
    for talent in ["sprache-e", "schrift-x"] {
        let pfad = format!("/talente/{talent}/endwert");
        assert!(gewertet.pruefergebnisse.iter().any(|e| e.code.as_str()
            == "SPRACHSCHRIFTWAHL_KOMPLEXITAET_UEBERSCHRITTEN"
            && e.pfad.as_str() == pfad));
    }
    for fall in 0..3 {
        let mut p = zusatz_testpaket();
        match fall {
            0 => p.manifest.schema_version = Schemaversion::V22,
            1 => {
                p.referenzindex
                    .professionsvariante
                    .get_mut(&id(PROFIL))
                    .unwrap()
                    .ursprungs_schema_version = Some(Schemaversion::V22)
            }
            _ => {
                p.kataloge
                    .professionsvariante
                    .get_mut(&id(PROFIL))
                    .unwrap()
                    .basisreferenz = None
            }
        }
        assert!(pruefe_regeldaten(&p)
            .iter()
            .any(|e| e.code.as_str() == "REGIONALER_SPRACHSCHRIFTZUSATZ_DEFINITION_UNGUELTIG"));
        let h = zusatz_held(&p, &["sprache-b"], &["schrift-x"], &["sprache-e"]);
        assert!(!aktive_paketwahlgruppen(&h, &p)
            .iter()
            .any(|angebot| angebot.gruppe.id == id(ZWEITSPRACHE)));
        assert!(werte_heldenentwurf_aus(&h, &p).is_err());
    }
}

#[test]
fn nur_feste_schriftboni_enden_ab_schema_59_an_der_komplexitaet() {
    let mut p = testpaket();
    for (schema, bonus, erwartet) in [
        (Schemaversion::V58, 21, 21),
        (Schemaversion::V59, 21, 20),
        (Schemaversion::V59, 20, 20),
        (Schemaversion::V59, 11, 11),
    ] {
        p.manifest.schema_version = schema;
        let mut a = Auswertung::neu(held(&p));
        a.fuege_fertigkeitswert_hinzu(&id("schrift-x"), 2, false, &p);
        a.talentmodifikatoren.insert(id("schrift-x"), bonus - 2);
        a.talentmodifikatoren.insert(id("sprache-b"), 21);
        a.wende_talentmodifikatoren_an(&p);
        assert_eq!(wert(&a.held, "schrift-x"), erwartet);
        assert_eq!(wert(&a.held, "sprache-b"), 21);
        assert_eq!(
            a.held
                .pruefergebnisse
                .iter()
                .any(|e| e.code.as_str() == "SCHRIFT_PAKETWERT_BEGRENZT"),
            erwartet < bonus
        );
    }
}
