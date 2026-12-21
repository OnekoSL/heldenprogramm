mod common;
use common::*;
use heldenprogramm_contracts::*;
use heldenprogramm_hero_document::projiziere_heldendokument;

fn projiziere(h: Heldenentwurf, p: &Regelpaket) -> HeldendokumentDto {
    let datei = Heldendatei::neu(h, &p.manifest).unwrap();
    let vorher = serde_json::to_vec(&datei).unwrap();
    let a = projiziere_heldendokument(&datei, p, &DruckoptionenDto::default()).unwrap();
    let b = projiziere_heldendokument(&datei, p, &DruckoptionenDto::default()).unwrap();
    assert_eq!(
        serde_json::to_vec(&a).unwrap(),
        serde_json::to_vec(&b).unwrap()
    );
    assert_eq!(vorher, serde_json::to_vec(&datei).unwrap());
    assert_eq!(
        serde_json::from_slice::<HeldendokumentDto>(&serde_json::to_vec(&a).unwrap()).unwrap(),
        a
    );
    a
}
fn bekannt<T: std::fmt::Debug>(w: &DruckwertDto<T>) -> &T {
    match w {
        DruckwertDto::Bekannt { wert } => wert,
        _ => panic!("Erwartet bekannt: {w:?}"),
    }
}
fn grund<'a>(d: &'a HeldendokumentDto, id: &str) -> &'a DruckwertezeileDto {
    d.stammdaten.ressourcen.iter().find(|r| r.id == id).unwrap()
}

fn schulprofil() -> (Regelpaket, KatalogId) {
    let mut p = paket();
    let profil = KatalogId::neu("neutrale-profession").unwrap();
    p.manifest.schema_version = Schemaversion::V39;
    p.manifest.eintragsanzahlen.repraesentation += 1;
    p.manifest.eintragsanzahlen.zauber += 1;
    p.referenzindex
        .profession
        .get_mut(&profil)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V39);
    let merkmal = KatalogId::neu("neutrales-merkmal").unwrap();
    p.kataloge
        .rasse
        .get_mut(&KatalogId::neu("neutrale-rasse").unwrap())
        .unwrap()
        .automatische_vorteile
        .clear();
    p.kataloge.merkmal.get_mut(&merkmal).unwrap().art = Merkmalsart::Nachteil;
    let nachteil = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Merkmal,
        id: merkmal,
    };
    let rep = KatalogId::neu("neutrale-repraesentation").unwrap();
    let fremd = KatalogId::neu("weitere-repraesentation").unwrap();
    let mut zweite = p.kataloge.repraesentation[&rep].clone();
    zweite.id = fremd.clone();
    p.kataloge.repraesentation.insert(fremd.clone(), zweite);
    p.referenzindex
        .repraesentation
        .insert(fremd.clone(), p.referenzindex.repraesentation[&rep].clone());
    let zauber = KatalogId::neu("neutraler-zauber").unwrap();
    let gilde = KatalogId::neu("weiterer-zauber").unwrap();
    let mut weiterer = p.kataloge.zauber[&zauber].clone();
    weiterer.id = gilde.clone();
    p.kataloge.zauber.insert(gilde.clone(), weiterer);
    p.referenzindex
        .zauber
        .insert(gilde.clone(), p.referenzindex.zauber[&zauber].clone());
    let repraesentation = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Repraesentation,
        id: rep,
    };
    let schule = p.kataloge.profession.get_mut(&profil).unwrap();
    schule.magiepaket = Some(ProfessionsMagiepaket {
        akademielehre: None,
        repraesentation: Some(repraesentation.clone()),
        magiestatus: None,
        asp_modifikation: None,
        ritualkenntnis: None,
        merkmale: vec![],
        hauszauber: vec![],
        zauber: vec![],
        fremdzauber: vec![],
        verbilligte_zauber: vec![],
        sonderfertigkeiten: vec![],
    });
    schule
        .operationen
        .push(Paketoperation::ReferenzHinzufuegen {
            ziel: Sammlungsziel::Nachteile,
            referenz: nachteil.clone(),
        });
    schule.historische_ausbildung = Some(HistorischeAusbildung {
        regulaere_lehre: None,
        schulordnung: None,
        konzil: None,
        elementarschule: None,
        gemeinsame_lehre: None,
        ab_bf: Some(40),
        schliessung_bf: Some(80),
        ereignis: "Ende".into(),
        hinweis: "Beispiel".into(),
        uebliche_kulturen: vec![RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Kultur,
            id: KatalogId::neu("neutrale-kultur").unwrap(),
        }],
        lehrangebot: Some(Lehrangebot {
            repraesentation,
            ab_verbreitung: 5,
            gilde_ab_bf: None,
            gildenzauber: vec![],
            ausgeschlossen: vec![],
            hinweis: "Beispiel".into(),
        }),
        wandelschule: None,
        schmerzschule: Some(Schmerzschule {
            ordnung: None,
            gesuchter_nachteil: nachteil,
            gebiet: "Beispielregion".into(),
            eroeffnung: "Jahresbeginn".into(),
            weitere_zauber: vec![RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Zauber,
                id: zauber,
            }],
            kanon: RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Repraesentation,
                id: fremd,
            },
            gildenpflicht: vec![RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Zauber,
                id: gilde,
            }],
        }),
    });
    (p, profil)
}

