use super::*;

fn id(wert: &str) -> KatalogId {
    KatalogId::neu(wert).unwrap()
}

const BERUF: &str = "neutrale-profession";
const GEWEIHT: &str = "neutrale-ordination";
const MORALKODEX: &str = "neutraler-moralkodex";
const PFLICHTEN: &str = "neutrale-verpflichtungen";

fn datenreferenz(art: Katalogart, wert: &str) -> RegeldatenKatalogreferenz {
    RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: art,
        id: id(wert),
    }
}

fn weihepaket() -> Regelpaket {
    let mut paket = paket();
    paket.manifest.schema_version = Schemaversion::V21;
    let vorlage = paket.kataloge.merkmal[&id("neutrales-merkmal")].clone();
    let vorlage_index = paket.referenzindex.merkmal[&vorlage.id].clone();
    for (wert, art, auspraegung, preis) in [
        (
            GEWEIHT,
            Merkmalsart::Vorteil,
            Merkmalsdefinitionauspraegung::Binaer,
            18,
        ),
        (
            MORALKODEX,
            Merkmalsart::Nachteil,
            Merkmalsdefinitionauspraegung::Punkte,
            -6,
        ),
        (
            PFLICHTEN,
            Merkmalsart::Nachteil,
            Merkmalsdefinitionauspraegung::Binaer,
            -12,
        ),
    ] {
        let mut merkmal = vorlage.clone();
        merkmal.id = id(wert);
        merkmal.anzeig_name = wert.to_owned();
        merkmal.art = art;
        merkmal.auspraegung = auspraegung;
        merkmal.gp_berechnung = Wertausdruck::Ganzzahl { wert: preis };
        merkmal.wirkungen = vec![Merkmalswirkung::Paketgebunden];
        let mut index = vorlage_index.clone();
        index.anzeig_name = merkmal.anzeig_name.clone();
        index.ursprungs_schema_version = Some(Schemaversion::V21);
        paket
            .referenzindex
            .merkmal
            .insert(merkmal.id.clone(), index);
        paket.kataloge.merkmal.insert(merkmal.id.clone(), merkmal);
    }
    paket.manifest.eintragsanzahlen.merkmal = paket.kataloge.merkmal.len() as u32;
    paket
        .referenzindex
        .profession
        .get_mut(&id(BERUF))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V21);
    let beruf = paket.kataloge.profession.get_mut(&id(BERUF)).unwrap();
    let definition = Weihevergabe {
        weihe: datenreferenz(Katalogart::Weihe, "neutrale-weihe"),
        geweiht: datenreferenz(Katalogart::Merkmal, GEWEIHT),
        moralkodex: datenreferenz(Katalogart::Merkmal, MORALKODEX),
        moralkodex_wert: 6,
        verpflichtungen: datenreferenz(Katalogart::Merkmal, PFLICHTEN),
        quelle: beruf.quelle.clone(),
    };
    beruf.operationen = vec![
        Paketoperation::WeiheVergeben {
            definition: Box::new(definition),
        },
        Paketoperation::WertAddieren {
            ziel: Wertziel {
                art: Wertzielart::Kap,
                id: None,
                eigenschaft: None,
            },
            wert: Wertausdruck::Ganzzahl { wert: 24 },
        },
    ];
    paket
}

fn weihemerkmale(held: &Heldenentwurf) -> impl Iterator<Item = &Merkmalswahl> {
    held.vorteile
        .iter()
        .chain(held.nachteile.iter())
        .flatten()
        .filter(|w| crate::weihe::ist_automatisches_weihemerkmal(w))
}

