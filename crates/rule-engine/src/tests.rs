use std::collections::{BTreeMap, BTreeSet};

use proptest::{
    prelude::*,
    test_runner::{Config as ProptestConfig, RngSeed},
};

use super::*;

fn paket() -> Regelpaket {
    serde_json::from_slice(include_bytes!("../tests/fixtures/neutral.rulepack.json")).unwrap()
}

fn neutrales_ritualpaket() -> Ritualpaket {
    let referenz = |katalogart, id| RegeldatenKatalogreferenz::Aufgeloest {
        katalogart,
        id: KatalogId::neu(id).unwrap(),
    };
    Ritualpaket {
        tradition: referenz(Katalogart::Tradition, "neutrale-tradition"),
        ritualkenntnisse: vec![Wertvergabe {
            referenz: referenz(Katalogart::Fertigkeit, "neutrale-kenntnis"),
            wert: Wertausdruck::Ganzzahl { wert: 3 },
        }],
        rituale: vec![ReferenzOderWahlgruppe::Referenz {
            referenz: referenz(Katalogart::Ritual, "neutrales-ritual"),
        }],
        verbilligte_rituale: Vec::new(),
        bedingte_rituale: Vec::new(),
        ritualgegenstaende: Vec::new(),
        bedingungen: Vec::new(),
    }
}

#[test]
fn ritualpaket_verwendet_vier_getrennte_kenntnisse_ohne_erfundene_feste_proben() {
    let mut paket = paket();
    let mut vergabe = neutrales_ritualpaket();
    let kenntnis = paket.kataloge.fertigkeit[&KatalogId::neu("neutrale-kenntnis").unwrap()].clone();
    let index =
        paket.referenzindex.fertigkeit[&KatalogId::neu("neutrale-kenntnis").unwrap()].clone();
    vergabe.ritualkenntnisse.clear();
    for nummer in 1..=4 {
        let id = KatalogId::neu(format!("kenntnis-{nummer}")).unwrap();
        let mut k = kenntnis.clone();
        if let Fertigkeitseintrag::Ritualkenntnis {
            id: kenntnis_id,
            probe,
            ..
        } = &mut k
        {
            *kenntnis_id = id.clone();
            if nummer == 4 {
                *probe = Ritualkenntnisprobe::Fest {
                    eigenschaften: [
                        RegelEigenschaft::Mu,
                        RegelEigenschaft::In,
                        RegelEigenschaft::Ko,
                    ],
                };
            }
        }
        paket.kataloge.fertigkeit.insert(id.clone(), k);
        paket
            .referenzindex
            .fertigkeit
            .insert(id.clone(), index.clone());
        vergabe.ritualkenntnisse.push(Wertvergabe {
            referenz: RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Fertigkeit,
                id,
            },
            wert: Wertausdruck::Ganzzahl { wert: 3 + nummer },
        });
    }
    let mut auswertung = Auswertung::neu(vollstaendiger_held(&paket));
    auswertung.uebernehme_ritualpaket(
        &KatalogId::neu("neutrale-profession").unwrap(),
        &vergabe,
        &paket,
    );
    for nummer in 1..=4 {
        let id = KatalogId::neu(format!("kenntnis-{nummer}")).unwrap();
        let wert = &auswertung.held.talente.as_ref().unwrap()[&id];
        assert_eq!(wert.startwert_aus_paketen, Some(3 + nummer));
        assert_eq!(wert.eigenschaftsprobe.is_empty(), nummer != 4);
    }
}

#[test]
fn ritualstartvergabe_prueft_zugang_aber_keine_spaeteren_erwerbsschwellen() {
    for allgemein in [false, true] {
        let mut paket = paket();
        let ritual = paket.kataloge.ritual.values_mut().next().unwrap();
        ritual.erwerb.voraussetzungen = vec![Ritualvoraussetzung {
            bedingung: Some(Bedingung::Vergleich {
                links: Wertausdruck::Eigenschaft {
                    eigenschaft: RegelEigenschaft::Mu,
                },
                operator: Vergleichsoperator::Mindestens,
                rechts: Wertausdruck::Ganzzahl { wert: 30 },
            }),
            regel: Ritualkurzregel {
                text: "Eine spätere Erwerbsschwelle.".to_owned(),
                quelle: ritual.quelle.clone(),
            },
        }];
        ritual.zugang.art = if allgemein {
            Ritualzugangsart::Allgemein
        } else {
            Ritualzugangsart::Traditionsgebunden
        };
        ritual.zugang.traditionen = vec![RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Tradition,
            id: KatalogId::neu("andere-tradition").unwrap(),
        }];
        let mut auswertung = Auswertung::neu(vollstaendiger_held(&paket));
        let mut vergabe = neutrales_ritualpaket();
        vergabe.verbilligte_rituale = std::mem::take(&mut vergabe.rituale);
        auswertung.uebernehme_ritualpaket(
            &KatalogId::neu("neutrale-profession").unwrap(),
            &vergabe,
            &paket,
        );
        assert_eq!(
            auswertung
                .held
                .pruefergebnisse
                .iter()
                .any(|e| e.code.as_str() == "PROFESSIONSDATEN_UNVOLLSTAENDIG"),
            !allgemein
        );
    }
}

