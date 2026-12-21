use super::merkmalskenntnisse_tests::{eintrag, element, kauf, zauber};
use super::professionszauber_tests::{aus, grundlage, id};
use super::*;
use MagischeAusbildungsart::*;
use Zaubermerkmalart::*;

const NAME: &str = "ausbildung";
const Z: &str = "neutraler-zauber";

fn kenntnis(art: Zaubermerkmalart) -> Zaubermerkmal {
    Zaubermerkmal {
        merkmal: art,
        aspekt: None,
    }
}
fn fall(art: MagischeAusbildungsart) -> (Regelpaket, Heldenentwurf) {
    let (mut p, mut h) = grundlage();
    p.manifest.schema_version = Schemaversion::V35;
    h.eigenschaften
        .as_mut()
        .unwrap()
        .insert(Eigenschaft::Klugheit, wert(16.));
    eintrag(&mut p, NAME, kenntnis(Form), true);
    let s = p.kataloge.sonderfertigkeit.get_mut(&id(NAME)).unwrap();
    s.merkmalskenntnis = None;
    s.magische_ausbildung = Some(MagischeAusbildung {
        art,
        hinweis: "Bedingung".into(),
        elemente: if art == ElementarharmonisierteAura {
            vec![element("Feuer"), element("Wasser")]
        } else {
            vec![]
        },
        repraesentation: None,
    });
    s.kosten.ap_berechnung = Wertausdruck::Ganzzahl { wert: 250 };
    s.kosten.rabattregeln.clear();
    p.referenzindex
        .sonderfertigkeit
        .get_mut(&id(NAME))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V35);
    (p, h)
}
fn gekauft(h: &Heldenentwurf) -> &Sonderfertigkeitszustand {
    h.sonderfertigkeiten
        .iter()
        .find(|s| s.erworben && heldenreferenz_id(&s.katalog) == Some(&id(NAME)))
        .unwrap()
}
fn lernbeleg(monate: u16) -> Sonderfertigkeitslernbeleg {
    Sonderfertigkeitslernbeleg {
        reisebeleg: false,
        monate,
        laengere_unterbrechungen: false,
        anerkannt: true,
        begruendung: "Unterricht".into(),
    }
}
fn pruefe_wert(p: &mut Regelpaket) {
    p.kataloge
        .sonderfertigkeit
        .get_mut(&id(NAME))
        .unwrap()
        .voraussetzungen = vec![Bedingung::Vergleich {
        links: Wertausdruck::Zauberwert {
            zauber: RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Zauber,
                id: id(Z),
            },
        },
        operator: Vergleichsoperator::Mindestens,
        rechts: Wertausdruck::Ganzzahl { wert: 7 },
    }];
}

#[test]
fn zauberwert_nutzt_steigerungen_und_ignoriert_cache_und_falschen_ausgangswert() {
    let (mut p, mut h) = fall(Standard);
    pruefe_wert(&mut p);
    kauf(&p, &mut h, NAME);
    let mut a = aus(&h, &p);
    assert!(!gekauft(&a).einsetzbar);
    assert_eq!(gekauft(&a).effektive_ap_kosten, 125);
    a.zauber.as_mut().unwrap().get_mut(&id(Z)).unwrap().endwert = 20;
    assert!(!gekauft(&aus(&a, &p)).einsetzbar);
    a.zauber
        .as_mut()
        .unwrap()
        .get_mut(&id(Z))
        .unwrap()
        .steigerungen
        .push(Steigerung {
            von: Some(5),
            auf: 7,
            grund: Steigerungsgrund::Wertsteigerung,
            ap_kosten: 0,
            quelle: quelle_fuer(AP_REGEL),
        });
    let b = aus(&a, &p);
    assert!(gekauft(&b).einsetzbar);
    assert_eq!(b, aus(&b, &p));
    a.zauber
        .as_mut()
        .unwrap()
        .get_mut(&id(Z))
        .unwrap()
        .steigerungen[0]
        .von = Some(7);
    let c = aus(&a, &p);
    assert!(!gekauft(&c).einsetzbar);
    assert_eq!(zauber(&c).endwert, 5);
    assert!(c
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "ZAUBER_STEIGERUNG_UNGUELTIG"));
}