#[test]
fn schulabschluss_druckt_zeitgrenzen_ausbildungsweg_und_gebietsbezug() {
    let (mut p, profil) = schulprofil();
    let mut h = vollstaendiger_held(&p);
    for (jahr, vorher, grenze, flucht) in [
        (40, None, " nach Eröffnung", false),
        (80, Some(true), " vor Schließung", false),
        (80, Some(false), " nach Schließung", true),
        (81, None, "", true),
    ] {
        let (weg, text) = if flucht {
            (
                Schulabschlussweg::NachFlucht,
                "Abschluss nach der Flucht · Lehrmeister Testperson",
            )
        } else {
            (Schulabschlussweg::PrivateVorbildung, "Private Vorbildung")
        };
        h.ausbildungszeit = Some(Ausbildungszeit {
            hexalogien_anwenden: None,
            zusaetzliche_lehrjahre: None,
            profil: profil.clone(),
            abschluss_bf: Some(jahr),
            spielbeginn_bf: Some(82),
            vor_schliessung: vorher,
            aufnahme: None,
            zusatzzauber: vec![],
            wandelschule: None,
            schmerzschule: Some(Schmerzschulwahl {
                weg: Some(weg),
                kult_aufgeschlossen: Some(true),
                skrupellos: Some(true),
                gruppe_geeignet: Some(true),
                lehrmeister: flucht.then(|| "  Testperson ".into()),
                nach_eroeffnung: (jahr == 40).then_some(true),
            }),
        });
        let s = projiziere(h.clone(), &p).stammdaten;
        let zeit = s
            .texte
            .iter()
            .find(|f| f.id == "identitaet.ausbildungszeit")
            .unwrap();
        assert_eq!(
            bekannt(&zeit.wert),
            &format!(
                "Neutrale Profession · Abschluss {jahr} BF{grenze} · {text} · Spielbeginn 82 BF"
            )
        );
        assert_eq!(s.merkmale.len(), 1);
        assert_eq!(
            bekannt(&s.merkmale[0].name.wert),
            "Neutrales Merkmal (Beispielregion)"
        );
    }

    // Nach dem Profilwechsel darf der alte Abschluss nicht mehr erscheinen.
    p.kataloge
        .profession
        .get_mut(&profil)
        .unwrap()
        .historische_ausbildung = None;
    let s = projiziere(h, &p).stammdaten;
    assert!(s.texte.iter().all(|f| f.id != "identitaet.ausbildungszeit"));
    assert_eq!(bekannt(&s.merkmale[0].name.wert), "Neutrales Merkmal");
}

fn zweigprofil() -> (Regelpaket, Heldenentwurf) {
    let (mut p, beruf) = schulprofil();
    p.manifest.schema_version = Schemaversion::V40;
    let basis = KatalogId::neu("neutrale-professionsvariante").unwrap();
    let id = KatalogId::neu("alter-zweig").unwrap();
    let akademie = p.kataloge.professionsvariante.get_mut(&basis).unwrap();
    akademie.voraussetzungen.clear();
    akademie.auswahlstatus = Katalogauswahlstatus::Standard;
    akademie.paketrolle = Paketrolle::BasisMitPflichtprofil;
    akademie.kostenart = Kostenart::Profilabhaengig;
    akademie.gp_angabe = GpAngabe::Profilabhaengig;
    akademie.variantenwahlgruppen.push(Variantenwahlgruppe {
        id: KatalogId::neu("zweig").unwrap(),
        minimum: 1,
        maximum: 1,
        optionen: [id.clone()].into(),
    });
    let mut zweig = akademie.clone();
    zweig.id = id.clone();
    zweig.anzeig_name = "Alter Zweig".into();
    zweig.variantenwahlgruppen.clear();
    zweig.paketrolle = Paketrolle::Pflichtprofil;
    zweig.kostenart = Kostenart::Gesamt;
    zweig.gp_angabe = GpAngabe::Fest { wert: 0 };
    zweig.basisreferenz = Some(RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Professionsvariante,
        id: basis.clone(),
    });
    let grund = p.kataloge.profession.get_mut(&beruf).unwrap();
    zweig.magiepaket = grund.magiepaket.take();
    zweig.operationen = std::mem::take(&mut grund.operationen);
    let mut zeit = grund.historische_ausbildung.take().unwrap();
    let s = zeit.schmerzschule.take().unwrap();
    zeit.gemeinsame_lehre = Some(GemeinsameLehre {
        kreisunterricht: None,
        verpflichtungen: s.gesuchter_nachteil,
        gegenueber: "Beispielgilde".into(),
        weitere_zauber: s.weitere_zauber,
        spaetere_zauber: s.gildenpflicht,
    });
    zweig.historische_ausbildung = Some(zeit);
    let mut index = p.referenzindex.professionsvariante[&basis].clone();
    index.anzeig_name = zweig.anzeig_name.clone();
    index.ursprungs_schema_version = Some(Schemaversion::V40);
    p.kataloge.professionsvariante.insert(id.clone(), zweig);
    p.referenzindex
        .professionsvariante
        .insert(id.clone(), index);
    p.manifest.eintragsanzahlen.professionsvariante += 1;
    let mut h = vollstaendiger_held(&p);
    h.auswahlen.as_mut().unwrap().professionsvarianten = [basis, id.clone()]
        .map(|id| {
            let r = &p.referenzindex.professionsvariante[&id];
            Katalogreferenz::Aufgeloest {
                katalogart: Katalogart::Professionsvariante,
                id,
                anzeig_name: r.anzeig_name.clone(),
                katalogversion: r.katalogversion.clone(),
                quelle: r.quelle.clone(),
            }
        })
        .into();
    h.ausbildungszeit = Some(Ausbildungszeit {
        hexalogien_anwenden: None,
        zusaetzliche_lehrjahre: None,
        profil: id,
        abschluss_bf: Some(78),
        spielbeginn_bf: Some(82),
        vor_schliessung: None,
        aufnahme: None,
        zusatzzauber: vec![],
        wandelschule: None,
        schmerzschule: None,
    });
    (p, h)
}