#[test]
fn ritualwahl_wird_nur_bei_erfuellter_bedingung_verlangt() {
    let paket = paket();
    for aktiv in [false, true] {
        let mut vergabe = neutrales_ritualpaket();
        vergabe.bedingte_rituale.push(BedingteRitualvergabe {
            bedingungen: vec![Bedingung::Vergleich {
                links: Wertausdruck::Wahrheitswert { wert: aktiv },
                operator: Vergleichsoperator::Gleich,
                rechts: Wertausdruck::Wahrheitswert { wert: true },
            }],
            rituale: vec![ReferenzOderWahlgruppe::Wahl {
                gruppe: Wahlgruppe {
                    id: KatalogId::neu("ritualwahl").unwrap(),
                    minimum: 1,
                    maximum: 1,
                    verschieden: true,
                    optionen: vec![RegeldatenKatalogreferenz::Aufgeloest {
                        katalogart: Katalogart::Ritual,
                        id: KatalogId::neu("neutrales-ritual").unwrap(),
                    }],
                    wert_je_wahl: Wertausdruck::Ganzzahl { wert: 0 },
                    punktebudget: None,
                    maximum_pro_option: None,
                    ziel_muss_aktiv_sein: false,
                },
            }],
            verbilligte_rituale: Vec::new(),
            quelle: paket
                .kataloge
                .ritual
                .values()
                .next()
                .unwrap()
                .quelle
                .clone(),
        });
        let mut auswertung = Auswertung::neu(vollstaendiger_held(&paket));
        auswertung.uebernehme_ritualpaket(
            &KatalogId::neu("neutrale-profession").unwrap(),
            &vergabe,
            &paket,
        );
        assert_eq!(
            auswertung
                .held
                .pruefergebnisse
                .iter()
                .any(|e| e.code.as_str() == "PROFESSION_WAHL_UNVOLLSTAENDIG"),
            aktiv
        );
    }
}

#[test]
fn ritualpaket_vergibt_bei_fehlender_grundvoraussetzung_keine_kenntnis() {
    let paket = paket();
    let mut vergabe = neutrales_ritualpaket();
    vergabe.bedingungen.push(Bedingung::Vergleich {
        links: Wertausdruck::Ganzzahl { wert: 1 },
        operator: Vergleichsoperator::Gleich,
        rechts: Wertausdruck::Ganzzahl { wert: 2 },
    });
    let mut auswertung = Auswertung::neu(vollstaendiger_held(&paket));
    auswertung.uebernehme_ritualpaket(
        &KatalogId::neu("neutrale-profession").unwrap(),
        &vergabe,
        &paket,
    );
    assert!(!auswertung
        .held
        .talente
        .as_ref()
        .unwrap()
        .contains_key(&KatalogId::neu("neutrale-kenntnis").unwrap()));
    assert!(auswertung
        .held
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "PROFESSION_VORAUSSETZUNG_NICHT_ERFUELLT"));
}

#[test]
fn abgleich_entfernt_nur_nicht_mehr_aktive_bedingte_ritualwahlen() {
    for aktiv in [false, true] {
        let mut paket = paket();
        let mut held = vollstaendiger_held(&paket);
        let ursprung = KatalogId::neu("neutrale-profession").unwrap();
        let wahl_id = KatalogId::neu("bedingte-ritualwahl").unwrap();
        let mut vergabe = neutrales_ritualpaket();
        vergabe.bedingte_rituale = vec![BedingteRitualvergabe {
            bedingungen: vec![Bedingung::Vergleich {
                links: Wertausdruck::Wahrheitswert { wert: aktiv },
                operator: Vergleichsoperator::Gleich,
                rechts: Wertausdruck::Wahrheitswert { wert: true },
            }],
            rituale: vec![ReferenzOderWahlgruppe::Wahl {
                gruppe: Wahlgruppe {
                    id: wahl_id.clone(),
                    minimum: 1,
                    maximum: 1,
                    verschieden: true,
                    optionen: vec![RegeldatenKatalogreferenz::Aufgeloest {
                        katalogart: Katalogart::Ritual,
                        id: KatalogId::neu("neutrales-ritual").unwrap(),
                    }],
                    wert_je_wahl: Wertausdruck::Ganzzahl { wert: 0 },
                    punktebudget: None,
                    maximum_pro_option: None,
                    ziel_muss_aktiv_sein: false,
                },
            }],
            verbilligte_rituale: Vec::new(),
            quelle: paket
                .kataloge
                .ritual
                .values()
                .next()
                .unwrap()
                .quelle
                .clone(),
        }];
        paket
            .kataloge
            .profession
            .get_mut(&ursprung)
            .unwrap()
            .ritualpaket = Some(vergabe);
        held.auswahlen
            .as_mut()
            .unwrap()
            .paketwahlen
            .push(Paketwahl {
                ursprung: referenz(&paket, Katalogart::Profession, ursprung.as_str()),
                wahlgruppen_id: wahl_id,
                gewaehlt: vec![referenz(&paket, Katalogart::Ritual, "neutrales-ritual")],
                punkteverteilung: None,
            });
        let ergebnis =
            gleiche_heldenentwurf_nach_aenderung_ab(&held, &paket, Erstellungsschritt::Profession)
                .unwrap();
        assert_eq!(
            ergebnis.heldenentwurf.auswahlen.unwrap().paketwahlen.len(),
            usize::from(aktiv)
        );
    }
}

#[test]
fn beschreibende_sf_verbreitung_veraendert_keinen_unbeteiligten_helden() {
    let mut paket = paket();
    let sf = paket.kataloge.sonderfertigkeit.values_mut().next().unwrap();
    sf.verbreitung = Regelverbreitung::Speziell {
        regel: Ritualkurzregel {
            text: "Nur in einer benannten Gemeinschaft.".to_owned(),
            quelle: sf.quelle.clone(),
        },
    };
    assert!(verbreitung(&sf.verbreitung).is_none());
    let held = vollstaendiger_held(&paket);
    let ergebnis = werte_heldenentwurf_aus(&held, &paket).unwrap();
    assert!(!ergebnis
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "SF_VERBREITUNG_NICHT_NUMERISCH"));
}

fn neutrales_liturgiepaket() -> Liturgiepaket {
    let referenz = |katalogart, id| RegeldatenKatalogreferenz::Aufgeloest {
        katalogart,
        id: KatalogId::neu(id).unwrap(),
    };
    Liturgiepaket {
        weihe: referenz(Katalogart::Weihe, "neutrale-weihe"),
        moralkodex: referenz(Katalogart::Merkmal, "neutrales-merkmal"),
        kap_modifikation: None,
        liturgiekenntnis: Wertvergabe {
            referenz: referenz(Katalogart::Fertigkeit, "neutrale-liturgiekenntnis"),
            wert: Wertausdruck::Ganzzahl { wert: 1 },
        },
        mirakel: Vec::new(),
        liturgien: vec![ReferenzOderWahlgruppe::Referenz {
            referenz: referenz(Katalogart::Liturgie, "neutrale-liturgie"),
        }],
        verbilligte_liturgien: Vec::new(),
    }
}

