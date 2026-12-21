use super::professionszauber_tests::{aus, grundlage, id};
use super::*;
use Steigerungsspalte::{APlus, A, B, C};
use Zaubermerkmalart::*;

const PRO: &str = "neutrale-profession";
const Z: &str = "neutraler-zauber";

fn mk(merkmal: Zaubermerkmalart, aspekt: Option<&str>) -> Zaubermerkmal {
    Zaubermerkmal {
        merkmal,
        aspekt: aspekt.map(str::to_owned),
    }
}
pub(super) fn element(a: &str) -> Zaubermerkmal {
    mk(Elementar, Some(a))
}

pub(super) fn eintrag(p: &mut Regelpaket, name: &str, m: Zaubermerkmal, rabatt: bool) {
    let basis = id("neutrale-sonderfertigkeit");
    let mut sf = p.kataloge.sonderfertigkeit[&basis].clone();
    sf.id = id(name);
    sf.voraussetzungen.clear();
    sf.kategorie = Sonderfertigkeitskategorie::Magisch;
    sf.merkmalskenntnis = Some(m);
    sf.bei_generierung_waehlbar = false;
    let mut index = p.referenzindex.sonderfertigkeit[&basis].clone();
    index.ursprungs_schema_version = Some(Schemaversion::V34);
    p.referenzindex
        .sonderfertigkeit
        .insert(sf.id.clone(), index);
    p.kataloge.sonderfertigkeit.insert(sf.id.clone(), sf);
    p.manifest.eintragsanzahlen.sonderfertigkeit += 1;
    p.kataloge
        .profession
        .get_mut(&id(PRO))
        .unwrap()
        .operationen
        .push(Paketoperation::ReferenzHinzufuegen {
            ziel: if rabatt {
                Sammlungsziel::VerbilligteSonderfertigkeiten
            } else {
                Sammlungsziel::Sonderfertigkeiten
            },
            referenz: RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Sonderfertigkeit,
                id: id(name),
            },
        });
}
fn fall() -> (Regelpaket, Heldenentwurf) {
    let (mut p, h) = grundlage();
    p.manifest.schema_version = Schemaversion::V34;
    p.referenzindex
        .profession
        .get_mut(&id(PRO))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V34);
    (p, h)
}
pub(super) fn zauber(h: &Heldenentwurf) -> &Zauberzustand {
    &h.zauber.as_ref().unwrap()[&id(Z)]
}
pub(super) fn kauf(p: &Regelpaket, h: &mut Heldenentwurf, name: &str) {
    let mut s = parameterkauf(p, name);
    s.katalog = referenz(p, Katalogart::Sonderfertigkeit, name);
    s.variante = None;
    s.zahlungswaehrung = Zahlungswaehrung::Gp;
    h.sonderfertigkeiten.push(s);
}

#[test]
fn hauszauber_kenntnis_und_steigerung_bleiben_neuberechenbar() {
    let (mut p, h) = fall();
    eintrag(&mut p, "eins", mk(Hellsicht, None), false);
    let mut a = aus(&h, &p);
    a.zauber
        .as_mut()
        .unwrap()
        .get_mut(&id(Z))
        .unwrap()
        .steigerungen
        .push(Steigerung {
            von: Some(5),
            auf: 6,
            ap_kosten: 999,
            grund: Steigerungsgrund::Wertsteigerung,
            quelle: quelle_fuer(TALENT_REGEL),
        });
    let b = aus(&a, &p);
    assert_eq!(zauber(&b).effektive_steigerungsspalte, A);
    assert_eq!(
        zauber(&b).steigerungen[0].ap_kosten,
        steigerungskosten(6, A).unwrap()
    );
    assert_eq!(b, aus(&b, &p));
    p.kataloge
        .profession
        .get_mut(&id(PRO))
        .unwrap()
        .operationen
        .clear();
    let c = aus(&b, &p);
    assert_eq!(zauber(&c).effektive_steigerungsspalte, B);
    assert_eq!(
        zauber(&c).steigerungen[0].ap_kosten,
        steigerungskosten(6, B).unwrap()
    );
}

#[test]
fn grenzwerte_zaehlen_eindeutige_kenntnisse_vor_kaeufen() {
    let (mut p, mut h) = fall();
    for (n, m) in [
        ("eins", Hellsicht),
        ("zwei", Form),
        ("drei", Umwelt),
        ("vier", Heilung),
        ("fuenf", Antimagie),
        ("sechs", Kraft),
    ] {
        eintrag(&mut p, n, mk(m, None), false);
    }
    let ops = &mut p.kataloge.profession.get_mut(&id(PRO)).unwrap().operationen;
    ops.insert(0, ops[0].clone());
    for (kl, anzahl) in [
        (12, 1),
        (13, 2),
        (14, 2),
        (15, 3),
        (16, 4),
        (17, 5),
        (18, 6),
        (12, 1),
    ] {
        h.eigenschaften
            .as_mut()
            .unwrap()
            .insert(Eigenschaft::Klugheit, wert(kl as f64));
        h = aus(&h, &p);
        assert_eq!(merkmalskenntnisse::aktive(&h, &p).len(), anzahl);
        assert_eq!(
            h.sonderfertigkeiten
                .iter()
                .filter(|s| s.erworben && s.herkunft == Sonderfertigkeitsherkunft::Profession)
                .count(),
            6
        );
    }
}

