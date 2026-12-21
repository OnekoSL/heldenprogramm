use super::*;

#[path = "katalog_gestalten_tests.rs"]
mod gestalten;

#[path = "katalog_lehrzauber_tests.rs"]
mod lehrzauber;

fn testfall() -> (Regelpaket, Heldenentwurf) {
    let mut paket: Regelpaket = serde_json::from_slice(include_bytes!(
        "../../rule-engine/tests/fixtures/neutral.rulepack.json"
    ))
    .unwrap();
    paket.manifest.schema_version = Schemaversion::V30;
    let variante = katalog_id("neutrale-rassenvariante");
    paket
        .referenzindex
        .rassenvariante
        .get_mut(&variante)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V30);
    paket
        .kataloge
        .rassenvariante
        .get_mut(&variante)
        .unwrap()
        .auswaehlbar_als_eintrag = true;
    let held = Heldenentwurf::neu(
        paket.manifest.regelversion.clone(),
        Regelprofil {
            id: RegelprofilId::neu("standard").unwrap(),
            standardregeln_aktiv: true,
            optionale_regeln: Default::default(),
            spielleiterentscheidungen: Default::default(),
        },
    );
    (paket, held)
}

fn variante_waehlen(paket: &Regelpaket, held: &Heldenentwurf) -> Heldenentwurf {
    let mut auswahl = aktueller_entwurf(held, paket, WizardPaketbereich::Rasse);
    auswahl.eintrag = Some(schluessel(
        Katalogart::Rassenvariante,
        &katalog_id("neutrale-rassenvariante"),
    ));
    wende_wizardaenderung_an(held, paket, WizardAenderungDto::Paketauswahl { auswahl })
        .unwrap()
        .heldenentwurf
}

fn schulfall() -> (Regelpaket, Heldenentwurf, Ausbildungszeit) {
    let (mut p, mut h) = testfall();
    p.manifest.schema_version = Schemaversion::V37;
    p.kataloge
        .rasse
        .get_mut(&katalog_id("neutrale-rasse"))
        .unwrap()
        .altersgrundgruppe = Some(RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Altersgrundgruppe,
        id: katalog_id("neutrale-altersgrundgruppe"),
    });
    h.auswahlen = Some(Auswahlen {
        rasse: Some(referenz(&p, Katalogart::Rasse, "neutrale-rasse").unwrap()),
        ..Default::default()
    });
    let profil = katalog_id("neutrale-professionsvariante");
    p.referenzindex
        .professionsvariante
        .get_mut(&profil)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V37);
    let schule = p.kataloge.professionsvariante.get_mut(&profil).unwrap();
    schule.auswahlstatus = Katalogauswahlstatus::Standard;
    schule.paketrolle = Paketrolle::Pflichtprofil;
    schule.voraussetzungen.clear();
    schule.historische_ausbildung = Some(HistorischeAusbildung {
        regulaere_lehre: None,
        schulordnung: None,
        konzil: None,
        elementarschule: None,
        gemeinsame_lehre: None,
        wandelschule: None,
        schmerzschule: None,
        ab_bf: Some(900),
        schliessung_bf: Some(1000),
        ereignis: "Schließung der Prüfschule".into(),
        hinweis: "Die frühere Lehre ist belegt.".into(),
        uebliche_kulturen: vec![RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Kultur,
            id: katalog_id("neutrale-kultur"),
        }],
        lehrangebot: None,
    });
    let zeit = Ausbildungszeit {
        zusaetzliche_lehrjahre: None,
        hexalogien_anwenden: None,
        wandelschule: None,
        schmerzschule: None,
        profil,
        abschluss_bf: Some(1000),
        spielbeginn_bf: Some(1010),
        vor_schliessung: Some(true),
        aufnahme: None,
        zusatzzauber: vec![],
    };
    (p, h, zeit)
}

fn pruefzauber(p: &mut Regelpaket, name: &str) -> RegeldatenKatalogreferenz {
    let quelle = katalog_id("neutraler-zauber");
    let id = katalog_id(name);
    let mut z = p.kataloge.zauber[&quelle].clone();
    z.id = id.clone();
    let mut index = p.referenzindex.zauber[&quelle].clone();
    index.ursprungs_schema_version = Some(p.manifest.schema_version);
    p.referenzindex.zauber.insert(id.clone(), index);
    p.kataloge.zauber.insert(id.clone(), z);
    p.manifest.eintragsanzahlen.zauber += 1;
    RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Zauber,
        id,
    }
}