#[test]
fn gemeinsamer_lehrplan_druckt_akademie_zweig_und_verpflichtungen() {
    let (p, h) = zweigprofil();
    let d = projiziere(h, &p).stammdaten;
    let abschluss = d
        .texte
        .iter()
        .find(|f| f.id == "identitaet.ausbildungszeit")
        .unwrap();
    assert_eq!(
        bekannt(&abschluss.wert),
        "Neutrale Professionsvariante · Alter Zweig · Abschluss 78 BF · Spielbeginn 82 BF"
    );
    assert_eq!(d.merkmale.len(), 1);
    assert_eq!(
        bekannt(&d.merkmale[0].name.wert),
        "Neutrales Merkmal (Beispielgilde)"
    );
}

#[test]
fn fortbestehender_zweig_druckt_den_umsturz_und_genau_einen_selbststudiumshinweis() {
    let (mut p, mut h) = zweigprofil();
    p.manifest.schema_version = Schemaversion::V41;
    let id = &h.ausbildungszeit.as_ref().unwrap().profil;
    p.referenzindex
        .professionsvariante
        .get_mut(id)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V41);
    let zweig = p.kataloge.professionsvariante.get_mut(id).unwrap();
    let regel = zweig.historische_ausbildung.as_mut().unwrap();
    regel.ab_bf = regel.schliessung_bf;
    let frueher = regel.gemeinsame_lehre.take().unwrap();
    let magie = zweig.magiepaket.as_mut().unwrap();
    magie.magiestatus = Some(Magiestatus::Vollzauberer);
    magie.hauszauber.push(ReferenzOderWahlgruppe::Referenz {
        referenz: frueher.weitere_zauber[0].clone(),
    });
    for referenz in frueher
        .weitere_zauber
        .iter()
        .chain(&frueher.spaetere_zauber)
    {
        magie.zauber.push(WertOderWahlgruppe::Wert {
            vergabe: Wertvergabe {
                referenz: referenz.clone(),
                wert: Wertausdruck::Ganzzahl { wert: 6 },
            },
        });
    }
    let merkmale = [Zaubermerkmalart::Beschwoerung, Zaubermerkmalart::Daemonisch];
    p.kataloge
        .zauber
        .get_mut(&KatalogId::neu("neutraler-zauber").unwrap())
        .unwrap()
        .merkmale = merkmale
        .map(|merkmal| Zaubermerkmal {
            merkmal,
            aspekt: None,
        })
        .into();
    regel.elementarschule = Some(Elementarschule {
        verpflichtungen: frueher.verpflichtungen,
        gegenueber: "zuerst Meisterin, danach Schule".into(),
        weitere_zauber: frueher.weitere_zauber,
        selbststudium: merkmale.into(),
    });
    for (jahr, grenze) in [(80, " nach dem Umsturz"), (81, "")] {
        let zeit = h.ausbildungszeit.as_mut().unwrap();
        zeit.abschluss_bf = Some(jahr);
        zeit.vor_schliessung = (jahr == 80).then_some(false);
        let d = projiziere(h.clone(), &p);
        let abschluss = d
            .stammdaten
            .texte
            .iter()
            .find(|f| f.id == "identitaet.ausbildungszeit")
            .unwrap();
        assert_eq!(bekannt(&abschluss.wert), &format!("Neutrale Professionsvariante · Alter Zweig · Abschluss {jahr} BF{grenze} · Spielbeginn 82 BF"));
        assert_eq!(
            bekannt(&d.stammdaten.merkmale[0].name.wert),
            "Neutrales Merkmal (zuerst Meisterin, danach Schule)"
        );
        let zauber = d.zauber.unwrap();
        assert_eq!(zauber.len(), 2);
        let haus = &zauber[0];
        assert!(haus.hauszauber);
        assert_eq!(bekannt(&haus.name.wert), "Neutraler Zauber (Selbststudium)");
        assert_eq!(*bekannt(&haus.wert.wert), 6);
        assert_eq!(*bekannt(&haus.spalte.wert), Steigerungsspalte::C);
        assert_eq!(bekannt(&zauber[1].name.wert), "Neutraler Zauber");
        assert_eq!(*bekannt(&zauber[1].spalte.wert), Steigerungsspalte::C);
    }
}