#[test]
fn weihe_wird_einmal_kostenfrei_aus_der_berufsbasis_vergeben() {
    let paket = weihepaket();
    let mut ent = vollstaendiger_held(&paket);
    for variante in [None, Some("neutrale-professionsvariante")] {
        ent.auswahlen.as_mut().unwrap().professionsvarianten = variante
            .map(|v| referenz(&paket, Katalogart::Professionsvariante, v))
            .into_iter()
            .collect();
        let held = werte_heldenentwurf_aus(&ent, &paket).unwrap();
        assert_eq!(
            paketweihe(&held, &paket),
            Some(referenz(&paket, Katalogart::Weihe, "neutrale-weihe")),
        );
        let merkmale: Vec<_> = weihemerkmale(&held).collect();
        assert_eq!(merkmale.len(), 3);
        for (wert, ist_vorteil, auspraegung) in [
            (GEWEIHT, true, Merkmalsauspraegung::Boolean(true)),
            (MORALKODEX, false, Merkmalsauspraegung::Integer(6)),
            (PFLICHTEN, false, Merkmalsauspraegung::Boolean(true)),
        ] {
            let liste = if ist_vorteil {
                &held.vorteile
            } else {
                &held.nachteile
            };
            let m = liste
                .as_ref()
                .unwrap()
                .iter()
                .find(|w| heldenreferenz_id(&w.katalog) == Some(&id(wert)))
                .unwrap();
            assert_eq!(m.auspraegung, auspraegung);
            assert_eq!(m.herkunft, Merkmalsherkunft::Profession);
            assert_eq!(m.auswahlstatus, Auswahlstatus::Paketgebunden);
            assert_eq!(m.quelle, weihevergabe(&paket, &id(BERUF)).unwrap().quelle);
            assert!(m.automatisch && m.voraussetzungen_erfuellt);
            assert_eq!(m.gp_wert_effektiv, 0);
            assert!(!m.zaehlt_zum_nachteil_limit && !m.zaehlt_zum_schlechte_eigenschaft_limit);
        }
        assert!(!held
            .gp_konto
            .buchungen
            .iter()
            .any(|b| { [GEWEIHT, MORALKODEX, PFLICHTEN].contains(&b.ursprung_id.as_str()) }));
        let kap = held
            .abgeleitete_werte
            .as_ref()
            .unwrap()
            .karmaenergie
            .as_ref()
            .unwrap();
        assert_eq!(kap.endwert.wert(), 24.0);
        assert_eq!(werte_heldenentwurf_aus(&held, &paket).unwrap(), held);
    }
}

#[test]
fn weihe_ignoriert_frei_eingetragene_und_veraltete_merkmale() {
    let paket = weihepaket();
    let mut held = werte_heldenentwurf_aus(&vollstaendiger_held(&paket), &paket).unwrap();
    let mut frei = weihemerkmale(&held)
        .find(|w| heldenreferenz_id(&w.katalog) == Some(&id(MORALKODEX)))
        .unwrap()
        .clone();
    frei.automatisch = false;
    frei.herkunft = Merkmalsherkunft::Gewaehlt;
    frei.instanz_id = InstanzId::neu("freie-eingabe").unwrap();
    held.nachteile.as_mut().unwrap().push(frei);
    let mut gewertet = werte_heldenentwurf_aus(&held, &paket).unwrap();
    assert_eq!(weihemerkmale(&gewertet).count(), 3);
    let frei = gewertet
        .nachteile
        .as_ref()
        .unwrap()
        .iter()
        .find(|w| w.instanz_id.as_str() == "freie-eingabe")
        .unwrap();
    assert_eq!(frei.gp_wert_effektiv, 0);
    assert!(!frei.voraussetzungen_erfuellt && !frei.zaehlt_zum_nachteil_limit);
    assert!(gewertet
        .pruefergebnisse
        .iter()
        .any(|p| p.code.as_str() == "MERKMAL_NICHT_FREI_WAEHLBAR"));
    assert!(!gewertet
        .gp_konto
        .buchungen
        .iter()
        .any(|b| b.ursprung_id.as_str() == MORALKODEX));

    let auswahl = gewertet.auswahlen.as_mut().unwrap();
    auswahl.weitere_professionen.push(Professionsauswahl {
        profession: auswahl.profession.take().unwrap(),
        varianten: vec![],
        grund: WeitereProfessionsgrund::Veteran,
    });
    let gewertet = werte_heldenentwurf_aus(&gewertet, &paket).unwrap();
    assert!(paketweihe(&gewertet, &paket).is_none());
    assert_eq!(weihemerkmale(&gewertet).count(), 0);
}