fn zweite_repraesentation(p: &mut Regelpaket) -> RegeldatenKatalogreferenz {
    let alt = katalog_id("neutrale-repraesentation");
    let id = katalog_id("andere");
    let mut zweite = p.kataloge.repraesentation[&alt].clone();
    zweite.id = id.clone();
    p.referenzindex
        .repraesentation
        .insert(id.clone(), p.referenzindex.repraesentation[&alt].clone());
    p.kataloge.repraesentation.insert(id.clone(), zweite);
    p.manifest.eintragsanzahlen.repraesentation += 1;
    RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Repraesentation,
        id,
    }
}

#[test]
fn abschlussweg_bleibt_am_ausbildungsprofil_und_wechselt_nicht_zur_basis() {
    let (mut p, h, mut zeit) = schule_mit_lehrangebot();
    p.manifest.schema_version = Schemaversion::V39;
    p.referenzindex
        .professionsvariante
        .get_mut(&zeit.profil)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V39);
    let nachteil = katalog_id("neutrales-merkmal");
    p.kataloge.merkmal.get_mut(&nachteil).unwrap().art = Merkmalsart::Nachteil;
    let zauber = katalog_id("neutraler-zauber");
    let gildenpflicht = vec![pruefzauber(&mut p, "gildenformel")];
    let kanon = zweite_repraesentation(&mut p);
    let gesuchter_nachteil = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Merkmal,
        id: nachteil.clone(),
    };
    let beruf = p
        .kataloge
        .professionsvariante
        .get_mut(&zeit.profil)
        .unwrap();
    beruf.operationen.push(Paketoperation::ReferenzHinzufuegen {
        ziel: Sammlungsziel::Nachteile,
        referenz: gesuchter_nachteil.clone(),
    });
    let regel = beruf.historische_ausbildung.as_mut().unwrap();
    regel.schmerzschule = Some(Schmerzschule {
        ordnung: None,
        gesuchter_nachteil,
        gebiet: "Prüfgebiet".into(),
        eroeffnung: "im Sommer 900 BF".into(),
        weitere_zauber: vec![RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Zauber,
            id: zauber.clone(),
        }],
        kanon,
        gildenpflicht,
    });
    let mut auswahl = aktueller_entwurf(&h, &p, WizardPaketbereich::Profession);
    auswahl.eintrag = Some(schluessel(
        Katalogart::Profession,
        &katalog_id("neutrale-profession"),
    ));
    auswahl.varianten = vec![schluessel(Katalogart::Professionsvariante, &zeit.profil)];
    for (jahr, weg, lehrmeister) in [
        (900, Schulabschlussweg::PrivateVorbildung, None),
        (1000, Schulabschlussweg::PrivateVorbildung, None),
        (
            1000,
            Schulabschlussweg::NachFlucht,
            Some("Prüfmeister".to_owned()),
        ),
        (
            1001,
            Schulabschlussweg::NachFlucht,
            Some("Prüfmeister".to_owned()),
        ),
    ] {
        zeit.abschluss_bf = Some(jahr);
        zeit.vor_schliessung =
            (jahr == 1000).then_some(weg == Schulabschlussweg::PrivateVorbildung);
        zeit.schmerzschule = Some(Schmerzschulwahl {
            weg: Some(weg),
            nach_eroeffnung: (jahr == 900).then_some(true),
            kult_aufgeschlossen: Some(true),
            skrupellos: Some(true),
            gruppe_geeignet: Some(true),
            lehrmeister,
        });
        let mit = wende_wizardaenderung_an(
            &h,
            &p,
            WizardAenderungDto::Professionszeit {
                auswahl: auswahl.clone(),
                zeit: Some(zeit.clone()),
            },
        )
        .unwrap()
        .heldenentwurf;
        let f = formular(&mit, &p, WizardPaketbereich::Profession)
            .historische_ausbildung
            .unwrap();
        assert_eq!(f.zeit.as_ref(), Some(&zeit));
        assert!(f.lehrzauber.iter().any(|z| z.id == zauber && !z.freigabe));
        assert!(!f.lehrzauber.iter().any(|z| z.id.as_str() == "gildenformel"));
        assert_eq!(
            f.bezeichnungen[&nachteil],
            p.referenzindex.merkmal[&nachteil].anzeig_name
        );
        assert_eq!(
            f.bezeichnungen[&zauber],
            p.referenzindex.zauber[&zauber].anzeig_name
        );
        let mut basis = auswahl.clone();
        basis.varianten.clear();
        let ohne = wende_wizardaenderung_an(
            &mit,
            &p,
            WizardAenderungDto::Paketauswahl { auswahl: basis },
        )
        .unwrap()
        .heldenentwurf;
        assert!(ohne.ausbildungszeit.is_none());
    }
    zeit.schmerzschule.as_mut().unwrap().gruppe_geeignet = Some(false);
    let fehlend = wende_wizardaenderung_an(
        &h,
        &p,
        WizardAenderungDto::Professionszeit {
            auswahl,
            zeit: Some(zeit),
        },
    )
    .unwrap()
    .heldenentwurf;
    let f = formular(&fehlend, &p, WizardPaketbereich::Profession);
    let profil = &f.profilsuche[0];
    assert_eq!(profil.status, WizardAuswahlstatus::Offen);
    assert!(profil
        .gruende
        .iter()
        .any(|g| g.contains("Eröffnung im Sommer 900 BF")));
    assert!(profil.gruende.iter().any(|g| g.contains("Gruppe")));
}