#[test]
fn konzil_druckt_zweig_lehrjahre_und_getrennte_lebensbereiche_ohne_abschlussdatum() {
    let (mut p, mut h) = zweigprofil();
    p.manifest.schema_version = Schemaversion::V42;
    let basis = KatalogId::neu("neutrale-professionsvariante").unwrap();
    let mut zeit = h.ausbildungszeit.take().unwrap();
    let zweig = p
        .kataloge
        .professionsvariante
        .get_mut(&zeit.profil)
        .unwrap();
    let mut regel = zweig.historische_ausbildung.take().unwrap();
    let daten = regel.gemeinsame_lehre.take().unwrap();
    let druidisch = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Repraesentation,
        id: KatalogId::neu("weitere-repraesentation").unwrap(),
    };
    let zauber = p
        .kataloge
        .zauber
        .get_mut(&KatalogId::neu("weiterer-zauber").unwrap())
        .unwrap();
    zauber.repraesentationen.push(druidisch.clone());
    zauber.verbreitung.push(Zauberverbreitung {
        repraesentation: druidisch.clone(),
        ..zauber.verbreitung[0].clone()
    });
    regel.ab_bf = None;
    regel.schliessung_bf = None;
    regel.uebliche_kulturen = vec![RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Kulturvariante,
        id: p.kataloge.kulturvariante.keys().next().unwrap().clone(),
    }];
    regel.konzil = Some(Konzilslehre {
        ritualunterricht: None,
        mindestjahre: 3,
        uebliche_jahre: 5,
        prinzipientreue: daten.verpflichtungen,
        prinzipien: "Beispielpflicht".into(),
        druidisch,
        hexalogien: vec![],
        druidische_zauber: daten.spaetere_zauber,
        weitere_zauber: daten.weitere_zauber,
        ausgeschlossen: vec![],
        verbotene_merkmale: vec![],
        abgeratene_merkmale: vec![],
    });
    let magie = zweig.magiepaket.take();
    let operationen = std::mem::take(&mut zweig.operationen);
    let schule = p.kataloge.professionsvariante.get_mut(&basis).unwrap();
    schule.historische_ausbildung = Some(regel);
    schule.magiepaket = magie;
    schule.operationen = operationen;
    p.referenzindex
        .professionsvariante
        .get_mut(&basis)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V42);

    let vorlage = KatalogId::neu("neutrales-merkmal").unwrap();
    let id = KatalogId::neu("lebensbereich").unwrap();
    let mut m = p.kataloge.merkmal[&vorlage].clone();
    m.id = id.clone();
    m.anzeig_name = "Fremd".into();
    m.marker.schlechte_eigenschaft = true;
    m.auspraegung = Merkmalsdefinitionauspraegung::Punkte;
    m.punktebereich = Some(Punktebereich {
        minimum: 5,
        maximum: 12,
    });
    let mut index = p.referenzindex.merkmal[&vorlage].clone();
    index.anzeig_name = m.anzeig_name.clone();
    index.ursprungs_schema_version = Some(Schemaversion::V42);
    p.referenzindex.merkmal.insert(id.clone(), index);
    p.kataloge.merkmal.insert(id.clone(), m);
    p.manifest.eintragsanzahlen.merkmal += 1;
    for (stelle, bezug) in [("stadt", "Stadt"), ("land", "Land")] {
        schule.operationen.push(Paketoperation::MerkmalVergeben {
            definition: Merkmalsvergabe {
                id: KatalogId::neu(stelle).unwrap(),
                beschreibung: format!("Fremd ({bezug})"),
                auswahl: Merkmalsauswahl::Fest {
                    merkmal: RegeldatenKatalogreferenz::Aufgeloest {
                        katalogart: Katalogart::Merkmal,
                        id: id.clone(),
                    },
                },
                wert: 6,
                quelle: schule.quelle.clone(),
            },
        });
    }
    zeit.profil = basis;
    zeit.abschluss_bf = None;
    zeit.spielbeginn_bf = None;
    for zusatz in [None, Some(3), Some(7)] {
        zeit.zusaetzliche_lehrjahre = zusatz;
        h.ausbildungszeit = zusatz.map(|_| zeit.clone());
        let d = projiziere(h.clone(), &p).stammdaten;
        let zeile = d
            .texte
            .iter()
            .find(|f| f.id == "identitaet.ausbildungszeit")
            .unwrap();
        assert_eq!(
            bekannt(&zeile.wert),
            &format!(
                "Neutrale Professionsvariante · Alter Zweig · {} zusätzliche Lehrjahre",
                zusatz.unwrap_or(5)
            )
        );
        assert_eq!(d.merkmale.len(), 3);
        for (m, name) in d.merkmale.iter().zip(["Fremd (Land)", "Fremd (Stadt)"]) {
            assert_eq!(bekannt(&m.name.wert), name);
            assert_eq!(m.auspraegung, Merkmalsauspraegung::Integer(6));
        }
        assert_eq!(
            bekannt(&d.merkmale[2].name.wert),
            "Neutrales Merkmal (Beispielpflicht)"
        );
    }
}

#[test]
fn besonderer_besitz_nennt_die_menge_nur_bei_eindeutiger_wahl() {
    let p = paket();
    let mut h = vollstaendiger_held(&p);
    let katalog = referenz(&p, Katalogart::Ausruestung, "neutrales-werkzeug");
    h.ausruestung
        .as_mut()
        .unwrap()
        .besonderer_besitz
        .push(BesondererBesitz::Gegenstand {
            katalog: katalog.clone(),
        });
    let wahl = Paketwahl {
        ursprung: h.auswahlen.as_ref().unwrap().profession.clone().unwrap(),
        wahlgruppen_id: KatalogId::neu("neutrale-profession-besonderer-besitz").unwrap(),
        gewaehlt: vec![katalog],
        punkteverteilung: None,
        sonderfertigkeitsvariante: None,
    };
    for anzahl in 0..=2 {
        let d = projiziere(h.clone(), &p);
        let menge = &d.besitz.besonderer_besitz[0].anzahl.wert;
        if anzahl == 1 {
            assert_eq!(*bekannt(menge), 1);
        } else {
            assert!(matches!(menge, DruckwertDto::Unbekannt { .. }));
        }
        h.auswahlen.as_mut().unwrap().paketwahlen.push(wahl.clone());
    }
}