#[test]
fn liturgiepaket_verwendet_zugang_statt_herkunft_und_ignoriert_spaetere_lernminima() {
    let mut paket = paket();
    let id = KatalogId::neu("neutrale-liturgie").unwrap();
    let liturgie = paket.kataloge.liturgie.get_mut(&id).unwrap();
    liturgie.herkunft = vec![Liturgiekultzuordnung {
        ziel: Liturgiekultziel::Gruppe {
            gruppe: Kultgruppe::Hranga,
        },
        einschraenkungen: Vec::new(),
        quelle: liturgie.quelle.clone(),
    }];
    liturgie.erwerb.voraussetzungen = vec![Liturgiekurzregel {
        text: "Beim späteren Erwerb mindestens Kenntniswert zwanzig.".to_owned(),
        quelle: liturgie.quelle.clone(),
    }];
    let mut auswertung = Auswertung::neu(vollstaendiger_held(&paket));
    auswertung.uebernehme_liturgiepaket(&id, &neutrales_liturgiepaket(), &paket);
    assert!(!auswertung
        .held
        .pruefergebnisse
        .iter()
        .any(|ergebnis| { ergebnis.code.as_str() == "PROFESSIONSDATEN_UNVOLLSTAENDIG" }));
}

#[test]
fn spezielles_liturgiepaket_prueft_explizite_kulte_und_kultgruppen() {
    for (gruppe, erlaubt) in [
        (Kultgruppe::Zwoelfgoetter, true),
        (Kultgruppe::Hranga, false),
    ] {
        let mut paket = paket();
        let id = KatalogId::neu("neutrale-liturgie").unwrap();
        let liturgie = paket.kataloge.liturgie.get_mut(&id).unwrap();
        liturgie.zugang.art = Liturgiezugangsart::Speziell;
        liturgie.zugang.kulte = vec![Liturgiekultzuordnung {
            ziel: Liturgiekultziel::Gruppe { gruppe },
            einschraenkungen: Vec::new(),
            quelle: liturgie.quelle.clone(),
        }];
        let mut auswertung = Auswertung::neu(vollstaendiger_held(&paket));
        auswertung.uebernehme_liturgiepaket(&id, &neutrales_liturgiepaket(), &paket);
        let abgelehnt = auswertung
            .held
            .pruefergebnisse
            .iter()
            .any(|ergebnis| ergebnis.code.as_str() == "PROFESSIONSDATEN_UNVOLLSTAENDIG");
        assert_eq!(abgelehnt, !erlaubt);
    }
}

#[test]
fn liturgiepaket_prueft_auch_fehlende_verbilligte_und_gewaehlte_liturgien() {
    for (wahl, vorhanden, erlaubt) in [
        (false, false, false),
        (false, true, false),
        (true, true, false),
        (true, true, true),
    ] {
        let mut paket = paket();
        let id = KatalogId::neu("neutrale-liturgie").unwrap();
        let ursprung = KatalogId::neu("neutrale-profession").unwrap();
        let mut held = vollstaendiger_held(&paket);
        let mut vergabe = neutrales_liturgiepaket();
        let liturgie = paket.kataloge.liturgie.get_mut(&id).unwrap();
        liturgie.zugang.art = Liturgiezugangsart::Speziell;
        liturgie.zugang.kulte[0].ziel = Liturgiekultziel::Gruppe {
            gruppe: if erlaubt {
                Kultgruppe::Zwoelfgoetter
            } else {
                Kultgruppe::Hranga
            },
        };
        if wahl {
            let gruppe = Wahlgruppe {
                id: KatalogId::neu("neutrale-liturgiewahl").unwrap(),
                minimum: 1,
                maximum: 1,
                verschieden: true,
                optionen: vec![RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Liturgie,
                    id: id.clone(),
                }],
                wert_je_wahl: Wertausdruck::Ganzzahl { wert: 0 },
                punktebudget: None,
                maximum_pro_option: None,
                ziel_muss_aktiv_sein: false,
            };
            held.auswahlen
                .as_mut()
                .unwrap()
                .paketwahlen
                .push(Paketwahl {
                    ursprung: referenz(&paket, Katalogart::Profession, ursprung.as_str()),
                    wahlgruppen_id: gruppe.id.clone(),
                    gewaehlt: vec![referenz(&paket, Katalogart::Liturgie, id.as_str())],
                    punkteverteilung: None,
                });
            vergabe.liturgien = vec![ReferenzOderWahlgruppe::Wahl { gruppe }];
        } else {
            vergabe.verbilligte_liturgien = std::mem::take(&mut vergabe.liturgien);
        }
        if !vorhanden {
            paket.kataloge.liturgie.remove(&id);
        }
        let mut auswertung = Auswertung::neu(held);
        auswertung.uebernehme_liturgiepaket(&ursprung, &vergabe, &paket);
        let abgelehnt = auswertung
            .held
            .pruefergebnisse
            .iter()
            .any(|ergebnis| ergebnis.code.as_str() == "PROFESSIONSDATEN_UNVOLLSTAENDIG");
        assert_eq!(abgelehnt, !erlaubt);
    }
}

#[test]
fn liturgiepaket_meldet_fehlende_pflichtwahl_und_falsche_kenntnis() {
    let paket = paket();
    let mut vergabe = neutrales_liturgiepaket();
    vergabe.liturgiekenntnis.referenz = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Fertigkeit,
        id: KatalogId::neu("neutrales-talent").unwrap(),
    };
    vergabe.liturgien = vec![ReferenzOderWahlgruppe::Wahl {
        gruppe: Wahlgruppe {
            id: KatalogId::neu("neutrale-liturgiewahl").unwrap(),
            minimum: 1,
            maximum: 1,
            verschieden: true,
            optionen: vec![RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Liturgie,
                id: KatalogId::neu("neutrale-liturgie").unwrap(),
            }],
            wert_je_wahl: Wertausdruck::Ganzzahl { wert: 0 },
            punktebudget: None,
            maximum_pro_option: None,
            ziel_muss_aktiv_sein: false,
        },
    }];
    let mut auswertung = Auswertung::neu(vollstaendiger_held(&paket));
    auswertung.uebernehme_liturgiepaket(
        &KatalogId::neu("neutrale-profession").unwrap(),
        &vergabe,
        &paket,
    );
    assert!(auswertung
        .held
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "PROFESSION_WAHL_UNVOLLSTAENDIG"));
    assert!(auswertung
        .held
        .pruefergebnisse
        .iter()
        .any(|e| e.pfad.as_str() == "/auswahlen/profession/liturgiepaket/liturgiekenntnis"));
}