#[test]
fn profilabhaengige_suche_unterscheidet_offenen_preis_von_null_und_gesamtpreis() {
    let (mut paket, h, zeit) = schulfall();
    let basis = paket
        .kataloge
        .profession
        .get_mut(&katalog_id("neutrale-profession"))
        .unwrap();
    basis.gp_angabe = GpAngabe::Profilabhaengig;
    for (angabe, erwartet) in [
        (GpAngabe::Profilabhaengig, None),
        (GpAngabe::Fest { wert: 0 }, Some(0)),
        (GpAngabe::Fest { wert: 29 }, Some(29)),
    ] {
        let profil = paket
            .kataloge
            .professionsvariante
            .get_mut(&zeit.profil)
            .unwrap();
        profil.gp_angabe = angabe;
        profil.kostenart = Kostenart::Gesamt;
        let f = formular(&h, &paket, WizardPaketbereich::Profession);
        assert_eq!(f.profilsuche[0].kosten_gp, erwartet);
    }
}

#[test]
fn schulhinweis_ergaenzt_nur_ein_fehlendes_schliessungsjahr() {
    let (mut p, h, zeit) = schulfall();
    for (ereignis, erwartet) in [
        ("Schließung", "Schließung (1000 BF)"),
        (
            "Schließung am 17. Tsa 1000 BF",
            "Schließung am 17. Tsa 1000 BF",
        ),
    ] {
        p.kataloge
            .professionsvariante
            .get_mut(&zeit.profil)
            .unwrap()
            .historische_ausbildung
            .as_mut()
            .unwrap()
            .ereignis = ereignis.into();
        let f = formular(&h, &p, WizardPaketbereich::Profession);
        assert!(f.profilsuche[0].gruende.iter().any(|g| g == erwartet));
    }
}

#[test]
fn ohne_direkten_kulturzugang_bleibt_die_schule_am_basisprofil_bearbeitbar() {
    let (p, mut h, zeit) = schulfall();
    let beruf = WizardPaketbereich::Profession;
    let pfad = formular(&h, &p, beruf).profilsuche[0].profilpfad.clone();
    // Gespeicherte Wahl aus einer früheren Kultur mit direktem Profilzugang.
    let a = h.auswahlen.as_mut().unwrap();
    a.profession = Some(referenz(&p, Katalogart::Profession, pfad[0].id.as_str()).unwrap());
    a.professionsvarianten =
        vec![referenz(&p, Katalogart::Professionsvariante, zeit.profil.as_str()).unwrap()];
    a.professionshauptvariante = Some(zeit.profil.clone());
    h.ausbildungszeit = Some(zeit.clone());
    let f = formular(&h, &p, beruf);
    assert!(!f.optionen.iter().any(|o| o.schluessel == pfad[1]));
    assert_eq!(f.aktuelle_auswahl.eintrag.as_ref(), pfad.first());
    assert_eq!(f.aktuelle_auswahl.varianten, pfad[1..]);
    assert_eq!(f.historische_ausbildung.unwrap().zeit, Some(zeit.clone()));

    let mut unzulaessig = f.aktuelle_auswahl.clone();
    unzulaessig.eintrag = Some(pfad[1].clone());
    assert!(anwenden(&mut h.clone(), &p, unzulaessig).is_err());
    let neu = wende_wizardaenderung_an(
        &h,
        &p,
        WizardAenderungDto::Professionszeit {
            auswahl: f.aktuelle_auswahl,
            zeit: Some(zeit.clone()),
        },
    )
    .unwrap()
    .heldenentwurf;
    let a = neu.auswahlen.as_ref().unwrap();
    assert!(a.professionshauptvariante.is_none());
    assert_eq!(a.professionsvarianten.len(), 1);
    assert_eq!(neu.ausbildungszeit, Some(zeit));
}