#[test]
fn kauf_zaehlt_nach_dem_paket_und_rabatt_allein_aendert_keine_spalte() {
    let (mut p, mut h) = fall();
    eintrag(&mut p, "eins", mk(Form, None), false);
    eintrag(&mut p, "zwei", mk(Hellsicht, None), true);
    let mut a = aus(&h, &p);
    assert_eq!(zauber(&a).effektive_steigerungsspalte, B);
    kauf(&p, &mut a, "zwei");
    let b = aus(&a, &p);
    assert_eq!(zauber(&b).effektive_steigerungsspalte, A);
    assert_eq!(b.gp_konto.saldo, a.gp_konto.saldo - 1);
    assert_eq!(b, aus(&b, &p));
    h = b;
    h.eigenschaften
        .as_mut()
        .unwrap()
        .insert(Eigenschaft::Klugheit, wert(12.));
    let c = aus(&h, &p);
    assert_eq!(zauber(&c).effektive_steigerungsspalte, B);
    assert!(c
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "MERKMALSKENNTNIS_ERWERB_UNZULAESSIG"));
    assert!(!c
        .gp_konto
        .buchungen
        .iter()
        .any(|b| b.kategorie == "sonderfertigkeit"));
    assert_eq!(
        merkmalskenntnisse::aktive(&c, &p),
        BTreeSet::from([&mk(Form, None)])
    );
}

#[test]
fn alle_elementpaare_beide_richtungen_und_gesamt() {
    for (x, y) in [("Feuer", "Wasser"), ("Humus", "Eis"), ("Erz", "Luft")] {
        for (e, g) in [(x, y), (y, x)] {
            let (mut p, h) = fall();
            eintrag(&mut p, "eins", element(e), false);
            eintrag(&mut p, "zwei", element(g), true);
            p.kataloge.zauber.get_mut(&id(Z)).unwrap().merkmale = vec![element(g)];
            let mut a = aus(&h, &p);
            assert_eq!(zauber(&a).effektive_steigerungsspalte, C);
            kauf(&p, &mut a, "zwei");
            let b = aus(&a, &p);
            assert_eq!(zauber(&b).effektive_steigerungsspalte, C);
            assert!(b
                .pruefergebnisse
                .iter()
                .any(|e| e.meldung.contains("Gegenelement")));
            eintrag(&mut p, "drei", mk(Elementar, None), false);
            assert_eq!(zauber(&aus(&h, &p)).effektive_steigerungsspalte, B);
            p.kataloge.zauber.get_mut(&id(Z)).unwrap().merkmale = vec![element(e), element(g)];
            assert_eq!(zauber(&aus(&h, &p)).effektive_steigerungsspalte, A);
            p.kataloge.zauber.get_mut(&id(Z)).unwrap().merkmale = vec![element(e)];
            assert_eq!(zauber(&aus(&h, &p)).effektive_steigerungsspalte, APlus);
        }
    }
}

#[test]
fn domaene_und_gesamt_zaehlen_einzeln_nur_in_passender_repraesentation() {
    let (mut p, h) = fall();
    eintrag(&mut p, "eins", mk(Daemonisch, None), false);
    eintrag(&mut p, "zwei", mk(Daemonisch, Some("Eins")), false);
    for (aspekt, spalte) in [(None, A), (Some("Eins"), APlus), (Some("Zwei"), A)] {
        p.kataloge.zauber.get_mut(&id(Z)).unwrap().merkmale = vec![mk(Daemonisch, aspekt)];
        assert_eq!(zauber(&aus(&h, &p)).effektive_steigerungsspalte, spalte);
    }
    let z = p.kataloge.zauber.get_mut(&id(Z)).unwrap();
    z.merkmalsvarianten.push(Zaubermerkmalsvariante {
        repraesentationen: vec![RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Repraesentation,
            id: id("neutrale-repraesentation"),
        }],
        merkmale: vec![mk(Form, None)],
        regel: Zauberkurzregel {
            quelle: z.quelle.clone(),
            text: "Abweichendes Merkmal".into(),
        },
    });
    assert_eq!(zauber(&aus(&h, &p)).effektive_steigerungsspalte, B);
}