fn paket_mit_alternativen() -> Regelpaket {
    let mut paket = paket();
    let alternative_rasse = KatalogId::neu("alternative-rasse").unwrap();
    let alternative_kultur = KatalogId::neu("alternative-kultur").unwrap();
    let alternative_profession = KatalogId::neu("alternative-profession").unwrap();

    let mut rasse = paket
        .kataloge
        .rasse
        .get(&KatalogId::neu("neutrale-rasse").unwrap())
        .unwrap()
        .clone();
    rasse.id = alternative_rasse.clone();
    rasse.anzeig_name = "Alternative Rasse".to_owned();
    rasse.uebliche_kulturen = vec![BedingteReferenz {
        referenz: RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Kultur,
            id: alternative_kultur.clone(),
        },
        bedingung: None,
    }];
    paket
        .kataloge
        .rasse
        .insert(alternative_rasse.clone(), rasse);

    let mut kultur = paket
        .kataloge
        .kultur
        .get(&KatalogId::neu("neutrale-kultur").unwrap())
        .unwrap()
        .clone();
    kultur.id = alternative_kultur.clone();
    kultur.anzeig_name = "Alternative Kultur".to_owned();
    kultur.professionzugaenge[0].referenz = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Profession,
        id: alternative_profession.clone(),
    };
    paket
        .kataloge
        .kultur
        .insert(alternative_kultur.clone(), kultur);

    let mut profession = paket
        .kataloge
        .profession
        .get(&KatalogId::neu("neutrale-profession").unwrap())
        .unwrap()
        .clone();
    profession.id = alternative_profession.clone();
    profession.anzeig_name = "Alternative Profession".to_owned();
    paket
        .kataloge
        .profession
        .insert(alternative_profession.clone(), profession);

    for (art, id, vorlage, name) in [
        (
            Katalogart::Rasse,
            alternative_rasse,
            KatalogId::neu("neutrale-rasse").unwrap(),
            "Alternative Rasse",
        ),
        (
            Katalogart::Kultur,
            alternative_kultur,
            KatalogId::neu("neutrale-kultur").unwrap(),
            "Alternative Kultur",
        ),
        (
            Katalogart::Profession,
            alternative_profession,
            KatalogId::neu("neutrale-profession").unwrap(),
            "Alternative Profession",
        ),
    ] {
        let mut index = indexeintrag(&paket, art, &vorlage).unwrap().clone();
        index.anzeig_name = name.to_owned();
        match art {
            Katalogart::Rasse => {
                paket.referenzindex.rasse.insert(id, index);
            }
            Katalogart::Kultur => {
                paket.referenzindex.kultur.insert(id, index);
            }
            Katalogart::Profession => {
                paket.referenzindex.profession.insert(id, index);
            }
            _ => unreachable!(),
        }
    }
    paket.manifest.eintragsanzahlen.rasse = paket.kataloge.rasse.len() as u32;
    paket.manifest.eintragsanzahlen.kultur = paket.kataloge.kultur.len() as u32;
    paket.manifest.eintragsanzahlen.profession = paket.kataloge.profession.len() as u32;
    paket
}

fn profil() -> Regelprofil {
    Regelprofil {
        id: RegelprofilId::neu("standard").unwrap(),
        standardregeln_aktiv: true,
        optionale_regeln: BTreeSet::new(),
        spielleiterentscheidungen: BTreeSet::new(),
    }
}

fn referenz(paket: &Regelpaket, art: Katalogart, id: &str) -> Katalogreferenz {
    let id = KatalogId::neu(id).unwrap();
    let index = indexeintrag(paket, art, &id).unwrap();
    Katalogreferenz::Aufgeloest {
        katalogart: art,
        id,
        anzeig_name: index.anzeig_name.clone(),
        katalogversion: index.katalogversion.clone(),
        quelle: index.quelle.clone(),
    }
}

fn wert(wert: f64) -> Wertzustand {
    let wert = Fachzahl::neu(wert).unwrap();
    Wertzustand {
        basiswert: wert,
        modifikatoren: Vec::new(),
        endwert: wert,
    }
}

fn ausstehendes_alter() -> Katalogreferenz {
    Katalogreferenz::Ausstehend {
        katalogart: Katalogart::Altersgrundgruppe,
        erwartete_id: Some(KatalogId::neu("neutrale-altersgruppe").unwrap()),
        anzeig_name: "Neutrale Altersgruppe".to_owned(),
        grund: AusstehenderReferenzgrund::KatalogtypNochNichtFormalisiert,
        detail: Some("Altersgrundgruppen sind noch nicht formalisiert".to_owned()),
        quelle: None,
    }
}