#[test]
fn profilsuche_uebernimmt_die_ausbildung_einmal_und_bindet_die_jahre_an_ihr_profil() {
    let (p, h, zeit) = schulfall();
    let f = formular(&h, &p, WizardPaketbereich::Profession);
    let ziel = &f.profilsuche[0];
    assert!(ziel
        .anzeig_name
        .contains("Neutrale Profession → Neutrale Professionsvariante"));
    assert_eq!(ziel.profilpfad.len(), 2);
    assert_eq!(ziel.status, WizardAuswahlstatus::Offen);
    assert!(f.historische_ausbildung.is_none());
    let mut auswahl = f.aktuelle_auswahl;
    auswahl.eintrag = ziel.profilpfad.first().cloned();
    auswahl.varianten = ziel.profilpfad[1..].to_vec();
    let aendern = |zeit| {
        wende_wizardaenderung_an(
            &h,
            &p,
            WizardAenderungDto::Professionszeit {
                auswahl: auswahl.clone(),
                zeit: Some(zeit),
            },
        )
    };
    assert!(aendern(Ausbildungszeit {
        profil: katalog_id("andere-schule"),
        ..zeit.clone()
    })
    .is_err());
    assert!(aendern(Ausbildungszeit {
        schmerzschule: Some(Default::default()),
        ..zeit.clone()
    })
    .is_err());
    let zu_spaet = aendern(Ausbildungszeit {
        vor_schliessung: Some(false),
        ..zeit.clone()
    })
    .unwrap()
    .heldenentwurf;
    let offen = formular(&zu_spaet, &p, WizardPaketbereich::Profession);
    assert_eq!(offen.profilsuche[0].status, WizardAuswahlstatus::Offen);
    assert!(offen.profilsuche[0]
        .gruende
        .iter()
        .any(|g| g.contains("ausgeschlossen")));
    let mit = aendern(zeit.clone()).unwrap().heldenentwurf;
    let f = formular(&mit, &p, WizardPaketbereich::Profession);
    assert_eq!(f.gp_kosten, ziel.kosten_gp);
    assert_eq!(f.aktuelle_auswahl.varianten.len(), 1);
    assert_eq!(f.historische_ausbildung.unwrap().zeit.as_ref(), Some(&zeit));
    let mit = wende_wizardaenderung_an(
        &mit,
        &p,
        WizardAenderungDto::StartApFertigkeitenZauberUndAlter {
            alterswahl: Alterswahl::Frei {
                alter: Fachzahl::neu(16.0).unwrap(),
            },
        },
    )
    .unwrap()
    .heldenentwurf;
    assert_eq!(mit.alter.as_ref().unwrap().endalter.wert(), 26.0);
    let neu = |auswahl| {
        wende_wizardaenderung_an(&mit, &p, WizardAenderungDto::Paketauswahl { auswahl })
            .unwrap()
            .heldenentwurf
    };
    let erneut = neu(auswahl.clone());
    assert_eq!(erneut.ausbildungszeit, Some(zeit));
    assert_eq!(erneut.alter.unwrap().endalter.wert(), 26.0);
    auswahl.varianten.clear();
    let ohne = neu(auswahl);
    assert!(ohne.ausbildungszeit.is_none());
    assert_eq!(ohne.alter.unwrap().endalter.wert(), 16.0);
}