#[test]
fn weihe_lehnt_mehrfachvergabe_und_falsche_bindungen_ab() {
    let original = weihepaket();
    let held = vollstaendiger_held(&original);
    let pruefe = |paket: &Regelpaket| {
        assert!(paketweihe(&held, paket).is_none());
        assert!(pruefe_regeldaten(paket)
            .iter()
            .any(|p| p.code.as_str() == "WEIHEVERGABE_UNGUELTIG"));
    };

    let mut doppelt = original.clone();
    let ops = &mut doppelt
        .kataloge
        .profession
        .get_mut(&id(BERUF))
        .unwrap()
        .operationen;
    ops.push(ops[0].clone());
    pruefe(&doppelt);

    let mut falscher_typ = original.clone();
    let Paketoperation::WeiheVergeben { definition } = &mut falscher_typ
        .kataloge
        .profession
        .get_mut(&id(BERUF))
        .unwrap()
        .operationen[0]
    else {
        unreachable!()
    };
    definition.weihe = datenreferenz(Katalogart::Merkmal, GEWEIHT);
    pruefe(&falscher_typ);

    let mut falsche_auspraegung = original.clone();
    falsche_auspraegung
        .kataloge
        .merkmal
        .get_mut(&id(MORALKODEX))
        .unwrap()
        .auspraegung = Merkmalsdefinitionauspraegung::Binaer;
    pruefe(&falsche_auspraegung);

    let mut historisch = original.clone();
    historisch
        .referenzindex
        .profession
        .get_mut(&id(BERUF))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V20);
    pruefe(&historisch);

    let mut variante = original;
    let op = variante
        .kataloge
        .profession
        .get_mut(&id(BERUF))
        .unwrap()
        .operationen
        .remove(0);
    variante
        .kataloge
        .professionsvariante
        .get_mut(&id("neutrale-professionsvariante"))
        .unwrap()
        .operationen
        .push(op);
    pruefe(&variante);
}

const PROFIL: &str = "neutrale-professionsvariante";
const WEITERELITURGIE: &str = "neutrale-weitere-liturgie";
const PROFILRABATT: &str = "neutraler-profilrabatt";
const PAKETSF: &str = "neutrale-paketausbildung";

fn liturgiereferenz(wert: &str) -> ReferenzOderWahlgruppe {
    ReferenzOderWahlgruppe::Referenz {
        referenz: datenreferenz(Katalogart::Liturgie, wert),
    }
}

fn weihepaket_mit_liturgien() -> Regelpaket {
    let mut paket = weihepaket();
    let liturgie = &id("neutrale-liturgie");
    for neue_id in [WEITERELITURGIE, PROFILRABATT] {
        let mut definition = paket.kataloge.liturgie[liturgie].clone();
        definition.id = id(neue_id);
        definition.anzeig_name = neue_id.into();
        let mut index = paket.referenzindex.liturgie[liturgie].clone();
        index.anzeig_name = neue_id.into();
        paket.kataloge.liturgie.insert(id(neue_id), definition);
        paket.referenzindex.liturgie.insert(id(neue_id), index);
    }
    paket.manifest.eintragsanzahlen.liturgie = paket.kataloge.liturgie.len() as u32;
    let mut basis = neutrales_liturgiepaket();
    basis.moralkodex = datenreferenz(Katalogart::Merkmal, MORALKODEX);
    basis.liturgiekenntnis.wert = Wertausdruck::Summe {
        werte: vec![
            Wertausdruck::Ganzzahl { wert: 3 },
            Wertausdruck::Ganzzahl { wert: 4 },
        ],
    };
    basis.verbilligte_liturgien = vec![liturgiereferenz(WEITERELITURGIE)];
    let mut profil = basis.clone();
    profil.liturgiekenntnis.wert = Wertausdruck::Ganzzahl { wert: 0 };
    profil.liturgien = vec![liturgiereferenz(WEITERELITURGIE)];
    profil.verbilligte_liturgien = vec![
        liturgiereferenz("neutrale-liturgie"),
        liturgiereferenz(PROFILRABATT),
    ];
    let beruf = paket.kataloge.profession.get_mut(&id(BERUF)).unwrap();
    beruf.liturgiepaket = Some(basis);
    beruf.operationen.push(Paketoperation::ReferenzHinzufuegen {
        ziel: Sammlungsziel::Sonderfertigkeiten,
        referenz: datenreferenz(Katalogart::Sonderfertigkeit, PAKETSF),
    });
    paket
        .kataloge
        .professionsvariante
        .get_mut(&id(PROFIL))
        .unwrap()
        .liturgiepaket = Some(profil);
    let vorlage = id("neutrale-sonderfertigkeit");
    let mut sf = paket.kataloge.sonderfertigkeit[&vorlage].clone();
    sf.id = id(PAKETSF);
    sf.anzeig_name = PAKETSF.into();
    sf.voraussetzungen.clear();
    sf.varianten.clear();
    let mut index = paket.referenzindex.sonderfertigkeit[&vorlage].clone();
    index.anzeig_name = PAKETSF.into();
    paket.kataloge.sonderfertigkeit.insert(id(PAKETSF), sf);
    paket
        .referenzindex
        .sonderfertigkeit
        .insert(id(PAKETSF), index);
    paket.manifest.eintragsanzahlen.sonderfertigkeit = paket.kataloge.sonderfertigkeit.len() as u32;
    paket
}