#[test]
fn blosser_lehrnachweis_ist_auch_bei_ruhendem_kauf_noetig() {
    let (mut p, mut h) = fall(Lernnachweis);
    pruefe_wert(&mut p);
    kauf(&p, &mut h, NAME);
    let a = aus(&h, &p);
    assert_eq!(gekauft(&a).effektive_gp_kosten, None);
    assert!(a
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "SF_MAGISCH_ERWERB_UNZULAESSIG"));
    h.sonderfertigkeiten.last_mut().unwrap().lernbeleg = Some(lernbeleg(0));
    let b = aus(&h, &p);
    assert_eq!(gekauft(&b).effektive_ap_kosten, 125);
    assert!(!gekauft(&b).einsetzbar);
    assert_eq!(b.gp_konto.saldo, a.gp_konto.saldo - 3);
}

#[test]
fn matrixrabatt_zaehlt_wirksame_kenntnisse_und_gilt_hoechstens_einmal() {
    let (mut p, mut h) = fall(Matrixverstaendnis);
    kauf(&p, &mut h, NAME);
    for (name, art, betrag) in [
        ("eins", Form, 125),
        ("zwei", Hellsicht, 125),
        ("drei", Umwelt, 63),
        ("vier", Metamagie, 63),
    ] {
        eintrag(&mut p, name, kenntnis(art), false);
        let a = aus(&h, &p);
        assert_eq!(gekauft(&a).effektive_ap_kosten, betrag);
        assert_eq!(a, aus(&a, &p));
    }
    h.eigenschaften
        .as_mut()
        .unwrap()
        .insert(Eigenschaft::Klugheit, wert(14.));
    assert_eq!(gekauft(&aus(&h, &p)).effektive_ap_kosten, 125);
}

#[test]
fn gueltige_aura_entfernt_nur_die_erschwernis_und_ermoeglicht_die_gegenkenntnis() {
    let (mut p, mut h) = fall(ElementarharmonisierteAura);
    eintrag(&mut p, "eins", element("Feuer"), false);
    eintrag(&mut p, "zwei", element("Wasser"), true);
    p.kataloge.zauber.get_mut(&id(Z)).unwrap().merkmale = vec![element("Wasser")];
    kauf(&p, &mut h, NAME);
    for (monate, spalte) in [(5, Steigerungsspalte::C), (6, Steigerungsspalte::B)] {
        h.sonderfertigkeiten.last_mut().unwrap().lernbeleg = Some(lernbeleg(monate));
        let a = aus(&h, &p);
        assert_eq!(zauber(&a).effektive_steigerungsspalte, spalte);
        assert_eq!(gekauft(&a).einsetzbar, monate == 6);
    }
    kauf(&p, &mut h, "zwei");
    let mut a = aus(&h, &p);
    assert_eq!(zauber(&a).effektive_steigerungsspalte, Steigerungsspalte::A);
    assert_eq!(a, aus(&a, &p));
    a.sonderfertigkeiten
        .iter_mut()
        .find_map(|s| s.lernbeleg.as_mut())
        .unwrap()
        .reisebeleg = true;
    let b = aus(&a, &p);
    assert!(!gekauft(&b).einsetzbar);
    assert_eq!(zauber(&b).effektive_steigerungsspalte, Steigerungsspalte::C);
}

#[test]
fn ohne_magische_ausbildung_bleibt_die_bisherige_fremdgrenze_erhalten() {
    let (mut p, h) = grundlage();
    p.manifest.schema_version = Schemaversion::V35;
    let mut a = aus(&h, &p);
    p.kataloge
        .profession
        .get_mut(&id("neutrale-profession"))
        .unwrap()
        .magiepaket = None;
    for auf in [10, 11] {
        let z = a.zauber.as_mut().unwrap().get_mut(&id(Z)).unwrap();
        z.eigene_repraesentation = false;
        z.steigerungen = vec![Steigerung {
            grund: Steigerungsgrund::Aktivierung,
            von: None,
            auf,
            ap_kosten: 0,
            quelle: quelle_fuer(AP_REGEL),
        }];
        let b = aus(&a, &p);
        assert_eq!(zauber(&b).endwert, auf);
        assert_eq!(
            b.pruefergebnisse
                .iter()
                .any(|e| e.code.as_str() == "FERTIGKEITSWERT_UEBER_MAXIMUM"),
            auf > 10
        );
        assert!(!b
            .pruefergebnisse
            .iter()
            .any(|e| e.code.as_str() == "ZAUBER_STEIGERUNG_UNGUELTIG"));
    }
}