fn schule_mit_lehrangebot() -> (Regelpaket, Heldenentwurf, Ausbildungszeit) {
    let (mut p, h, zeit) = schulfall();
    let schule = p
        .kataloge
        .professionsvariante
        .get_mut(&zeit.profil)
        .unwrap();
    let rep = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Repraesentation,
        id: katalog_id("neutrale-repraesentation"),
    };
    let vorlage = katalog_id("neutrale-sonderfertigkeit");
    let sf = katalog_id("repraesentation-neutrale-repraesentation");
    let mut definition = p.kataloge.sonderfertigkeit[&vorlage].clone();
    definition.voraussetzungen.clear();
    definition.id = sf.clone();
    p.kataloge.sonderfertigkeit.insert(sf.clone(), definition);
    p.referenzindex.sonderfertigkeit.insert(
        sf.clone(),
        p.referenzindex.sonderfertigkeit[&vorlage].clone(),
    );
    p.manifest.eintragsanzahlen.sonderfertigkeit += 1;
    schule
        .operationen
        .push(Paketoperation::ReferenzHinzufuegen {
            ziel: Sammlungsziel::Sonderfertigkeiten,
            referenz: RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Sonderfertigkeit,
                id: sf,
            },
        });
    schule.magiepaket = Some(ProfessionsMagiepaket {
        akademielehre: None,
        magiestatus: Some(Magiestatus::Vollzauberer),
        asp_modifikation: None,
        repraesentation: Some(rep.clone()),
        fremdzauber: vec![],
        ritualkenntnis: None,
        merkmale: vec![],
        hauszauber: vec![],
        zauber: vec![],
        verbilligte_zauber: vec![],
        sonderfertigkeiten: vec![],
    });
    schule.historische_ausbildung.as_mut().unwrap().lehrangebot = Some(Lehrangebot {
        repraesentation: rep,
        ab_verbreitung: 5,
        ausgeschlossen: vec![],
        gilde_ab_bf: None,
        gildenzauber: vec![],
        hinweis: "Die seltene Formel erfordert eine Freigabe.".into(),
    });
    (p, h, zeit)
}

#[test]
fn zusatzzauber_bucht_die_vorschau_einmal_und_schuetzt_fremde_steigerungen() {
    let (p, h, zeit) = schule_mit_lehrangebot();
    let id = katalog_id("neutraler-zauber");
    let mut auswahl = aktueller_entwurf(&h, &p, WizardPaketbereich::Profession);
    auswahl.eintrag = Some(schluessel(
        Katalogart::Profession,
        &katalog_id("neutrale-profession"),
    ));
    auswahl.varianten = vec![schluessel(Katalogart::Professionsvariante, &zeit.profil)];
    let eingabe = |zusatzzauber| WizardAenderungDto::Professionszeit {
        auswahl: auswahl.clone(),
        zeit: Some(Ausbildungszeit {
            zusatzzauber,
            ..zeit.clone()
        }),
    };
    let aktiv = || eingabe(vec![id.clone()]);
    let vorher = wende_wizardaenderung_an(&h, &p, eingabe(vec![]))
        .unwrap()
        .heldenentwurf;
    let f = formular(&vorher, &p, WizardPaketbereich::Profession);
    let angebot = f.historische_ausbildung.unwrap().lehrzauber.remove(0);
    assert_eq!(angebot.id, id);
    assert!(angebot.freigabe && angebot.ap > 0);
    assert!(wende_wizardaenderung_an(&h, &p, eingabe(vec![id.clone(), id.clone()])).is_err());
    assert!(wende_wizardaenderung_an(&h, &p, eingabe(vec![katalog_id("fremd")])).is_err());
    let mit = wende_wizardaenderung_an(&h, &p, aktiv())
        .unwrap()
        .heldenentwurf;
    let f = formular(&mit, &p, WizardPaketbereich::Profession);
    let anlass = f
        .freigaben
        .into_iter()
        .find(|f| f.kontext.code.as_str() == "LEHRANGEBOT_FREIGABE")
        .unwrap();
    let mut genehmigt = aktiv();
    let WizardAenderungDto::Professionszeit {
        auswahl: genehmigung,
        ..
    } = &mut genehmigt
    else {
        unreachable!()
    };
    genehmigung.freigaben.push(WizardFreigabewahlDto {
        regel_id: anlass.regel_id,
        kontext: anlass.kontext,
        akzeptiert: true,
        begruendung: "Lehrerin bestätigt.".into(),
        entschieden_von: "Leitung".into(),
        zeitpunkt: Zeitstempel::neu("2026-12-13T10:00:00Z").unwrap(),
    });
    let erneut = wende_wizardaenderung_an(&h, &p, genehmigt)
        .unwrap()
        .heldenentwurf;
    assert_eq!(erneut.entscheidungen.len(), 1);
    let erneut = wende_wizardaenderung_an(&erneut, &p, aktiv())
        .unwrap()
        .heldenentwurf;
    let konto = erneut.ap_konto.as_ref().unwrap();
    assert_eq!(konto.startwert - konto.saldo, angebot.ap);
    let z = &erneut.zauber.as_ref().unwrap()[&id];
    assert_eq!((z.endwert, z.steigerungen.len()), (0, 1));
    let abwahl = wende_wizardaenderung_an(&erneut, &p, eingabe(vec![]))
        .unwrap()
        .heldenentwurf;
    assert!(abwahl.zauber.is_none());
    let konto = abwahl.ap_konto.unwrap();
    assert_eq!(konto.startwert, konto.saldo);
    let wechsel = |h: &Heldenentwurf| {
        wende_wizardaenderung_an(
            h,
            &p,
            WizardAenderungDto::Paketauswahl {
                auswahl: WizardPaketaenderungDto {
                    varianten: vec![],
                    ..auswahl.clone()
                },
            },
        )
        .unwrap()
    };
    let weg = wechsel(&mit);
    assert!(weg.heldenentwurf.zauber.is_none());
    assert!(weg
        .verworfene_folgeentscheidungen
        .iter()
        .any(|e| e.urspruenglicher_pfad.as_str() == "/zauber/neutraler-zauber"));
    let mut fremd = mit.clone();
    fremd.ausbildungszeit.as_mut().unwrap().zusatzzauber.clear();
    assert!(wende_wizardaenderung_an(&fremd, &p, aktiv()).is_err());
    assert!(wechsel(&fremd)
        .heldenentwurf
        .zauber
        .unwrap()
        .contains_key(&id));
    let mut weiter = mit;
    weiter
        .zauber
        .as_mut()
        .unwrap()
        .get_mut(&id)
        .unwrap()
        .steigerungen
        .push(Steigerung {
            grund: Steigerungsgrund::Wertsteigerung,
            von: Some(0),
            auf: 1,
            ap_kosten: 0,
            quelle: p.kataloge.zauber[&id].quelle.clone(),
        });
    assert_eq!(
        wechsel(&weiter).heldenentwurf.zauber.unwrap()[&id].endwert,
        1
    );
}