#[test]
fn grundausruestung_behaelt_einzelstuecke_und_groessere_mengen() {
    for anzahl in [1, 20] {
        let mut p = paket();
        let id = KatalogId::neu("neutrale-profession").unwrap();
        p.manifest.schema_version = Schemaversion::V18;
        p.referenzindex
            .profession
            .get_mut(&id)
            .unwrap()
            .ursprungs_schema_version = Some(Schemaversion::V18);
        let beruf = p.kataloge.profession.get_mut(&id).unwrap();
        beruf.operationen.push(Paketoperation::Grundausruestung {
            definition: Grundausruestung {
                gegenstaende: vec![Grundausruestungsgegenstand {
                    gegenstand: RegeldatenKatalogreferenz::Aufgeloest {
                        katalogart: Katalogart::Ausruestung,
                        id: KatalogId::neu("neutrales-werkzeug").unwrap(),
                    },
                    anzahl,
                    voraussetzungen: Vec::new(),
                }],
                wahlen: Vec::new(),
                quelle: beruf.quelle.clone(),
            },
        });
        let d = projiziere(vollstaendiger_held(&p), &p);
        assert_eq!(d.besitz.startausruestung.len(), 1);
        assert_eq!(
            *bekannt(&d.besitz.startausruestung[0].anzahl.wert),
            u32::from(anzahl)
        );
    }
}

#[test]
fn neutrale_projektion_ist_rein_reproduzierbar_und_rechnet_altwerte_neu() {
    let p = paket();
    let h = vollstaendiger_held(&p);
    let d = projiziere(h, &p);
    assert_eq!(bekannt(&grund(&d, "basis.le").endwert.wert).wert(), 20.0);
    assert_eq!(
        bekannt(
            &d.stammdaten
                .zahlen
                .iter()
                .find(|f| f.id == "erstellungs-ap.start")
                .unwrap()
                .wert
        )
        .wert(),
        500.0
    );
    assert!(d.optionen.ausgabedatum.is_none());
    assert!(d.hintergrund.is_empty());
    assert!(d
        .luecken
        .iter()
        .any(|l| l.feld_id == "ap.gesamt" && l.folgeaufgabe == "DOC-005"));
}

#[test]
fn neuer_entwurf_und_vergiftete_zwischenwerte_erzeugen_keine_zahlen() {
    let p = paket();
    let d = projiziere(
        Heldenentwurf::neu(p.manifest.regelversion.clone(), profil()),
        &p,
    );
    assert!(d.entwurf);
    assert!(matches!(
        grund(&d, "basis.le").endwert.wert,
        DruckwertDto::Unbekannt { .. }
    ));
    let mut h = vollstaendiger_held(&p);
    h.eigenschaften = None;
    h.abgeleitete_werte.as_mut().unwrap().lebensenergie.endwert = Fachzahl::neu(98765.0).unwrap();
    let d = projiziere(h, &p);
    assert!(matches!(
        grund(&d, "basis.le").endwert.wert,
        DruckwertDto::Unbekannt { .. }
    ));
    assert!(!serde_json::to_string(&d).unwrap().contains("98765"));
    assert!(matches!(
        d.stammdaten
            .zahlen
            .iter()
            .find(|f| f.id == "erstellungs-ap.start")
            .unwrap()
            .wert,
        DruckwertDto::Unbekannt { .. }
    ));
}

#[test]
fn nicht_anwendbare_ressourcen_sind_keine_null_und_keine_unbekannten() {
    let p = paket();
    let mut h = vollstaendiger_held(&p);
    h.abgeleitete_werte.as_mut().unwrap().karmaenergie =
        Some(h.abgeleitete_werte.as_ref().unwrap().lebensenergie.clone());
    let d = projiziere(h, &p);
    assert!(matches!(
        grund(&d, "basis.ae").endwert.wert,
        DruckwertDto::NichtAnwendbar { .. }
    ));
    assert!(matches!(
        grund(&d, "basis.ke").endwert.wert,
        DruckwertDto::NichtAnwendbar { .. }
    ));
}

#[test]
fn alle_fuenf_paketabweichungen_blockieren_ohne_mutation() {
    let p = paket();
    let basis = Heldendatei::neu(vollstaendiger_held(&p), &p.manifest).unwrap();
    for (n, erwartet) in [
        Regelpaketfeld::FormatVersion,
        Regelpaketfeld::Regelversion,
        Regelpaketfeld::PaketVersion,
        Regelpaketfeld::SchemaVersion,
        Regelpaketfeld::Pruefsumme,
    ]
    .into_iter()
    .enumerate()
    {
        let mut d = basis.clone();
        if let Heldendateiinhalt::Heldenentwurf { regelpaket: r, .. } = &mut d.inhalt {
            match n {
                0 => r.format_version += 1,
                1 => r.regelversion = Regelversion::neu("anders").unwrap(),
                2 => r.paket_version = Regelpaketversion::neu("anders").unwrap(),
                3 => r.schema_version += 1,
                _ => r.pruefsumme.wert = Sha256Pruefsumme::neu("f".repeat(64)).unwrap(),
            }
        }
        let vorher = d.clone();
        assert_eq!(
            projiziere_heldendokument(&d, &p, &DruckoptionenDto::default()),
            Err(DruckprojektionsfehlerDto::Paketabweichung {
                felder: vec![erwartet]
            })
        );
        assert_eq!(d, vorher);
    }
}

#[test]
fn paketinkonsistenz_ist_fatal_regelverstoss_bleibt_entwurf() {
    let mut p = paket();
    let mut h = vollstaendiger_held(&p);
    h.alter.as_mut().unwrap().wahl = Alterswahl::Frei {
        alter: Fachzahl::neu(1.0).unwrap(),
    };
    let d = projiziere(h.clone(), &p);
    assert!(d.entwurf);
    assert!(!d.hinweise.is_empty());
    assert!(matches!(
        d.stammdaten
            .zahlen
            .iter()
            .find(|f| f.id == "identitaet.alter")
            .unwrap()
            .wert,
        DruckwertDto::Vorlaeufig { .. }
    ));
    p.manifest.eintragsanzahlen.rasse += 1;
    let datei = Heldendatei::neu(h, &p.manifest).unwrap();
    assert!(matches!(
        projiziere_heldendokument(&datei, &p, &DruckoptionenDto::default()),
        Err(DruckprojektionsfehlerDto::AuswertungFehlgeschlagen { .. })
    ));
}