#[test]
fn liturgiepaket_baut_weihestartwerte_und_kosten_einmal_auf() {
    let paket = weihepaket_mit_liturgien();
    let ohne_liturgien = weihepaket();
    let mut entwurf = vollstaendiger_held(&paket);
    let variante = referenz(&paket, Katalogart::Professionsvariante, PROFIL);
    for varianten in [
        vec![],
        vec![variante.clone()],
        vec![variante.clone(), variante],
    ] {
        entwurf.auswahlen.as_mut().unwrap().professionsvarianten = varianten;
        let held = werte_heldenentwurf_aus(&entwurf, &paket).unwrap();
        let quelle = werte_heldenentwurf_aus(&entwurf, &ohne_liturgien).unwrap();
        let kenntnis = &held.talente.as_ref().unwrap()[&id("neutrale-liturgiekenntnis")];
        assert_eq!(kenntnis.art, Fertigkeitsart::Liturgiekenntnis);
        assert_eq!(kenntnis.startwert_aus_paketen, Some(7));
        assert_eq!(kenntnis.endwert, 7);
        assert_eq!(held.abgeleitete_werte, quelle.abgeleitete_werte);
        assert_eq!(held.gp_konto, quelle.gp_konto);
        assert_eq!(held.ap_konto, quelle.ap_konto);
        assert_eq!(
            weihemerkmale(&held).collect::<Vec<_>>(),
            weihemerkmale(&quelle).collect::<Vec<_>>()
        );
        let mut ausbildung = held
            .sonderfertigkeiten
            .iter()
            .filter(|sf| heldenreferenz_id(&sf.katalog) == Some(&id(PAKETSF)));
        let sf = ausbildung.next().unwrap();
        assert!(ausbildung.next().is_none());
        assert!(sf.erworben && sf.einsetzbar);
        assert_eq!(sf.zahlungswaehrung, Zahlungswaehrung::Enthalten);
        assert_eq!(sf.effektive_ap_kosten, 0);
        assert_eq!(werte_heldenentwurf_aus(&held, &paket).unwrap(), held);
    }
}

#[test]
fn liturgiepaket_vererbt_erwerb_und_verbilligung_ueber_gueltigen_professionspfad() {
    let mut paket = weihepaket_mit_liturgien();
    let mut held = vollstaendiger_held(&paket);
    let status = |held: &Heldenentwurf, paket: &Regelpaket| {
        paketliturgien(held, paket)
            .iter()
            .map(|wert| {
                (
                    heldenreferenz_id(&wert.liturgie).unwrap().clone(),
                    (
                        heldenreferenz_id(&wert.ursprung).unwrap().clone(),
                        wert.verbilligt,
                    ),
                )
            })
            .collect::<BTreeMap<_, _>>()
    };
    let basis = BTreeMap::from([
        (id("neutrale-liturgie"), (id(BERUF), false)),
        (id(WEITERELITURGIE), (id(BERUF), true)),
    ]);
    assert_eq!(status(&held, &paket), basis);
    let variante = referenz(&paket, Katalogart::Professionsvariante, PROFIL);
    let mut faelschung = variante.clone();
    if let Katalogreferenz::Aufgeloest { anzeig_name, .. } = &mut faelschung {
        anzeig_name.push_str(" veraltet");
    }
    held.auswahlen.as_mut().unwrap().professionsvarianten = vec![faelschung];
    assert_eq!(status(&held, &paket), basis);
    held.auswahlen.as_mut().unwrap().professionsvarianten = vec![variante.clone(), variante];
    assert_eq!(
        status(&held, &paket),
        BTreeMap::from([
            (id("neutrale-liturgie"), (id(BERUF), false)),
            (id(WEITERELITURGIE), (id(PROFIL), false)),
            (id(PROFILRABATT), (id(PROFIL), true)),
        ])
    );
    let unzugaenglich = &mut paket
        .kataloge
        .liturgie
        .get_mut(&id(WEITERELITURGIE))
        .unwrap()
        .zugang;
    unzugaenglich.art = Liturgiezugangsart::Speziell;
    unzugaenglich.kulte[0].ziel = Liturgiekultziel::Gruppe {
        gruppe: Kultgruppe::Hranga,
    };
    assert!(!status(&held, &paket).contains_key(&id(WEITERELITURGIE)));
    held.auswahlen.as_mut().unwrap().profession = None;
    assert!(paketliturgien(&held, &paket).is_empty());
}