#[test]
fn profildetails_enthalten_freigaben_fuer_kultur_und_lehrangebot() {
    let (p, mut h) = testfall();
    h.auswahlen = Some(Auswahlen {
        profession: Some(referenz(&p, Katalogart::Profession, "neutrale-profession").unwrap()),
        ..Default::default()
    });
    let ergebnisse = ["kultur", "lehrangebot/neutraler-zauber"].map(|anlass| Pruefergebnis {
        regel_id: RegelId::neu("gen-profession").unwrap(),
        code: Pruefcode::neu("FREIGABE_ERFORDERLICH").unwrap(),
        schweregrad: Pruefschweregrad::FreigabeErforderlich,
        pfad: Pruefpfad::neu(format!("/auswahlen/profession/{anlass}")).unwrap(),
        meldung: anlass.into(),
        quelle: p
            .kataloge
            .profession
            .values()
            .next()
            .unwrap()
            .quelle
            .clone(),
    });
    let mut vorgaben = erstellungsvorgaben(&h, &p);
    vorgaben.ohne_freigaben = Ok(ergebnisse.to_vec());
    let f = paketformular(&h, &p, WizardPaketbereich::Profession, &vorgaben);
    assert_eq!(f.freigaben.len(), 2);
    for (anlass, e) in f.freigaben.iter().zip(ergebnisse) {
        assert_eq!(anlass.kontext.pfad, e.pfad);
        assert!(anlass.entscheidung.is_none());
    }
}

#[test]
fn offene_voraussetzung_ist_vor_der_profilwahl_sichtbar() {
    let (mut paket, mut held) = testfall();
    held.auswahlen = Some(Auswahlen {
        profession: Some(referenz(&paket, Katalogart::Profession, "neutrale-profession").unwrap()),
        ..Default::default()
    });
    let profil = paket
        .kataloge
        .professionsvariante
        .values_mut()
        .next()
        .unwrap();
    profil.auswahlstatus = Katalogauswahlstatus::Standard;
    profil.paketrolle = Paketrolle::Pflichtprofil;
    profil.voraussetzungen.clear();
    for detail in [
        "Voraussetzungen: nur bis zum Stichtag",
        "Lehrangebot: unvollständig",
    ] {
        profil.operationen.push(Paketoperation::Ausstehend {
            grund: OffenerGrund::NichtFormalisiert,
            detail: detail.into(),
            quelle: profil.quelle.clone(),
        });
    }
    let form = formular(&held, &paket, WizardPaketbereich::Profession);
    let profil = &form.varianten[0];
    assert_eq!(profil.status, WizardAuswahlstatus::Offen);
    assert!(profil
        .gruende
        .iter()
        .any(|g| g == "Ungeprüfte Voraussetzung: nur bis zum Stichtag"));
    assert!(!profil.gruende.iter().any(|g| g.contains("Lehrangebot")));
    assert!(profil.startzauber_vorschau.is_none());
}