fn vollstaendiger_held(paket: &Regelpaket) -> Heldenentwurf {
    let mut held = Heldenentwurf::neu(paket.manifest.regelversion.clone(), profil());
    held.geschlecht = Some(Geschlecht::Divers);
    held.aussehen = Some(Aussehenszustand {
        wuerfe: vec![Aussehenswurf {
            tabelle_id: KatalogId::neu("groesse").unwrap(),
            ergebnisse: vec![4],
        }],
        tabellenwerte: BTreeMap::from([(
            KatalogId::neu("alt").unwrap(),
            "darf nicht erhalten bleiben".to_owned(),
        )]),
        groesse_cm: Some(999),
        gewicht_stein: Some(Fachzahl::neu(999.0).unwrap()),
    });
    held.konzept = Some(Konzept {
        rolle: "Neutraler Referenzheld".to_owned(),
        notizen: None,
    });
    held.auswahlen = Some(Auswahlen {
        rasse: Some(referenz(paket, Katalogart::Rasse, "neutrale-rasse")),
        rassenvarianten: Vec::new(),
        kultur: Some(referenz(paket, Katalogart::Kultur, "neutrale-kultur")),
        kulturvarianten: Vec::new(),
        profession: Some(referenz(
            paket,
            Katalogart::Profession,
            "neutrale-profession",
        )),
        professionsvarianten: Vec::new(),
        weitere_professionen: Vec::new(),
        paketwahlen: Vec::new(),
    });
    held.eigenschaften = Some(BTreeMap::from([
        (Eigenschaft::Mut, wert(12.0)),
        (Eigenschaft::Klugheit, wert(13.0)),
        (Eigenschaft::Intuition, wert(12.0)),
        (Eigenschaft::Charisma, wert(11.0)),
        (Eigenschaft::Fingerfertigkeit, wert(14.0)),
        (Eigenschaft::Gewandtheit, wert(12.0)),
        (Eigenschaft::Konstitution, wert(13.0)),
        (Eigenschaft::Koerperkraft, wert(13.0)),
    ]));
    held.sozialstatus = Some(Sozialstatus {
        profession_minimum: 0,
        kultur_maximum: None,
        profession_maximum: 10,
        effektives_maximum: 10,
        gewaehlt: 0,
        gp_kosten: 999,
    });
    held.vorteile = Some(Vec::new());
    held.nachteile = Some(Vec::new());
    held.ap_konto = Some(Punktekonto {
        waehrung: Waehrung::Ap,
        startwert: 999,
        buchungen: Vec::new(),
        saldo: -999,
    });
    held.talente = Some(BTreeMap::new());
    held.alter = Some(Alterszustand {
        grundgruppe: ausstehendes_alter(),
        minimum: Fachzahl::neu(16.0).unwrap(),
        maximum: Fachzahl::neu(18.0).unwrap(),
        zufallsformel: Formeltext::neu("15+W3").unwrap(),
        wahl: Alterswahl::Frei {
            alter: Fachzahl::neu(17.0).unwrap(),
        },
        modifikatoren: Vec::new(),
        endalter: Fachzahl::neu(999.0).unwrap(),
    });
    let null = wert(0.0);
    held.abgeleitete_werte = Some(AbgeleiteteWerte {
        lebensenergie: null.clone(),
        ausdauer: null.clone(),
        wundschwelle: null.clone(),
        astralenergie: None,
        karmaenergie: None,
        at_basis: null.clone(),
        pa_basis: null.clone(),
        fk_basis: null.clone(),
        ini_basis: null.clone(),
        magieresistenz: null.clone(),
        geschwindigkeit: null,
    });
    held.kampfwerte = Some(Vec::new());
    held.ausruestung = Some(Ausruestung {
        professionspaket: Vec::new(),
        startkapital_silbertaler: 999,
        zusatzbudget_silbertaler: 0,
        kauefe: Vec::new(),
        restgeld_silbertaler: Fachzahl::neu(-999.0).unwrap(),
        besonderer_besitz: Vec::new(),
    });
    held.biografie = Some(Biografie {
        name: "Alrik Neutral".to_owned(),
        aussehen: None,
        hintergrund: None,
        motivation: None,
        zwanzig_fragen: BTreeMap::new(),
    });
    held
}

#[test]
fn lehnt_systemische_regelversions_und_paketfehler_ab() {
    let paket = paket();
    let mut held = vollstaendiger_held(&paket);
    held.regelversion = Regelversion::neu("dsa-4.1-anders").unwrap();
    assert!(matches!(
        werte_heldenentwurf_aus(&held, &paket),
        Err(Regelenginefehler::RegelversionWiderspruch { .. })
    ));

    let mut inkonsistent = paket;
    inkonsistent.manifest.eintragsanzahlen.rasse = 2;
    assert!(matches!(
        werte_heldenentwurf_aus(&vollstaendiger_held(&inkonsistent), &inkonsistent),
        Err(Regelenginefehler::Paketinkonsistent { .. })
    ));
}

