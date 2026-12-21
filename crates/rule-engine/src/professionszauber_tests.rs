use super::*;
pub(super) fn id(name: &str) -> KatalogId {
    KatalogId::neu(name).unwrap()
}
pub(super) fn grundlage() -> (Regelpaket, Heldenentwurf) {
    let mut p = paket();
    p.manifest.schema_version = Schemaversion::V32;
    let h = vollstaendiger_held(&p);
    let spruch = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Zauber,
        id: id("neutraler-zauber"),
    };
    p.kataloge
        .profession
        .get_mut(&id("neutrale-profession"))
        .unwrap()
        .magiepaket = Some(ProfessionsMagiepaket {
        akademielehre: None,
        fremdzauber: vec![],
        magiestatus: Some(Magiestatus::Vollzauberer),
        asp_modifikation: None,
        repraesentation: Some(RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Repraesentation,
            id: id("neutrale-repraesentation"),
        }),
        ritualkenntnis: None,
        merkmale: vec![],
        hauszauber: vec![ReferenzOderWahlgruppe::Referenz {
            referenz: spruch.clone(),
        }],
        zauber: vec![WertOderWahlgruppe::Wert {
            vergabe: Wertvergabe {
                referenz: spruch,
                wert: Wertausdruck::Ganzzahl { wert: 5 },
            },
        }],
        verbilligte_zauber: vec![],
        sonderfertigkeiten: vec![],
    });
    (p, h)
}
fn magie(p: &mut Regelpaket) -> &mut ProfessionsMagiepaket {
    p.kataloge
        .profession
        .get_mut(&id("neutrale-profession"))
        .unwrap()
        .magiepaket
        .as_mut()
        .unwrap()
}
pub(super) fn aus(h: &Heldenentwurf, p: &Regelpaket) -> Heldenentwurf {
    werte_heldenentwurf_aus(h, p).unwrap()
}
#[test]
fn startwert_markierung_und_wechsel() {
    let (mut p, h) = grundlage();
    let a = aus(&h, &p);
    let z = &a.zauber.as_ref().unwrap()[&id("neutraler-zauber")];
    assert_eq!(z.startwert_aus_paketen, Some(5));
    assert_eq!(z.endwert, 5);
    assert_eq!(z.effektive_steigerungsspalte, Steigerungsspalte::B);
    assert!(z.hauszauber && z.aktiviert && z.eigene_repraesentation);
    assert_eq!(a, aus(&a, &p));
    magie(&mut p).hauszauber.clear();
    let b = aus(&a, &p);
    let z = &b.zauber.as_ref().unwrap()[&id("neutraler-zauber")];
    assert!(!z.hauszauber);
    assert_eq!(z.effektive_steigerungsspalte, Steigerungsspalte::C);
    magie(&mut p).zauber.clear();
    assert!(aus(&b, &p).zauber.is_none_or(|z| z.is_empty()));
}
#[test]
fn alte_listen_ohne_repraesentation_bleiben_ohne_vergaben() {
    let (mut p, h) = grundlage();
    magie(&mut p).repraesentation = None;
    assert!(aus(&h, &p).zauber.is_none_or(|z| z.is_empty()));
}
#[test]
fn hauszauberwahl_nur_einmal_und_nur_aus_erlaubten_zaubern() {
    let (mut p, mut h) = grundlage();
    let g = Wahlgruppe {
        id: id("spruchwahl"),
        minimum: 1,
        maximum: 1,
        verschieden: true,
        ausschluss_wahlgruppen: Default::default(),
        ausgeschlossene_optionen: Default::default(),
        optionen: vec![RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Zauber,
            id: id("neutraler-zauber"),
        }],
        wert_je_wahl: Wertausdruck::Ganzzahl { wert: 3 },
        punktebudget: None,
        maximum_pro_option: None,
        ziel_muss_aktiv_sein: false,
    };
    magie(&mut p).hauszauber = vec![ReferenzOderWahlgruppe::Wahl { gruppe: g.clone() }];
    magie(&mut p).zauber = vec![WertOderWahlgruppe::Wahl { gruppe: g.clone() }];
    let offen = aus(&h, &p);
    assert!(offen.zauber.is_none_or(|z| z.is_empty()));
    assert_eq!(
        offen
            .pruefergebnisse
            .iter()
            .filter(|e| e.code.as_str() == "PROFESSION_WAHL_UNVOLLSTAENDIG")
            .count(),
        1
    );
    h.auswahlen.as_mut().unwrap().paketwahlen.push(Paketwahl {
        ursprung: referenz(&p, Katalogart::Profession, "neutrale-profession"),
        wahlgruppen_id: g.id,
        gewaehlt: vec![referenz(&p, Katalogart::Rasse, "neutrale-rasse")],
        punkteverteilung: None,
        sonderfertigkeitsvariante: None,
    });
    assert!(aus(&h, &p).zauber.is_none_or(|z| z.is_empty()));
    h.auswahlen
        .as_mut()
        .unwrap()
        .paketwahlen
        .last_mut()
        .unwrap()
        .gewaehlt = vec![referenz(&p, Katalogart::Zauber, "neutraler-zauber")];
    let a = aus(&h, &p);
    let z = &a.zauber.as_ref().unwrap()[&id("neutraler-zauber")];
    assert_eq!(z.endwert, 3);
    assert!(z.hauszauber);
}