#[test]
fn zauberwahl_zeigt_die_spalte_der_tatsaechlichen_vergabe_schon_vor_der_wahl() {
    let (mut p, mut h) = testfall();
    p.manifest.schema_version = Schemaversion::V36;
    let beruf = katalog_id("neutrale-profession");
    let zauber = katalog_id("neutraler-zauber");
    p.referenzindex
        .profession
        .get_mut(&beruf)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V36);
    let vorlage = katalog_id("neutrale-repraesentation");
    for name in ["gildenmagisch", "elfisch"] {
        let mut rep = p.kataloge.repraesentation[&vorlage].clone();
        let mut index = p.referenzindex.repraesentation[&vorlage].clone();
        rep.id = katalog_id(name);
        rep.anzeig_name = name.into();
        index.anzeig_name = rep.anzeig_name.clone();
        p.referenzindex
            .repraesentation
            .insert(rep.id.clone(), index);
        p.kataloge.repraesentation.insert(rep.id.clone(), rep);
        p.manifest.eintragsanzahlen.repraesentation += 1;
    }
    let fremd = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Repraesentation,
        id: katalog_id("elfisch"),
    };
    let spruch = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Zauber,
        id: zauber.clone(),
    };
    let katalog = p.kataloge.zauber.get_mut(&zauber).unwrap();
    let mut verbreitung = katalog.verbreitung[0].clone();
    verbreitung.repraesentation = fremd.clone();
    katalog.verbreitung.push(verbreitung);
    katalog.repraesentationen.push(fremd.clone());
    let gruppe = Wahlgruppe {
        id: katalog_id("zauberwahl"),
        minimum: 1,
        maximum: 1,
        verschieden: true,
        ausschluss_wahlgruppen: Default::default(),
        ausgeschlossene_optionen: Default::default(),
        optionen: vec![spruch.clone()],
        wert_je_wahl: Wertausdruck::Ganzzahl { wert: 3 },
        punktebudget: None,
        maximum_pro_option: None,
        ziel_muss_aktiv_sein: false,
    };
    p.kataloge.profession.get_mut(&beruf).unwrap().magiepaket = Some(ProfessionsMagiepaket {
        akademielehre: None,
        magiestatus: Some(Magiestatus::Vollzauberer),
        repraesentation: Some(RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Repraesentation,
            id: katalog_id("gildenmagisch"),
        }),
        fremdzauber: vec![Fremdzauber {
            zauber: spruch,
            repraesentation: fremd,
        }],
        asp_modifikation: None,
        ritualkenntnis: None,
        merkmale: vec![],
        hauszauber: vec![],
        zauber: vec![WertOderWahlgruppe::Wahl { gruppe }],
        verbilligte_zauber: vec![],
        sonderfertigkeiten: vec![],
    });
    h.auswahlen = Some(Auswahlen {
        profession: Some(referenz(&p, Katalogart::Profession, beruf.as_str()).unwrap()),
        ..Default::default()
    });
    let form = formular(&h, &p, WizardPaketbereich::Profession);
    let gruppe = &form.wahlgruppen[0];
    let option = &gruppe.optionen[0];
    let vorschau = option.startzauber_vorschau.as_ref().unwrap();
    assert_eq!(vorschau.startwert_aus_paketen, Some(3));
    assert_eq!(vorschau.effektive_steigerungsspalte, Steigerungsspalte::E);
    assert!(!vorschau.eigene_repraesentation);
    assert_eq!(referenz_id(&vorschau.repraesentation), Some("elfisch"));
    assert!(h.zauber.is_none());
    let mut auswahl = form.aktuelle_auswahl;
    auswahl.paketwahlen.push(WizardPaketentscheidungDto {
        gewaehlt: vec![option.schluessel.clone()],
        ..gruppe.aktuelle_wahl.clone()
    });
    let neu =
        wende_wizardaenderung_an(&h, &p, WizardAenderungDto::Paketauswahl { auswahl }).unwrap();
    let z = &neu.heldenentwurf.zauber.as_ref().unwrap()[&zauber];
    assert_eq!(
        z.effektive_steigerungsspalte,
        vorschau.effektive_steigerungsspalte
    );
    assert_eq!(z.repraesentation, vorschau.repraesentation);
    assert_eq!(z.startwert_aus_paketen, vorschau.startwert_aus_paketen);
}