#[test]
fn auswertung_ist_rein_kanonisch_und_bytegleich() {
    let paket = paket();
    let held = vollstaendiger_held(&paket);
    let original = held.clone();
    let erste = werte_heldenentwurf_aus(&held, &paket).unwrap();
    let zweite = werte_heldenentwurf_aus(&held, &paket).unwrap();
    let erneut_aus_kanonischem_ergebnis = werte_heldenentwurf_aus(&erste, &paket).unwrap();

    assert_eq!(held, original);
    assert_eq!(erste, zweite);
    assert_eq!(erste, erneut_aus_kanonischem_ergebnis);
    assert_eq!(
        serde_json::to_vec(&erste).unwrap(),
        serde_json::to_vec(&zweite).unwrap()
    );
    assert_eq!(erste.ap_konto.as_ref().unwrap().startwert, 500);
    assert_ne!(
        erste
            .abgeleitete_werte
            .as_ref()
            .unwrap()
            .lebensenergie
            .endwert
            .wert(),
        0.0
    );
    assert_eq!(erste.alter.as_ref().unwrap().endalter.wert(), 17.0);
    assert_eq!(erste.aussehen.as_ref().unwrap().groesse_cm, Some(164));
    assert_eq!(
        erste
            .aussehen
            .as_ref()
            .unwrap()
            .gewicht_stein
            .as_ref()
            .unwrap()
            .wert(),
        64.0
    );
    assert!(erste.aussehen.as_ref().unwrap().tabellenwerte.is_empty());
    assert_eq!(
        erste
            .ausruestung
            .as_ref()
            .unwrap()
            .restgeld_silbertaler
            .wert(),
        0.0
    );
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(0x4845_4c44_454e_0002),
        ..ProptestConfig::default()
    })]

    #[test]
    fn invariante_konten_eigenschaften_und_kanonische_auswertung(
        basiswerte in prop::array::uniform8(8_i32..15),
        sozialstatus in 0_i32..=10,
    ) {
        let paket = paket();
        let mut held = vollstaendiger_held(&paket);
        let eigenschaften = [
            Eigenschaft::Mut,
            Eigenschaft::Klugheit,
            Eigenschaft::Intuition,
            Eigenschaft::Charisma,
            Eigenschaft::Fingerfertigkeit,
            Eigenschaft::Gewandtheit,
            Eigenschaft::Konstitution,
            Eigenschaft::Koerperkraft,
        ];
        held.eigenschaften = Some(
            eigenschaften
                .iter()
                .zip(basiswerte)
                .map(|(eigenschaft, basiswert)| (*eigenschaft, wert(f64::from(basiswert))))
                .collect(),
        );
        held.sozialstatus.as_mut().unwrap().gewaehlt = sozialstatus;
        let original = held.clone();

        let erste = werte_heldenentwurf_aus(&held, &paket).unwrap();
        let zweite = werte_heldenentwurf_aus(&held, &paket).unwrap();
        let erneut = werte_heldenentwurf_aus(&erste, &paket).unwrap();

        prop_assert_eq!(&held, &original);
        prop_assert_eq!(&erste, &zweite);
        prop_assert_eq!(&erste, &erneut);
        prop_assert_eq!(
            serde_json::to_vec(&erste).unwrap(),
            serde_json::to_vec(&zweite).unwrap(),
        );

        let gp_summe: i32 = erste.gp_konto.buchungen.iter().map(|buchung| buchung.betrag).sum();
        prop_assert_eq!(erste.gp_konto.saldo, erste.gp_konto.startwert + gp_summe);
        if let Some(ap) = &erste.ap_konto {
            let ap_summe: i32 = ap.buchungen.iter().map(|buchung| buchung.betrag).sum();
            prop_assert_eq!(ap.saldo, ap.startwert + ap_summe);
        }

        for zustand in erste.eigenschaften.as_ref().unwrap().values() {
            let erwarteter_endwert = zustand.basiswert.wert()
                + zustand
                    .modifikatoren
                    .iter()
                    .map(|beitrag| beitrag.wert.wert())
                    .sum::<f64>();
            prop_assert_eq!(zustand.endwert.wert(), erwarteter_endwert);
        }

        let mut umgekehrt = original;
        umgekehrt.eigenschaften = Some(
            eigenschaften
                .iter()
                .rev()
                .zip(basiswerte.into_iter().rev())
                .map(|(eigenschaft, basiswert)| (*eigenschaft, wert(f64::from(basiswert))))
                .collect(),
        );
        prop_assert_eq!(
            werte_heldenentwurf_aus(&umgekehrt, &paket).unwrap(),
            erste,
        );
    }
}

#[test]
fn fehlende_katalogfamilie_bleibt_lesbar_und_blockiert_abschluss() {
    let paket = paket();
    let ergebnis = werte_heldenentwurf_aus(&vollstaendiger_held(&paket), &paket).unwrap();

    assert_eq!(ergebnis.status, Heldenstatus::Pruefbar);
    assert!(ergebnis
        .pruefergebnisse
        .iter()
        .any(|wert| wert.code.as_str() == "REFERENZ_AUSSTEHEND"));
    assert!(ergebnis
        .pruefergebnisse
        .windows(2)
        .all(|paar| paar[0].pfad.as_str() <= paar[1].pfad.as_str()));
}

#[test]
fn akzeptierte_sl_entscheidung_schliesst_nur_passende_freigabe() {
    let paket = paket();
    let mut held = vollstaendiger_held(&paket);
    let entscheidungs_id = EntscheidungsId::neu("sl-001").unwrap();
    held.regelprofil
        .spielleiterentscheidungen
        .insert(entscheidungs_id.clone());
    held.entscheidungen.push(Entscheidung {
        id: entscheidungs_id,
        regel_id: RegelId::neu(KULTUR_REGEL).unwrap(),
        entscheidung: Entscheidungswert::Akzeptiert,
        begruendung: "Neutrale Ausnahme".to_owned(),
        entschieden_von: "SL".to_owned(),
        zeitpunkt: Zeitstempel::neu("2026-08-25T12:00:00Z").unwrap(),
    });
    held.pruefergebnisse = vec![Pruefergebnis {
        regel_id: RegelId::neu(KULTUR_REGEL).unwrap(),
        code: Pruefcode::neu("SL_TEST").unwrap(),
        schweregrad: Pruefschweregrad::FreigabeErforderlich,
        pfad: Pruefpfad::neu("/auswahlen/kultur").unwrap(),
        meldung: "Freigabe erforderlich.".to_owned(),
        quelle: quelle_fuer(KULTUR_REGEL),
    }];
    let mut auswertung = Auswertung::neu(held);
    auswertung.leite_status_ab();

    assert_eq!(auswertung.held.status, Heldenstatus::Freigegeben);
    assert_eq!(
        auswertung.held.pruefergebnisse[0].schweregrad,
        Pruefschweregrad::Hinweis
    );
}

#[test]
fn ap_zweckbindung_wird_gegen_ausgabenkategorie_geprueft() {
    let paket = paket();
    let held = vollstaendiger_held(&paket);
    let quelle = quelle_fuer(AP_REGEL);
    let bindung = ApZweckbindung::neu(
        BTreeSet::from([ApAusgabenkategorie::Talent]),
        BTreeSet::new(),
    )
    .unwrap();
    let mut auswertung = Auswertung::neu(held);
    auswertung.ap_buchungen = vec![
        neue_buchung(
            AP_REGEL,
            "zweckbindung",
            100,
            "gutschrift",
            &quelle,
            Some(bindung),
            0,
        ),
        neue_buchung(
            AP_REGEL,
            "neutrale-sonderfertigkeit",
            -100,
            "sonderfertigkeit",
            &quelle,
            None,
            1,
        ),
    ];

    auswertung.pruefe_ap_zweckbindungen(0);

    assert!(auswertung
        .held
        .pruefergebnisse
        .iter()
        .any(|wert| wert.code.as_str() == "AP_ZWECKBINDUNG_VERLETZT"));
}

