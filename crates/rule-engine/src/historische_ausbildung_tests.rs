use super::professionszauber_tests::{aus, grundlage, id};
use super::*;

fn schule() -> (Regelpaket, Heldenentwurf) {
    let (mut p, mut h) = grundlage();
    p.manifest.schema_version = Schemaversion::V37;
    let prof = id("neutrale-profession");
    p.referenzindex
        .profession
        .get_mut(&prof)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V37);
    let e = p.kataloge.profession.get_mut(&prof).unwrap();
    e.historische_ausbildung = Some(HistorischeAusbildung {
        regulaere_lehre: None,
        schulordnung: None,
        konzil: None,
        elementarschule: None,
        gemeinsame_lehre: None,
        schmerzschule: None,
        wandelschule: None,
        ab_bf: Some(40),
        schliessung_bf: Some(80),
        ereignis: "Schließung".into(),
        hinweis: "Testschule".into(),
        uebliche_kulturen: vec![RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Kultur,
            id: id("neutrale-kultur"),
        }],
        lehrangebot: Some(Lehrangebot {
            repraesentation: e
                .magiepaket
                .as_ref()
                .unwrap()
                .repraesentation
                .clone()
                .unwrap(),
            ab_verbreitung: 5,
            ausgeschlossen: vec![],
            gilde_ab_bf: None,
            gildenzauber: vec![],
            hinweis: "Lehre".into(),
        }),
    });
    h.ausbildungszeit = Some(Ausbildungszeit {
        hexalogien_anwenden: None,
        zusaetzliche_lehrjahre: None,
        schmerzschule: None,
        wandelschule: None,
        profil: prof,
        abschluss_bf: Some(70),
        spielbeginn_bf: Some(85),
        vor_schliessung: None,
        aufnahme: None,
        zusatzzauber: vec![],
    });
    (p, h)
}

#[test]
fn historische_daten_brauchen_zeitfenster_passende_verweise_und_schema() {
    let (p, _) = schule();
    let defekt = |p: &Regelpaket| {
        pruefe_regeldaten(p)
            .iter()
            .any(|e| e.code.as_str() == "HISTORISCHE_AUSBILDUNG_UNGUELTIG")
    };
    assert!(!defekt(&p));
    for n in 0..10 {
        let mut p = p.clone();
        let prof = id("neutrale-profession");
        let r = p
            .kataloge
            .profession
            .get_mut(&prof)
            .unwrap()
            .historische_ausbildung
            .as_mut()
            .unwrap();
        let l = r.lehrangebot.as_mut().unwrap();
        match n {
            0 => p.manifest.schema_version = Schemaversion::V36,
            1 => {
                p.referenzindex
                    .profession
                    .get_mut(&prof)
                    .unwrap()
                    .ursprungs_schema_version = None
            }
            2 => r.ab_bf = Some(81),
            3 => r.ereignis = " ".into(),
            4 => r.uebliche_kulturen.clear(),
            5 => r.uebliche_kulturen.push(r.uebliche_kulturen[0].clone()),
            6 => l.ab_verbreitung = 0,
            7 => l.ausgeschlossen.push(l.repraesentation.clone()),
            8 => l.gilde_ab_bf = Some(65),
            _ => l.repraesentation = r.uebliche_kulturen[0].clone(),
        }
        assert!(defekt(&p), "Fall {n}");
    }
}