#[test]
fn hintergrund_ist_explizit_und_freitext_bleibt_unveraendert() {
    let p = paket();
    let mut h = vollstaendiger_held(&p);
    let lang = "ÄÖÜ ß <>& # kein Typst-Code\n".repeat(2000);
    h.biografie.as_mut().unwrap().hintergrund = Some(lang.clone());
    let datei = Heldendatei::neu(h, &p.manifest).unwrap();
    assert!(
        projiziere_heldendokument(&datei, &p, &DruckoptionenDto::default())
            .unwrap()
            .hintergrund
            .is_empty()
    );
    let optionen = DruckoptionenDto {
        hintergrund: true,
        ausgabedatum: Some("2026-10-20".into()),
    };
    let d = projiziere_heldendokument(&datei, &p, &optionen).unwrap();
    assert_eq!(d.hintergrund.len(), 1);
    assert_eq!(bekannt(&d.hintergrund[0].wert), &lang);
    assert_eq!(d.optionen, optionen);
}

#[test]
fn basistalent_null_wird_ergaenzt_ohne_inaktive_spezialtalente_zu_erwerben() {
    let mut p = paket();
    let template = p
        .kataloge
        .fertigkeit
        .values()
        .find(|f| matches!(f, Fertigkeitseintrag::Talent { .. }))
        .unwrap()
        .clone();
    for (id, basis) in [("basis-null", true), ("spezial-inaktiv", false)] {
        let mut d = template.clone();
        if let Fertigkeitseintrag::Talent {
            id: i,
            anzeig_name,
            aktivierung,
            ..
        } = &mut d
        {
            *i = KatalogId::neu(id).unwrap();
            *anzeig_name = id.into();
            *aktivierung = if basis {
                Talentaktivierung::Basis
            } else {
                Talentaktivierung::Spezial
            };
        }
        p.referenzindex.fertigkeit.insert(
            d.id().clone(),
            Katalogindexeintrag {
                ursprungs_schema_version: None,
                anzeig_name: id.into(),
                katalogversion: p
                    .referenzindex
                    .fertigkeit
                    .values()
                    .next()
                    .unwrap()
                    .katalogversion
                    .clone(),
                quelle: d.quelle().clone(),
            },
        );
        p.kataloge.fertigkeit.insert(d.id().clone(), d);
        p.manifest.eintragsanzahlen.fertigkeit += 1;
    }
    let h = vollstaendiger_held(&p);
    let d = projiziere(h, &p);
    assert_eq!(
        *bekannt(
            &d.talente
                .iter()
                .find(|t| t.id == "fertigkeit:basis-null")
                .unwrap()
                .wert
                .wert
        ),
        0
    );
    assert!(!d.talente.iter().any(|t| t.id.contains("spezial-inaktiv")));
    let d = projiziere(
        Heldenentwurf::neu(p.manifest.regelversion.clone(), profil()),
        &p,
    );
    assert!(matches!(
        d.talente
            .iter()
            .find(|t| t.id == "fertigkeit:basis-null")
            .unwrap()
            .wert
            .wert,
        DruckwertDto::Unbekannt { .. }
    ));
}

#[test]
fn kampfmodi_und_fehlende_verteilung_bleiben_unterscheidbar() {
    for modus in [
        Kampfmodus::Nahkampf,
        Kampfmodus::Fernkampf,
        Kampfmodus::ReineAttacke,
    ] {
        let mut p = paket();
        let id = KatalogId::neu("neutrales-talent").unwrap();
        let Fertigkeitseintrag::Talent {
            gruppe,
            probe,
            aktivierung,
            ..
        } = p.kataloge.fertigkeit.get_mut(&id).unwrap()
        else {
            panic!("Talentfixture")
        };
        *gruppe = Talentgruppe::Kampf;
        *aktivierung = Talentaktivierung::Basis;
        *probe = Talentprobe::Kampftechnik {
            kampfart: match modus {
                Kampfmodus::Nahkampf => Kampftalentart::BewaffneterNahkampf,
                Kampfmodus::Fernkampf => Kampftalentart::Fernkampf,
                Kampfmodus::ReineAttacke => Kampftalentart::ReineAttacketechnik,
            },
        };
        p.kataloge
            .profession
            .get_mut(&KatalogId::neu("neutrale-profession").unwrap())
            .unwrap()
            .operationen
            .push(Paketoperation::WertAddieren {
                ziel: Wertziel {
                    art: Wertzielart::Talentwert,
                    id: Some(id),
                    eigenschaft: None,
                },
                wert: Wertausdruck::Ganzzahl { wert: 3 },
            });
        let mut h = vollstaendiger_held(&p);
        h.kampfwerte = Some(vec![Kampfwert {
            talent: referenz(&p, Katalogart::Fertigkeit, "neutrales-talent"),
            modus,
            talentwert: 999,
            at_anteil: None,
            pa_anteil: None,
            attacke: Some(999),
            parade: Some(999),
            fernkampf: Some(999),
        }]);
        let d = projiziere(h, &p);
        let k = &d.kampf[0];
        assert_eq!(k.modus, modus);
        if modus == Kampfmodus::Nahkampf {
            assert!(matches!(
                k.talentwert.wert,
                DruckwertDto::Vorlaeufig { wert: 3, .. }
            ));
        } else {
            assert_eq!(*bekannt(&k.talentwert.wert), 3);
        }
        match modus {
            Kampfmodus::Nahkampf => {
                assert!(matches!(k.attacke.wert, DruckwertDto::Unbekannt { .. }))
            }
            Kampfmodus::Fernkampf => {
                assert!(matches!(k.parade.wert, DruckwertDto::NichtAnwendbar { .. }))
            }
            Kampfmodus::ReineAttacke => assert!(matches!(
                k.fernkampf.wert,
                DruckwertDto::NichtAnwendbar { .. }
            )),
        }
        assert!(!serde_json::to_string(k).unwrap().contains("999"));
    }
}