#[test]
fn eigenstaendige_rassenvariante_zeigt_kontopreis_und_genau_eine_basisfreigabe() {
    for (art, gesamt, preisart) in [
        (Kostenart::Aufschlag, 11, "Aufschlag"),
        (Kostenart::Gesamt, 5, "Gesamtpreis"),
    ] {
        let (mut paket, held) = testfall();
        let basis = paket.kataloge.rasse.values_mut().next().unwrap();
        basis.auswahlstatus = Katalogauswahlstatus::Spielleiterfreigabe;
        basis.kosten.gp_angabe = 6;
        basis.kosten.effektive_gp = 6;
        let variante = paket.kataloge.rassenvariante.values_mut().next().unwrap();
        variante.kostenart = art;
        variante.gp_angabe = 5;
        variante.effektive_gp = gesamt;
        let neu = variante_waehlen(&paket, &held);
        let form = formular(&neu, &paket, WizardPaketbereich::Rasse);
        let option = form
            .optionen
            .iter()
            .find(|o| o.schluessel.katalogart == Katalogart::Rassenvariante)
            .unwrap();
        assert_eq!(form.gp_kosten, Some(i32::from(gesamt)));
        assert_eq!(option.kosten_gp, form.gp_kosten);
        assert_eq!(option.status, WizardAuswahlstatus::FreigabeErforderlich);
        assert_eq!(form.freigaben.len(), 1);
        let kontext = &form.freigaben[0].kontext;
        assert_eq!(kontext.pfad.as_str(), "/auswahlen/rasse");
        assert_eq!(
            kontext.anlass,
            "Diese Rassenwahl benötigt eine Spielleiterfreigabe."
        );
        assert_eq!(kontext.auswahl.len(), 2);
        assert_eq!(form.varianten[0].kosten_gp, Some(5));
        assert_eq!(form.varianten[0].gruende[0], preisart);
    }
}

#[test]
fn eigenstaendige_rassenvariante_umgeht_keine_basissperre() {
    let (mut paket, held) = testfall();
    paket
        .kataloge
        .rasse
        .values_mut()
        .next()
        .unwrap()
        .auswahlstatus = Katalogauswahlstatus::Ausstehend;
    let form = formular(&held, &paket, WizardPaketbereich::Rasse);
    assert_eq!(form.optionen.len(), 2);
    assert!(form
        .optionen
        .iter()
        .all(|o| o.status == WizardAuswahlstatus::Gesperrt));
}

#[test]
fn kulturangebot_verwendet_ersatzliste_und_sortiert_zugaengliche_optionen_zuerst() {
    let (mut paket, held) = testfall();
    let mut k = paket.kataloge.kultur[&katalog_id("neutrale-kultur")].clone();
    k.id = katalog_id("weitere-kultur");
    k.anzeig_name = "Weitere Kultur".into();
    k.auswahlstatus = Katalogauswahlstatus::Spielleiterfreigabe;
    let mut index = paket.referenzindex.kultur[&katalog_id("neutrale-kultur")].clone();
    index.anzeig_name = k.anzeig_name.clone();
    paket.referenzindex.kultur.insert(k.id.clone(), index);
    paket.kataloge.kultur.insert(k.id.clone(), k);
    paket.manifest.eintragsanzahlen.kultur += 1;
    paket
        .kataloge
        .rassenvariante
        .values_mut()
        .next()
        .unwrap()
        .kulturzugaenge = Some(Rassenkulturzugaenge {
        ueblich: vec![BedingteReferenz {
            referenz: RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Kultur,
                id: katalog_id("weitere-kultur"),
            },
            bedingung: None,
        }],
        moeglich: vec![],
    });
    let mut neu = variante_waehlen(&paket, &held);
    let form = formular(&neu, &paket, WizardPaketbereich::Kultur);
    assert_eq!(form.optionen[0].schluessel.id.as_str(), "weitere-kultur");
    assert_eq!(
        form.optionen[0].status,
        WizardAuswahlstatus::FreigabeErforderlich
    );
    assert_eq!(form.optionen[1].status, WizardAuswahlstatus::Gesperrt);
    neu.auswahlen.as_mut().unwrap().rassenvarianten.clear();
    let basis = formular(&neu, &paket, WizardPaketbereich::Kultur);
    assert_eq!(basis.optionen[0].schluessel.id.as_str(), "neutrale-kultur");
    assert_eq!(basis.optionen[0].status, WizardAuswahlstatus::Passend);
    assert_eq!(basis.optionen[1].status, WizardAuswahlstatus::Gesperrt);
    assert_eq!(
        basis.optionen[1]
            .gruende
            .iter()
            .filter(|g| g.contains("nicht zugeordnet"))
            .count(),
        1
    );
}