fn zweigschule() -> (Regelpaket, Heldenentwurf, Paketoperation) {
    let (mut p, h) = schule();
    let prof = id("neutrale-profession");
    let nachteil = id("neutrales-merkmal");
    p.manifest.schema_version = Schemaversion::V40;
    p.referenzindex
        .profession
        .get_mut(&prof)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V40);
    p.kataloge.merkmal.get_mut(&nachteil).unwrap().art = Merkmalsart::Nachteil;
    let bindung = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Merkmal,
        id: nachteil,
    };
    let formel = |name: &str| RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Zauber,
        id: id(name),
    };
    for name in ["gleichzeitig", "spaeter"] {
        let mut z = p.kataloge.zauber[&id("neutraler-zauber")].clone();
        z.id = id(name);
        z.eigenschaftsprobe = Some([Zauberprobeneigenschaft::Mu; 3]);
        p.kataloge.zauber.insert(id(name), z);
        p.manifest.eintragsanzahlen.zauber += 1;
        let eintrag = p.referenzindex.zauber[&id("neutraler-zauber")].clone();
        p.referenzindex.zauber.insert(id(name), eintrag);
    }
    let e = p.kataloge.profession.get_mut(&prof).unwrap();
    let vergabe = Paketoperation::ReferenzHinzufuegen {
        ziel: Sammlungsziel::Nachteile,
        referenz: bindung.clone(),
    };
    e.operationen.push(vergabe.clone());
    e.historische_ausbildung.as_mut().unwrap().gemeinsame_lehre = Some(GemeinsameLehre {
        kreisunterricht: None,
        verpflichtungen: bindung,
        gegenueber: "Lehrgemeinschaft".into(),
        weitere_zauber: vec![formel("gleichzeitig")],
        spaetere_zauber: vec![formel("spaeter")],
    });
    (p, h, vergabe)
}
fn defekt(p: &Regelpaket) -> bool {
    pruefe_regeldaten(p)
        .iter()
        .any(|e| e.code.as_str() == "HISTORISCHE_AUSBILDUNG_UNGUELTIG")
}

#[test]
fn gemeinsamer_unterricht_prueft_widerspruch_vor_dem_grenzjahr() {
    let (p, mut h, _) = zweigschule();
    let widerspruch = |h: &Heldenentwurf| {
        aus(h, &p)
            .pruefergebnisse
            .iter()
            .any(|e| e.code.as_str() == "AUSBILDUNGSZEIT_UNGUELTIG")
    };
    assert!(!widerspruch(&h));
    h.ausbildungszeit.as_mut().unwrap().vor_schliessung = Some(false);
    assert!(widerspruch(&h));
}

#[test]
fn gemeinsame_lehre_braucht_getrennte_formeln_und_eine_eindeutige_verpflichtung() {
    let (p, _, vergabe) = zweigschule();
    let prof = id("neutrale-profession");
    let formel = |name: &str| RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Zauber,
        id: id(name),
    };
    assert!(!defekt(&p));
    for n in 0..10 {
        let mut p = p.clone();
        let e = p.kataloge.profession.get_mut(&prof).unwrap();
        let r = e.historische_ausbildung.as_mut().unwrap();
        let g = r.gemeinsame_lehre.as_mut().unwrap();
        match n {
            0 => p.manifest.schema_version = Schemaversion::V39,
            1 => {
                p.referenzindex
                    .profession
                    .get_mut(&prof)
                    .unwrap()
                    .ursprungs_schema_version = Some(Schemaversion::V39)
            }
            2 => g.gegenueber.clear(),
            3 => g.weitere_zauber.push(formel("spaeter")),
            4 => g.spaetere_zauber.clear(),
            5 => e.operationen.push(vergabe.clone()),
            6 => {
                e.operationen.pop();
            }
            7 => {
                p.kataloge
                    .zauber
                    .get_mut(&id("gleichzeitig"))
                    .unwrap()
                    .eigenschaftsprobe = None
            }
            8 => p
                .kataloge
                .zauber
                .get_mut(&id("spaeter"))
                .unwrap()
                .repraesentationen
                .clear(),
            _ => r.lehrangebot = None,
        }
        assert!(defekt(&p), "Fall {n}");
    }
}