#[test]
fn doppelte_lernkosten_nur_fuer_belegte_ziele_und_vor_dem_runden() {
    let (mut p, mut h) = fall(Standard);
    let mid = id("neutrales-merkmal");
    p.manifest.schema_version = Schemaversion::V50;
    p.referenzindex
        .merkmal
        .get_mut(&mid)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V50);
    p.kataloge
        .rasse
        .get_mut(&id("neutrale-rasse"))
        .unwrap()
        .automatische_vorteile
        .clear();
    h.vorteile.as_mut().unwrap().clear();
    let m = p.kataloge.merkmal.get_mut(&mid).unwrap();
    m.art = Merkmalsart::Nachteil;
    m.auspraegung = Merkmalsdefinitionauspraegung::Binaer;
    m.marker.magisch = true;
    m.marker.magiestatus.insert(Magiestatus::Vollzauberer);
    m.voraussetzungen.clear();
    let ziel = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Sonderfertigkeit,
        id: id(NAME),
    };
    m.wirkungen = vec![Merkmalswirkung::DoppelteLernkosten {
        sonderfertigkeiten: vec![ziel.clone()],
    }];
    p.kataloge
        .sonderfertigkeit
        .get_mut(&id(NAME))
        .unwrap()
        .kosten
        .ap_berechnung = Wertausdruck::Ganzzahl { wert: 101 };
    kauf(&p, &mut h, NAME);
    let defekt = |p: &Regelpaket| {
        pruefe_regeldaten(p)
            .iter()
            .any(|e| e.code.as_str() == "DOPPELTE_LERNKOSTEN_UNGUELTIG")
    };
    assert!(!defekt(&p));
    assert_eq!(gekauft(&aus(&h, &p)).effektive_ap_kosten, 51);
    h.nachteile.as_mut().unwrap().push(Merkmalswahl {
        katalog: referenz(&p, Katalogart::Merkmal, "neutrales-merkmal"),
        instanz_id: InstanzId::neu("eigene-begabung").unwrap(),
        herkunft: Merkmalsherkunft::Gewaehlt,
        auspraegung: Merkmalsauspraegung::Boolean(true),
        gp_formel: Formeltext::neu("0").unwrap(),
        gp_wert_effektiv: 0,
        auswahlstatus: Auswahlstatus::Standard,
        marker: BTreeSet::new(),
        voraussetzungen_erfuellt: false,
        zaehlt_zum_nachteil_limit: false,
        zaehlt_zum_schlechte_eigenschaft_limit: false,
        automatisch: false,
        quelle: p.kataloge.merkmal[&id("neutrales-merkmal")].quelle.clone(),
    });
    let neu = aus(&h, &p);
    assert_eq!(gekauft(&neu).effektive_ap_kosten, 101);
    assert_eq!(gekauft(&aus(&neu, &p)).effektive_ap_kosten, 101);
    assert!(!sonderfertigkeiten::doppelte_lernkosten(
        &neu,
        &p,
        &id("anderes-ziel")
    ));
    p.manifest.schema_version = Schemaversion::V49;
    assert!(defekt(&p));
    assert!(!sonderfertigkeiten::doppelte_lernkosten(
        &neu,
        &p,
        &id(NAME)
    ));
    p.manifest.schema_version = Schemaversion::V50;
    p.kataloge.merkmal.get_mut(&mid).unwrap().wirkungen =
        vec![Merkmalswirkung::DoppelteLernkosten {
            sonderfertigkeiten: vec![ziel.clone(), ziel],
        }];
    assert!(defekt(&p));
}