#[test]
fn besonderer_besitz_als_bargeld_bleibt_sichtbar_und_wird_abgelehnt() {
    let paket = paket();
    let mut held = vollstaendiger_held(&paket);
    held.ausruestung
        .as_mut()
        .unwrap()
        .besonderer_besitz
        .push(BesondererBesitz::Bargeld {
            betrag_silbertaler: Fachzahl::neu(100.0).unwrap(),
        });

    let ergebnis = werte_heldenentwurf_aus(&held, &paket).unwrap();
    assert!(ergebnis.pruefergebnisse.iter().any(|wert| {
        wert.code.as_str() == "BESONDERER_BESITZ_ALS_GELD"
            && wert.pfad.as_str() == "/ausruestung/besonderer_besitz"
    }));
    assert!(matches!(
        ergebnis.ausruestung.unwrap().besonderer_besitz.last(),
        Some(BesondererBesitz::Bargeld { .. })
    ));
}

#[test]
fn abgleich_bewahrt_weiterhin_gueltige_folgeeingaben() {
    let paket = paket();
    let held = vollstaendiger_held(&paket);
    let original = held.clone();

    let ergebnis =
        gleiche_heldenentwurf_nach_aenderung_ab(&held, &paket, Erstellungsschritt::Rasse).unwrap();

    assert_eq!(held, original);
    assert!(ergebnis.verworfene_folgeentscheidungen.is_empty());
    assert_eq!(
        ergebnis.heldenentwurf.auswahlen.as_ref().unwrap().kultur,
        held.auswahlen.as_ref().unwrap().kultur
    );
    assert_eq!(
        ergebnis
            .heldenentwurf
            .auswahlen
            .as_ref()
            .unwrap()
            .profession,
        held.auswahlen.as_ref().unwrap().profession
    );
}

#[test]
fn rassenwechsel_bereinigt_varianten_kultur_und_profession_kaskadierend() {
    let paket = paket_mit_alternativen();
    let mut held = vollstaendiger_held(&paket);
    let auswahlen = held.auswahlen.as_mut().unwrap();
    auswahlen.rasse = Some(referenz(&paket, Katalogart::Rasse, "alternative-rasse"));
    auswahlen.rassenvarianten = vec![referenz(
        &paket,
        Katalogart::Rassenvariante,
        "neutrale-rassenvariante",
    )];
    auswahlen.kulturvarianten = vec![referenz(
        &paket,
        Katalogart::Kulturvariante,
        "neutrale-kulturvariante",
    )];
    auswahlen.professionsvarianten = vec![referenz(
        &paket,
        Katalogart::Professionsvariante,
        "neutrale-professionsvariante",
    )];

    let erstes =
        gleiche_heldenentwurf_nach_aenderung_ab(&held, &paket, Erstellungsschritt::Rasse).unwrap();
    let auswahlen = erstes.heldenentwurf.auswahlen.as_ref().unwrap();
    assert!(auswahlen.rassenvarianten.is_empty());
    assert!(auswahlen.kultur.is_none());
    assert!(auswahlen.kulturvarianten.is_empty());
    assert!(auswahlen.profession.is_none());
    assert!(auswahlen.professionsvarianten.is_empty());
    assert_eq!(erstes.verworfene_folgeentscheidungen.len(), 5);
    assert!(erstes.heldenentwurf.pruefergebnisse.iter().any(|wert| {
        wert.code.as_str() == "FOLGEENTSCHEIDUNG_VERWORFEN"
            && wert.schweregrad == Pruefschweregrad::Hinweis
    }));

    let zweites =
        gleiche_heldenentwurf_nach_aenderung_ab(&held, &paket, Erstellungsschritt::Rasse).unwrap();
    assert_eq!(
        serde_json::to_vec(&erstes).unwrap(),
        serde_json::to_vec(&zweites).unwrap()
    );
    let stabil = gleiche_heldenentwurf_nach_aenderung_ab(
        &erstes.heldenentwurf,
        &paket,
        Erstellungsschritt::Rasse,
    )
    .unwrap();
    assert!(stabil.verworfene_folgeentscheidungen.is_empty());
}

#[test]
fn direkt_geaenderte_inkompatible_kultur_bleibt_als_fehler_lesbar() {
    let paket = paket_mit_alternativen();
    let mut held = vollstaendiger_held(&paket);
    held.auswahlen.as_mut().unwrap().kultur =
        Some(referenz(&paket, Katalogart::Kultur, "alternative-kultur"));

    let ergebnis =
        gleiche_heldenentwurf_nach_aenderung_ab(&held, &paket, Erstellungsschritt::Kultur).unwrap();

    assert_eq!(
        heldenreferenz_id(
            ergebnis
                .heldenentwurf
                .auswahlen
                .as_ref()
                .unwrap()
                .kultur
                .as_ref()
                .unwrap()
        )
        .unwrap()
        .as_str(),
        "alternative-kultur"
    );
    assert!(ergebnis
        .verworfene_folgeentscheidungen
        .iter()
        .all(|wert| wert.urspruenglicher_pfad.as_str() != "/auswahlen/kultur"));
    assert!(ergebnis.heldenentwurf.pruefergebnisse.iter().any(|wert| {
        wert.code.as_str() == "KULTUR_NICHT_MIT_RASSE_KOMPATIBEL"
            && wert.pfad.as_str() == "/auswahlen/kultur"
    }));
}