fn elementar() -> (Regelpaket, Heldenentwurf) {
    let (mut p, mut h, _) = zweigschule();
    let prof = id("neutrale-profession");
    p.manifest.schema_version = Schemaversion::V41;
    p.referenzindex
        .profession
        .get_mut(&prof)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V41);
    let r = p
        .kataloge
        .profession
        .get_mut(&prof)
        .unwrap()
        .historische_ausbildung
        .as_mut()
        .unwrap();
    let alt = r.gemeinsame_lehre.take().unwrap();
    r.ab_bf = r.schliessung_bf;
    r.elementarschule = Some(Elementarschule {
        verpflichtungen: alt.verpflichtungen,
        gegenueber: alt.gegenueber,
        weitere_zauber: alt.weitere_zauber,
        selbststudium: vec![Zaubermerkmalart::Beschwoerung, Zaubermerkmalart::Daemonisch],
    });
    h.ausbildungszeit.as_mut().unwrap().abschluss_bf = Some(81);
    (p, h)
}

#[test]
fn neuer_lehrplan_verwirft_einen_spaeteren_abschluss_mit_vermerk_vor_dem_umsturz() {
    let (p, mut h) = elementar();
    for (lage, fehler) in [(None, false), (Some(false), false), (Some(true), true)] {
        h.ausbildungszeit.as_mut().unwrap().vor_schliessung = lage;
        assert_eq!(
            aus(&h, &p)
                .pruefergebnisse
                .iter()
                .any(|e| e.code.as_str() == "AUSBILDUNGSZEIT_UNGUELTIG"),
            fehler
        );
    }
}

#[test]
fn neuer_lehrplan_benoetigt_zeitbezug_und_eindeutige_lehrbedingungen() {
    let (p, _) = elementar();
    assert!(!defekt(&p));
    let prof = id("neutrale-profession");
    for i in 0..10 {
        let mut p = p.clone();
        let e = p.kataloge.profession.get_mut(&prof).unwrap();
        let r = e.historische_ausbildung.as_mut().unwrap();
        let s = r.elementarschule.as_mut().unwrap();
        match i {
            0 => p.manifest.schema_version = Schemaversion::V40,
            1 => {
                p.referenzindex
                    .profession
                    .get_mut(&prof)
                    .unwrap()
                    .ursprungs_schema_version = Some(Schemaversion::V40)
            }
            2 => r.ab_bf = Some(79),
            3 => s.selbststudium.clear(),
            4 => s.selbststudium.push(s.selbststudium[0]),
            5 => s.weitere_zauber.clear(),
            6 => s.gegenueber.clear(),
            7 => e.operationen.clear(),
            8 => r.lehrangebot = None,
            _ => s.weitere_zauber.push(s.weitere_zauber[0].clone()),
        }
        assert!(defekt(&p), "Fall {i}");
    }
}

#[test]
fn selbststudium_beruecksichtigt_den_hauszauberrabatt_und_zaehlt_nur_einmal() {
    use Zaubermerkmalart::*;
    let (mut p, h) = elementar();
    let id = id("neutraler-zauber");
    let z = p.kataloge.zauber.get_mut(&id).unwrap();
    z.komplexitaet = Some(Zauberkomplexitaet::D);
    z.eigenschaftsprobe = Some([Zauberprobeneigenschaft::Mu; 3]);
    for (arten, spalte) in [
        (vec![Herbeirufung], Steigerungsspalte::C),
        (vec![Daemonisch], Steigerungsspalte::D),
        (vec![Beschwoerung], Steigerungsspalte::D),
        (vec![Daemonisch, Beschwoerung], Steigerungsspalte::D),
    ] {
        p.kataloge.zauber.get_mut(&id).unwrap().merkmale = arten
            .into_iter()
            .map(|merkmal| Zaubermerkmal {
                merkmal,
                aspekt: None,
            })
            .collect();
        let t = aus(&h, &p);
        let formel = &t.zauber.as_ref().unwrap()[&id];
        assert!(formel.hauszauber);
        assert_eq!(formel.effektive_steigerungsspalte, spalte);
        assert_eq!(formel.endwert, 5);
        assert_eq!(
            im_selbststudium(&t, &p, &id),
            spalte == Steigerungsspalte::D
        );
    }
}