#[test]
fn eigene_steigerung_bleibt_erhalten_und_braucht_aktive_grundlage() {
    let (mut p, h) = grundlage();
    let mut a = aus(&h, &p);
    let s = id("neutraler-zauber");
    a.zauber
        .as_mut()
        .unwrap()
        .get_mut(&s)
        .unwrap()
        .steigerungen
        .push(Steigerung {
            von: Some(5),
            auf: 6,
            ap_kosten: 0,
            grund: Steigerungsgrund::Wertsteigerung,
            quelle: quelle_fuer(TALENT_REGEL),
        });
    let b = aus(&a, &p);
    let z = &b.zauber.as_ref().unwrap()[&s];
    assert_eq!(z.endwert, 6);
    assert_eq!(
        z.steigerungen[0].ap_kosten,
        steigerungskosten(6, Steigerungsspalte::B).unwrap()
    );
    assert_eq!(b, aus(&b, &p));
    magie(&mut p).zauber.clear();
    magie(&mut p).hauszauber.clear();
    let ausgesetzt = aus(&b, &p);
    let z = &ausgesetzt.zauber.as_ref().unwrap()[&s];
    assert!(!z.aktiviert && !z.hauszauber);
    assert_eq!(z.steigerungen.len(), 1);
    assert_eq!(z.steigerungen[0].ap_kosten, 0);
    assert!(ausgesetzt
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "ZAUBER_AKTIVIERUNG_FEHLT"));
    assert_eq!(ausgesetzt, aus(&ausgesetzt, &p));
}

#[test]
fn ungeloeste_komplexitaet_verhindert_fiktive_kosten() {
    let (mut p, h) = grundlage();
    p.kataloge
        .zauber
        .get_mut(&id("neutraler-zauber"))
        .unwrap()
        .komplexitaet = None;
    let mut a = Auswertung::neu(h);
    let m = magie(&mut p).clone();
    assert!(a.uebernehme_paketzauber(&id("neutrale-profession"), &m, &p));
    assert!(a.held.zauber.is_none_or(|z| z.is_empty()));
    assert!(a
        .held
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "PROFESSION_ZAUBER_UNKLAR"));
}

fn fremdpaket() -> (Regelpaket, Heldenentwurf) {
    let (mut p, h) = grundlage();
    p.manifest.schema_version = Schemaversion::V36;
    p.referenzindex
        .profession
        .get_mut(&id("neutrale-profession"))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V36);
    let r = |name| RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Repraesentation,
        id: id(name),
    };
    p.manifest.eintragsanzahlen.repraesentation += 3;
    for name in ["gildenmagisch", "hexisch", "elfisch"] {
        let vorlage = id("neutrale-repraesentation");
        let mut eintrag = p.kataloge.repraesentation[&vorlage].clone();
        eintrag.id = id(name);
        p.kataloge.repraesentation.insert(id(name), eintrag);
        p.referenzindex
            .repraesentation
            .insert(id(name), p.referenzindex.repraesentation[&vorlage].clone());
    }
    let z = p.kataloge.zauber.get_mut(&id("neutraler-zauber")).unwrap();
    z.repraesentationen.push(r("hexisch"));
    let mut verbreitung = z.verbreitung[0].clone();
    verbreitung.repraesentation = r("hexisch");
    z.verbreitung.push(verbreitung);
    let m = magie(&mut p);
    m.repraesentation = Some(r("gildenmagisch"));
    m.fremdzauber.push(Fremdzauber {
        zauber: RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Zauber,
            id: id("neutraler-zauber"),
        },
        repraesentation: r("hexisch"),
    });
    (p, h)
}