#[test]
fn typisierte_zustaende_verhindern_verdeckte_nullwerte() {
    assert!(serde_json::from_value::<DruckwertDto<i32>>(
        serde_json::json!({"status":"unbekannt","grund":"fehlt","wert":0})
    )
    .is_err());
    assert!(
        serde_json::from_value::<DruckwertDto<i32>>(serde_json::json!({"status":"bekannt"}))
            .is_err()
    );
}

#[test]
fn kampftalent_aus_weiteren_fertigkeiten_erhaelt_echten_fernkampfwert() {
    let mut p = paket();
    let id = KatalogId::neu("neutrales-talent").unwrap();
    let definition = p.kataloge.fertigkeit.get_mut(&id).unwrap();
    let Fertigkeitseintrag::Talent {
        gruppe,
        probe,
        aktivierung,
        ..
    } = definition
    else {
        panic!("Talentfixture")
    };
    *gruppe = Talentgruppe::Kampf;
    *aktivierung = Talentaktivierung::Basis;
    *probe = Talentprobe::Kampftechnik {
        kampfart: Kampftalentart::Fernkampf,
    };
    let mut h = vollstaendiger_held(&p);
    h.talente.as_mut().unwrap().remove(&id);
    h.weitere_fertigkeiten.push(Fertigkeitszustand {
        katalog: referenz(&p, Katalogart::Fertigkeit, "neutrales-talent"),
        art: Fertigkeitsart::Talent,
        basis_talent: true,
        aktiviert: true,
        startwert_aus_paketen: None,
        steigerungen: vec![],
        endwert: 999,
        steigerungsspalte: Steigerungsspalte::B,
        eigenschaftsprobe: vec![],
        begabung: false,
    });
    h.kampfwerte = Some(vec![]);
    let dokument = projiziere(h, &p);
    let kampf = &dokument.kampf[0];
    assert_eq!(*bekannt(&kampf.talentwert.wert), 0);
    assert_eq!(*bekannt(&kampf.fernkampf.wert), 8);
    assert!(matches!(
        kampf.attacke.wert,
        DruckwertDto::NichtAnwendbar { .. }
    ));
}

#[test]
fn doc002_gaben_und_aktivierte_spezialtalente() {
    let mut p = paket();
    let q = p
        .kataloge
        .fertigkeit
        .values()
        .next()
        .unwrap()
        .quelle()
        .clone();
    let id = KatalogId::neu("neutrale-gabe").unwrap();
    p.kataloge.fertigkeit.insert(
        id.clone(),
        Fertigkeitseintrag::Gabe {
            id: id.clone(),
            anzeig_name: "Neutrale Gabe".into(),
            steigerungsspalte: Steigerungsspalte::F,
            eigenschaftsprobe: vec![
                RegelEigenschaft::Mu,
                RegelEigenschaft::In,
                RegelEigenschaft::Ch,
            ],
            basis_talent: false,
            quelle: q.clone(),
        },
    );
    p.referenzindex.fertigkeit.insert(
        id.clone(),
        Katalogindexeintrag {
            ursprungs_schema_version: None,
            anzeig_name: "Neutrale Gabe".into(),
            katalogversion: p
                .referenzindex
                .fertigkeit
                .values()
                .next()
                .unwrap()
                .katalogversion
                .clone(),
            quelle: q,
        },
    );
    p.manifest.eintragsanzahlen.fertigkeit += 1;
    let mut h = vollstaendiger_held(&p);
    h.talente.as_mut().unwrap().insert(
        id,
        Fertigkeitszustand {
            katalog: referenz(&p, Katalogart::Fertigkeit, "neutrale-gabe"),
            art: Fertigkeitsart::Gabe,
            basis_talent: false,
            aktiviert: true,
            startwert_aus_paketen: None,
            steigerungen: vec![],
            endwert: 8765,
            steigerungsspalte: Steigerungsspalte::F,
            eigenschaftsprobe: vec![],
            begabung: false,
        },
    );
    let d = projiziere(h, &p);
    let gabe = d
        .talente
        .iter()
        .find(|t| t.id == "fertigkeit:neutrale-gabe")
        .unwrap();
    assert_eq!(gabe.gruppe, Druckfertigkeitsgruppe::Gaben);
    assert_eq!(gabe.name.id, "gaben.name");
    assert_eq!(gabe.wert.id, "gaben.wert");
    assert_eq!(*bekannt(&gabe.wert.wert), 0);
    assert!(!gabe.probe.herkunft[0].quellen.is_empty());
}