#[test]
fn abschluss_vor_dem_ereignis_und_spaeterer_spielbeginn() {
    let (p, mut h) = schule();
    let a = aus(&h, &p);
    assert_eq!(a, aus(&a, &p));
    let alter = |h: &Heldenentwurf| h.alter.as_ref().unwrap().endalter.wert();
    h.ausbildungszeit.as_mut().unwrap().spielbeginn_bf = Some(70);
    assert_eq!(alter(&a), alter(&aus(&h, &p)) + 15.);
    let hat = |h: &Heldenentwurf, code: &str| {
        aus(h, &p)
            .pruefergebnisse
            .iter()
            .any(|m| m.code.as_str() == code)
    };
    for (jahr, vor, fehler) in [
        (39, None, "UNBELEGT"),
        (80, None, "FEHLT"),
        (80, Some(false), "UNGUELTIG"),
        (81, Some(true), "UNGUELTIG"),
    ] {
        let t = h.ausbildungszeit.as_mut().unwrap();
        t.abschluss_bf = Some(jahr);
        t.spielbeginn_bf = Some(90);
        t.vor_schliessung = vor;
        assert!(hat(&h, &format!("AUSBILDUNGSZEIT_{fehler}")));
    }
    h.ausbildungszeit.as_mut().unwrap().abschluss_bf = Some(80);
    assert!(!aus(&h, &p)
        .pruefergebnisse
        .iter()
        .any(|m| m.code.as_str().starts_with("AUSBILDUNGSZEIT_")));
    h.ausbildungszeit.as_mut().unwrap().profil = id("andere");
    assert!(hat(&h, "AUSBILDUNGSZEIT_PROFIL"));
    h.ausbildungszeit = None;
    assert!(hat(&h, "AUSBILDUNGSZEIT_FEHLT"));
}

#[test]
fn zaubermaximum_beruecksichtigt_die_tatsaechliche_probe() {
    let (mut p, mut h) = schule();
    let name = id("neutraler-zauber");
    p.kataloge.zauber.get_mut(&name).unwrap().eigenschaftsprobe =
        Some([Zauberprobeneigenschaft::Mu; 3]);
    h = aus(&h, &p);
    let quelle = p.kataloge.zauber[&name].quelle.clone();
    let mu = h.eigenschaften.as_ref().unwrap()[&Eigenschaft::Mut]
        .endwert
        .wert() as i32;
    for (begabung, bonus, fehler) in [
        (false, 3, false),
        (false, 4, true),
        (true, 5, false),
        (true, 6, true),
    ] {
        let z = h.zauber.as_mut().unwrap().get_mut(&name).unwrap();
        z.begabung_zauber = begabung;
        z.steigerungen = vec![Steigerung {
            von: Some(5),
            auf: mu + bonus,
            ap_kosten: 0,
            grund: Steigerungsgrund::Wertsteigerung,
            quelle: quelle.clone(),
        }];
        assert_eq!(
            aus(&h, &p)
                .pruefergebnisse
                .iter()
                .any(|e| e.code.as_str() == "FERTIGKEITSWERT_UEBER_MAXIMUM"
                    && e.pfad.as_str() == "/zauber/neutraler-zauber/endwert"),
            fehler
        );
    }
}

fn schmerzschule() -> (Regelpaket, Heldenentwurf) {
    let (mut p, mut h) = schule();
    p.manifest.schema_version = Schemaversion::V39;
    let prof = id("neutrale-profession");
    p.referenzindex
        .profession
        .get_mut(&prof)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V39);
    let r = p
        .kataloge
        .profession
        .get_mut(&prof)
        .unwrap()
        .historische_ausbildung
        .as_mut()
        .unwrap();
    r.uebliche_kulturen.clear();
    let bindung = |katalogart, name: &str| RegeldatenKatalogreferenz::Aufgeloest {
        katalogart,
        id: id(name),
    };
    r.schmerzschule = Some(Schmerzschule {
        ordnung: None,
        gesuchter_nachteil: bindung(Katalogart::Merkmal, "schulnachteil"),
        gebiet: "Testgebiet".into(),
        eroeffnung: "Herbst".into(),
        kanon: bindung(Katalogart::Repraesentation, "zweite-tradition"),
        weitere_zauber: vec![bindung(Katalogart::Zauber, "zusatz")],
        gildenpflicht: vec![bindung(Katalogart::Zauber, "gilde")],
    });
    h.ausbildungszeit.as_mut().unwrap().schmerzschule = Some(Schmerzschulwahl {
        weg: Some(Schulabschlussweg::PrivateVorbildung),
        kult_aufgeschlossen: Some(true),
        skrupellos: Some(true),
        gruppe_geeignet: Some(true),
        ..Default::default()
    });
    (p, h)
}