#[test]
fn fremdformeln_brauchen_schema_zuordnung_vergabe_und_verbreitung() {
    let (p, _) = fremdpaket();
    let fehler = |p: &Regelpaket| {
        pruefe_regeldaten(p)
            .iter()
            .any(|e| e.code.as_str() == "FREMDZAUBER_UNGUELTIG")
    };
    assert!(!fehler(&p));
    for fall in 0..8 {
        let mut defekt = p.clone();
        let m = magie(&mut defekt);
        match fall {
            0 => defekt.manifest.schema_version = Schemaversion::V35,
            1 => {
                defekt
                    .referenzindex
                    .profession
                    .get_mut(&id("neutrale-profession"))
                    .unwrap()
                    .ursprungs_schema_version = Some(Schemaversion::V35)
            }
            2 => m.zauber.clear(),
            3 => m.fremdzauber.push(m.fremdzauber[0].clone()),
            4 => m.fremdzauber[0].repraesentation = m.repraesentation.clone().unwrap(),
            5 => {
                m.fremdzauber[0].repraesentation = RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Repraesentation,
                    id: id("elfisch"),
                }
            }
            6 => {
                defekt
                    .kataloge
                    .zauber
                    .get_mut(&id("neutraler-zauber"))
                    .unwrap()
                    .eigenschaftsprobe = None
            }
            _ => m.fremdzauber[0].zauber = m.fremdzauber[0].repraesentation.clone(),
        }
        assert!(fehler(&defekt), "Fall {fall}");
    }
}

#[test]
fn fremder_hauszauber_bleibt_bei_neuberechnung_und_wechsel_eindeutig() {
    let (mut p, h) = fremdpaket();
    let s = id("neutraler-zauber");
    let mut a = aus(&h, &p);
    let z = &a.zauber.as_ref().unwrap()[&s];
    assert!(!z.eigene_repraesentation && z.hauszauber && z.aktiviert);
    assert_eq!(z.effektive_steigerungsspalte, Steigerungsspalte::D);
    assert_eq!(z.endwert, 5);
    assert_eq!(a, aus(&a, &p));
    a.zauber
        .as_mut()
        .unwrap()
        .get_mut(&s)
        .unwrap()
        .steigerungen
        .push(Steigerung {
            von: Some(5),
            auf: 6,
            ap_kosten: 0,
            grund: Steigerungsgrund::Wertsteigerung,
            quelle: quelle_fuer(TALENT_REGEL),
        });
    let b = aus(&a, &p);
    let z = &b.zauber.as_ref().unwrap()[&s];
    assert_eq!(z.endwert, 6);
    assert_eq!(
        z.steigerungen[0].ap_kosten,
        steigerungskosten(6, Steigerungsspalte::D).unwrap()
    );
    assert_eq!(b, aus(&b, &p));
    magie(&mut p).fremdzauber.clear();
    let konflikt = aus(&b, &p);
    assert!(konflikt
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "PROFESSION_ZAUBER_UNKLAR"));
    let z = &konflikt.zauber.as_ref().unwrap()[&s];
    assert!(!z.aktiviert && !z.hauszauber);
    assert_eq!(z.steigerungen.len(), 1);
    assert_eq!(z.steigerungen[0].ap_kosten, 0);
}

#[test]
fn vorschau_verwendet_nur_den_wahlwert_und_die_wirksame_spalte() {
    let (mut p, h) = fremdpaket();
    let s = id("neutraler-zauber");
    let ursprung = id("neutrale-profession");
    let mut a = aus(&h, &p);
    let m = magie(&mut p);
    let g = Wahlgruppe {
        id: id("alternative"),
        minimum: 1,
        maximum: 1,
        verschieden: true,
        ausschluss_wahlgruppen: Default::default(),
        ausgeschlossene_optionen: Default::default(),
        optionen: vec![m.fremdzauber[0].zauber.clone()],
        wert_je_wahl: Wertausdruck::Ganzzahl { wert: 2 },
        punktebudget: None,
        maximum_pro_option: None,
        ziel_muss_aktiv_sein: false,
    };
    m.zauber = vec![WertOderWahlgruppe::Wahl { gruppe: g.clone() }];
    m.hauszauber = vec![ReferenzOderWahlgruppe::Wahl { gruppe: g.clone() }];
    let z = startzauber_vorschau(&a, &p, &ursprung, &g, &s).unwrap();
    assert_eq!(z.startwert_aus_paketen, Some(2));
    assert_eq!(z.endwert, 2);
    assert!(!z.eigene_repraesentation && z.hauszauber && z.steigerungen.is_empty());
    assert_eq!(z.effektive_steigerungsspalte, Steigerungsspalte::D);
    a.zauber
        .as_mut()
        .unwrap()
        .get_mut(&s)
        .unwrap()
        .begabung_zauber = true;
    assert_eq!(
        startzauber_vorschau(&a, &p, &ursprung, &g, &s)
            .unwrap()
            .effektive_steigerungsspalte,
        Steigerungsspalte::C
    );
    assert!(startzauber_vorschau(&a, &p, &ursprung, &g, &id("anderer-zauber")).is_none());
}