#[test]
fn paketwahloption_und_punkteverteilung_werden_gemeinsam_bereinigt() {
    let mut paket = paket();
    let kultur_id = KatalogId::neu("neutrale-kultur").unwrap();
    let talent_id = KatalogId::neu("neutrales-talent").unwrap();
    paket
        .kataloge
        .kultur
        .get_mut(&kultur_id)
        .unwrap()
        .talentwerte
        .push(WertOderWahlgruppe::Wahl {
            gruppe: Wahlgruppe {
                id: KatalogId::neu("neutrale-wahl").unwrap(),
                minimum: 1,
                maximum: 1,
                verschieden: true,
                optionen: vec![RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Fertigkeit,
                    id: talent_id.clone(),
                }],
                wert_je_wahl: Wertausdruck::Ganzzahl { wert: 1 },
                punktebudget: Some(1),
                maximum_pro_option: Some(1),
                ziel_muss_aktiv_sein: false,
            },
        });
    let mut held = vollstaendiger_held(&paket);
    let unzulaessig = referenz(&paket, Katalogart::Ausruestung, "neutrales-werkzeug");
    held.auswahlen.as_mut().unwrap().paketwahlen = vec![Paketwahl {
        ursprung: referenz(&paket, Katalogart::Kultur, "neutrale-kultur"),
        wahlgruppen_id: KatalogId::neu("neutrale-wahl").unwrap(),
        gewaehlt: vec![
            referenz(&paket, Katalogart::Fertigkeit, "neutrales-talent"),
            unzulaessig,
        ],
        punkteverteilung: Some(BTreeMap::from([
            (talent_id.clone(), 1),
            (KatalogId::neu("neutrales-werkzeug").unwrap(), 1),
        ])),
    }];

    let ergebnis =
        gleiche_heldenentwurf_nach_aenderung_ab(&held, &paket, Erstellungsschritt::Rasse).unwrap();
    let wahl = &ergebnis
        .heldenentwurf
        .auswahlen
        .as_ref()
        .unwrap()
        .paketwahlen[0];
    assert_eq!(wahl.gewaehlt.len(), 1);
    assert_eq!(
        wahl.punkteverteilung.as_ref().unwrap(),
        &BTreeMap::from([(talent_id, 1)])
    );
    assert!(ergebnis
        .verworfene_folgeentscheidungen
        .iter()
        .any(|wert| wert.art == Folgeentscheidungsart::Paketwahloption));
}

#[test]
fn verwaiste_folgewerte_und_sl_entscheidung_werden_sichtbar_entfernt() {
    let paket = paket();
    let mut held = vollstaendiger_held(&paket);
    held.aussehen.as_mut().unwrap().wuerfe.push(Aussehenswurf {
        tabelle_id: KatalogId::neu("verwaiste-tabelle").unwrap(),
        ergebnisse: vec![1],
    });
    held.kampfwerte = Some(vec![Kampfwert {
        talent: referenz(&paket, Katalogart::Ausruestung, "neutrales-werkzeug"),
        modus: Kampfmodus::Nahkampf,
        talentwert: 1,
        at_anteil: Some(1),
        pa_anteil: Some(0),
        attacke: None,
        parade: None,
        fernkampf: None,
    }]);
    let entscheidungs_id = EntscheidungsId::neu("verwaist-001").unwrap();
    held.regelprofil
        .spielleiterentscheidungen
        .insert(entscheidungs_id.clone());
    held.entscheidungen.push(Entscheidung {
        id: entscheidungs_id,
        regel_id: RegelId::neu(KULTUR_REGEL).unwrap(),
        entscheidung: Entscheidungswert::Akzeptiert,
        begruendung: "Nicht mehr erforderlich".to_owned(),
        entschieden_von: "SL".to_owned(),
        zeitpunkt: Zeitstempel::neu("2026-08-26T12:00:00Z").unwrap(),
    });

    let ergebnis =
        gleiche_heldenentwurf_nach_aenderung_ab(&held, &paket, Erstellungsschritt::Rasse).unwrap();

    assert_eq!(ergebnis.heldenentwurf.aussehen.unwrap().wuerfe.len(), 1);
    assert!(ergebnis.heldenentwurf.kampfwerte.unwrap().is_empty());
    assert!(ergebnis.heldenentwurf.entscheidungen.is_empty());
    assert!(ergebnis
        .heldenentwurf
        .regelprofil
        .spielleiterentscheidungen
        .is_empty());
    assert!(ergebnis
        .verworfene_folgeentscheidungen
        .iter()
        .any(|wert| wert.art == Folgeentscheidungsart::Spielleiterentscheidung));
}

#[test]
fn weitere_profession_und_falsche_sf_variante_verlieren_ihren_ursprung() {
    let paket = paket();
    let mut held = vollstaendiger_held(&paket);
    held.auswahlen
        .as_mut()
        .unwrap()
        .weitere_professionen
        .push(Professionsauswahl {
            profession: referenz(&paket, Katalogart::Profession, "neutrale-profession"),
            varianten: Vec::new(),
            grund: WeitereProfessionsgrund::Veteran,
        });
    held.sonderfertigkeiten.push(Sonderfertigkeitszustand {
        katalog: referenz(
            &paket,
            Katalogart::Sonderfertigkeit,
            "neutrale-sonderfertigkeit",
        ),
        instanz_id: InstanzId::neu("gekauft:neutrale-sonderfertigkeit").unwrap(),
        variante: Some(referenz(
            &paket,
            Katalogart::Ausruestung,
            "neutrales-werkzeug",
        )),
        herkunft: Sonderfertigkeitsherkunft::Gekauft,
        zahlungswaehrung: Zahlungswaehrung::Ap,
        listenpreis_ap: None,
        rabattquellen: Vec::new(),
        effektive_ap_kosten: 0,
        effektive_gp_kosten: None,
        verbreitung: Verbreitung::Variantenabhaengig,
        voraussetzungen_erfuellt: false,
        erworben: true,
        einsetzbar: false,
    });

    let ergebnis = gleiche_heldenentwurf_nach_aenderung_ab(
        &held,
        &paket,
        Erstellungsschritt::VorNachteileUndSonderfertigkeiten,
    )
    .unwrap();

    assert!(ergebnis
        .heldenentwurf
        .auswahlen
        .as_ref()
        .unwrap()
        .weitere_professionen
        .is_empty());
    assert!(ergebnis
        .heldenentwurf
        .sonderfertigkeiten
        .iter()
        .filter(|wert| wert.herkunft == Sonderfertigkeitsherkunft::Gekauft)
        .all(|wert| wert.variante.is_none()));
    assert!(ergebnis
        .verworfene_folgeentscheidungen
        .iter()
        .any(|wert| wert.art == Folgeentscheidungsart::WeitereProfession));
    assert!(ergebnis
        .verworfene_folgeentscheidungen
        .iter()
        .any(|wert| wert.art == Folgeentscheidungsart::Sonderfertigkeitsvariante));
}