#[test]
fn kurze_schulzeit_trennt_abschlussweg_und_zeitpunkt() {
    use Schulabschlussweg::*;
    let (p, h) = schmerzschule();
    let r = p.kataloge.profession[&id("neutrale-profession")]
        .historische_ausbildung
        .as_ref()
        .unwrap();
    let s = r.schmerzschule.as_ref().unwrap();
    for (jahr, weg, ab, vor, lehrer, ok) in [
        (40, PrivateVorbildung, None, None, None, false),
        (40, PrivateVorbildung, Some(false), None, None, false),
        (40, PrivateVorbildung, Some(true), None, None, true),
        (79, PrivateVorbildung, None, None, None, true),
        (79, NachFlucht, None, None, Some("Name"), false),
        (80, PrivateVorbildung, None, Some(true), None, true),
        (80, PrivateVorbildung, None, Some(false), None, false),
        (80, NachFlucht, None, Some(true), Some("Name"), false),
        (80, NachFlucht, None, Some(false), Some("Name"), true),
        (81, NachFlucht, None, None, Some(" "), false),
        (81, NachFlucht, None, None, Some("Name"), true),
        (81, PrivateVorbildung, None, None, None, false),
    ] {
        let mut t = h.ausbildungszeit.clone().unwrap();
        t.vor_schliessung = vor;
        t.abschluss_bf = Some(jahr);
        let w = t.schmerzschule.as_mut().unwrap();
        w.weg = Some(weg);
        w.nach_eroeffnung = ab;
        w.lehrmeister = lehrer.map(str::to_owned);
        assert_eq!(
            crate::schmerzschule::pruefe_weg(s, r, &t, jahr).is_ok(),
            ok,
            "{t:?}"
        );
    }
}

#[test]
fn persoenliche_angaben_sind_erforderlich_und_profilgebunden() {
    let (p, h) = schmerzschule();
    let mut r = p.kataloge.profession[&id("neutrale-profession")]
        .historische_ausbildung
        .clone()
        .unwrap();
    let mut t = h.ausbildungszeit.unwrap();
    let code = |t: &Ausbildungszeit, r: &HistorischeAusbildung| {
        crate::schmerzschule::eignung(Some(t), r).map(|a| a.0)
    };
    assert_eq!(code(&t, &r), None);
    t.schmerzschule.as_mut().unwrap().gruppe_geeignet = None;
    assert_eq!(code(&t, &r), Some("SCHMERZSCHULE_WAHL_FEHLT"));
    t.schmerzschule.as_mut().unwrap().skrupellos = Some(false);
    assert_eq!(code(&t, &r), Some("SCHMERZSCHULE_VORAUSSETZUNG"));
    r.schmerzschule = None;
    assert_eq!(code(&t, &r), Some("AUSBILDUNGSZEIT_PROFIL"));
}

#[test]
fn wundschwelle_verlangt_eindeutige_wirkung_und_passendes_schema() {
    let (mut p, _) = grundlage();
    let key = id("neutrales-merkmal");
    let effekt = Merkmalswirkung::Wundschwellenmodifikator { wert: 2 };
    let m = p.kataloge.merkmal.get_mut(&key).unwrap();
    m.auspraegung = Merkmalsdefinitionauspraegung::Binaer;
    m.wirkungen = vec![effekt.clone()];
    let fehler = |p: &Regelpaket| {
        pruefe_regeldaten(p)
            .iter()
            .any(|e| e.code.as_str() == "WUNDSCHWELLE_UNGUELTIG")
    };
    assert!(fehler(&p));
    p.manifest.schema_version = Schemaversion::V51;
    assert!(fehler(&p));
    p.referenzindex
        .merkmal
        .get_mut(&key)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V51);
    assert!(!fehler(&p));
    p.kataloge
        .merkmal
        .get_mut(&key)
        .unwrap()
        .wirkungen
        .push(effekt);
    assert!(fehler(&p));
}