#[test]
fn nicht_erworbene_sonderfertigkeit_wird_nicht_gedruckt() {
    let p = paket();
    let mut h = vollstaendiger_held(&p);
    let (id, d) = p.kataloge.sonderfertigkeit.iter().next().unwrap();
    let i = &p.referenzindex.sonderfertigkeit[id];
    h.sonderfertigkeiten.push(Sonderfertigkeitszustand {
        freie_auspraegung: None,
        katalog: Katalogreferenz::Aufgeloest {
            katalogart: Katalogart::Sonderfertigkeit,
            id: id.clone(),
            anzeig_name: d.anzeig_name.clone(),
            katalogversion: i.katalogversion.clone(),
            quelle: i.quelle.clone(),
        },
        instanz_id: InstanzId::neu("nicht-erworben").unwrap(),
        variante: None,
        lernbeleg: None,
        herkunft: Sonderfertigkeitsherkunft::Gekauft,
        zahlungswaehrung: Zahlungswaehrung::Ap,
        listenpreis_ap: None,
        rabattquellen: vec![],
        effektive_ap_kosten: 0,
        effektive_gp_kosten: None,
        verbreitung: Verbreitung::Fest(1),
        voraussetzungen_erfuellt: true,
        erworben: false,
        einsetzbar: true,
    });
    assert!(!projiziere(h.clone(), &p)
        .stammdaten
        .sonderfertigkeiten
        .iter()
        .any(|s| s.id == "nicht-erworben"));
    h.sonderfertigkeiten.last_mut().unwrap().erworben = true;
    h.sonderfertigkeiten.last_mut().unwrap().freie_auspraegung = Some("Nordbezirk".into());
    let druck = projiziere(h, &p);
    let sf = druck
        .stammdaten
        .sonderfertigkeiten
        .iter()
        .find(|s| s.id == "nicht-erworben")
        .unwrap();
    assert_eq!(bekannt(&sf.variante.as_ref().unwrap().wert), "Nordbezirk");
}

#[test]
fn altbestand_bleibt_unveraendert_und_wird_nicht_umgedeutet() {
    let p = paket();
    let altbestand = HldAltbestand {
        id: serde_json::from_str("\"hld-neutral\"").unwrap(),
        herkunft: HldHerkunft {
            archivdateiname: "neutral.hld".into(),
            archiv_pruefsumme: serde_json::from_str(&format!("\"{}\"", "0".repeat(64))).unwrap(),
            eintragsname: "held.xml".into(),
            eintrag_pruefsumme: serde_json::from_str(&format!("\"{}\"", "1".repeat(64))).unwrap(),
            xml_version: Some("5.5.3".into()),
            legacy_key: "neutral".into(),
            regelsysteme: vec!["DSA 4.1".into()],
        },
        xml_baum: XmlKnoten {
            id: "xml-root".into(),
            inhalt: XmlKnoteninhalt::Element {
                name: XmlName {
                    lokal: "held".into(),
                    namensraum: None,
                },
                attribute: vec![],
                kinder: vec![],
            },
        },
        bereiche: vec![],
        importbericht: vec![],
    };
    let datei = Heldendatei::aus_hld_altbestand(altbestand);
    let vorher = datei.clone();
    assert_eq!(
        projiziere_heldendokument(&datei, &p, &DruckoptionenDto::default()),
        Err(DruckprojektionsfehlerDto::AltbestandNichtUnterstuetzt)
    );
    assert_eq!(vorher, datei);
}

#[test]
fn ungeordnete_eigenschaftseingaben_aendern_keine_feldfolge() {
    let p = paket();
    let h = vollstaendiger_held(&p);
    let mut umgeordnet = h.clone();
    umgeordnet.eigenschaften = Some(h.eigenschaften.clone().unwrap().into_iter().rev().collect());
    assert_eq!(projiziere(h, &p), projiziere(umgeordnet, &p));
}

#[test]
fn fehlende_altersreferenz_liefert_keinen_ersatzwert() {
    let p = paket();
    let mut h = vollstaendiger_held(&p);
    h.alter.as_mut().unwrap().grundgruppe = Katalogreferenz::Ausstehend {
        katalogart: Katalogart::Altersgrundgruppe,
        erwartete_id: None,
        anzeig_name: "Fehlend".into(),
        grund: AusstehenderReferenzgrund::KatalogeintragFehlt,
        detail: None,
        quelle: None,
    };
    let d = projiziere(h, &p);
    assert!(matches!(
        d.stammdaten
            .zahlen
            .iter()
            .find(|f| f.id == "identitaet.alter")
            .unwrap()
            .wert,
        DruckwertDto::Unbekannt { .. }
    ));
}

#[test]
fn beanstandeter_talentwert_kennzeichnet_auch_den_fernkampfwert() {
    let mut p = paket();
    let id = KatalogId::neu("neutrales-talent").unwrap();
    if let Fertigkeitseintrag::Talent { gruppe, probe, .. } =
        p.kataloge.fertigkeit.get_mut(&id).unwrap()
    {
        *gruppe = Talentgruppe::Kampf;
        *probe = Talentprobe::Kampftechnik {
            kampfart: Kampftalentart::Fernkampf,
        };
    }
    let mut h = vollstaendiger_held(&p);
    let q = p.kataloge.fertigkeit[&id].quelle().clone();
    h.talente.as_mut().unwrap().insert(
        id,
        Fertigkeitszustand {
            katalog: referenz(&p, Katalogart::Fertigkeit, "neutrales-talent"),
            art: Fertigkeitsart::Talent,
            basis_talent: true,
            aktiviert: true,
            startwert_aus_paketen: None,
            steigerungen: vec![Steigerung {
                von: None,
                auf: 21,
                ap_kosten: 0,
                grund: Steigerungsgrund::Wertsteigerung,
                quelle: q,
            }],
            endwert: 0,
            steigerungsspalte: Steigerungsspalte::B,
            eigenschaftsprobe: vec![],
            begabung: false,
        },
    );
    let d = projiziere(h, &p);
    assert!(matches!(
        d.talente
            .iter()
            .find(|t| t.id == "fertigkeit:neutrales-talent")
            .unwrap()
            .wert
            .wert,
        DruckwertDto::Vorlaeufig { .. }
    ));
    assert!(matches!(
        d.kampf[0].fernkampf.wert,
        DruckwertDto::Vorlaeufig { .. }
    ));
}