#[test]
fn basisbonus_braucht_ein_punktmerkmal_und_eindeutige_positive_werte() {
    let (mut p, _) = grundlage();
    let key = id("neutrales-merkmal");
    let au = Merkmalswirkung::AusdauerProPunkt {
        wert: 2,
        erschoepfung_ab: 2,
    };
    let le = Merkmalswirkung::LebensenergieProPunkt { wert: 1 };
    let m = p.kataloge.merkmal.get_mut(&key).unwrap();
    m.art = Merkmalsart::Vorteil;
    m.auspraegung = Merkmalsdefinitionauspraegung::Punkte;
    m.wirkungen = vec![au.clone()];
    let fehler = |p: &Regelpaket| {
        pruefe_regeldaten(p)
            .iter()
            .any(|e| e.code.as_str() == "BASISBONUS_UNGUELTIG")
    };
    p.manifest.schema_version = Schemaversion::V75;
    assert!(fehler(&p));
    p.referenzindex
        .merkmal
        .get_mut(&key)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V75);
    assert!(!fehler(&p));
    for wirkungen in [
        vec![au, le.clone()],
        vec![Merkmalswirkung::LebensenergieProPunkt { wert: 0 }],
        vec![Merkmalswirkung::AusdauerProPunkt {
            wert: 2,
            erschoepfung_ab: 0,
        }],
    ] {
        p.kataloge.merkmal.get_mut(&key).unwrap().wirkungen = wirkungen;
        assert!(fehler(&p));
    }
    p.kataloge.merkmal.get_mut(&key).unwrap().wirkungen = vec![le];
    assert!(!fehler(&p));
    p.kataloge.merkmal.get_mut(&key).unwrap().art = Merkmalsart::Nachteil;
    assert!(fehler(&p));
}

#[test]
fn pa_basis_aus_dem_aktuellen_entwurf_ist_bereits_vor_dem_grundwertschritt_verfuegbar() {
    let (mut p, mut h) = grundlage();
    p.manifest.schema_version = Schemaversion::V75;
    let sf = id("neutrale-sonderfertigkeit");
    p.kataloge
        .sonderfertigkeit
        .get_mut(&sf)
        .unwrap()
        .voraussetzungen = vec![Bedingung::Vergleich {
        links: Wertausdruck::PaBasis,
        operator: Vergleichsoperator::Mindestens,
        rechts: Wertausdruck::Ganzzahl { wert: 8 },
    }];
    h.abgeleitete_werte = None;
    let mut a = Auswertung::neu(h);
    a.fuege_automatische_sf_hinzu(
        &RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Sonderfertigkeit,
            id: sf.clone(),
        },
        Sonderfertigkeitsherkunft::Profession,
        &p,
    );
    for (kk, aktiv) in [(11, false), (12, true), (11, false)] {
        for (eig, wert) in [
            (Eigenschaft::Intuition, 14),
            (Eigenschaft::Gewandtheit, 12),
            (Eigenschaft::Koerperkraft, kk),
        ] {
            a.held
                .eigenschaften
                .as_mut()
                .unwrap()
                .get_mut(&eig)
                .unwrap()
                .endwert = Fachzahl::neu(f64::from(wert)).unwrap();
        }
        let mut neu = Auswertung::neu(a.held.clone());
        neu.werte_sonderfertigkeiten_aus(&p);
        assert!(neu.held.abgeleitete_werte.is_none());
        let zustand = neu
            .held
            .sonderfertigkeiten
            .iter()
            .find(|s| heldenreferenz_id(&s.katalog) == Some(&sf))
            .unwrap();
        assert_eq!(zustand.einsetzbar, aktiv);
    }
}
