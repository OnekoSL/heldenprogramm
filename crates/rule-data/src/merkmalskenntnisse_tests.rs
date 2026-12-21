use super::*;
use Zaubermerkmalart::{Elementar, Heilung};

const ALT: &[u8] =
    include_bytes!("../../rule-engine/tests/fixtures/sprachschriftwahl.rulepack.json");

fn id(name: &str) -> KatalogId {
    KatalogId::neu(name).unwrap()
}

fn wahl(name: &str, andere: &str, vergabe: Sonderfertigkeitsvergabeart) -> Merkmalskenntniswahl {
    Merkmalskenntniswahl {
        alternative: None,
        vergabe,
        gruppe: Wahlgruppe {
            id: id(name),
            minimum: 1,
            maximum: 1,
            verschieden: true,
            ausschluss_wahlgruppen: BTreeSet::from([id(andere)]),
            ausgeschlossene_optionen: BTreeSet::new(),
            optionen: ["eins", "zwei"]
                .map(|name| RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Sonderfertigkeit,
                    id: id(name),
                })
                .into(),
            wert_je_wahl: Wertausdruck::Ganzzahl { wert: 0 },
            punktebudget: None,
            maximum_pro_option: None,
            ziel_muss_aktiv_sein: false,
        },
    }
}

fn paket() -> Regelpaket {
    let mut p: Regelpaket = serde_json::from_slice(ALT).unwrap();
    p.manifest.schema_version = Schemaversion::V34;
    let i = &mut p.referenzindex;
    for index in [&mut i.profession, &mut i.professionsvariante] {
        index.values_mut().next().unwrap().ursprungs_schema_version = Some(Schemaversion::V34);
    }
    for (name, merkmal) in [("eins", Heilung), ("zwei", Elementar)] {
        let basis = id("neutrale-sonderfertigkeit");
        let mut sf = p.kataloge.sonderfertigkeit[&basis].clone();
        let mut index = i.sonderfertigkeit[&basis].clone();
        index.ursprungs_schema_version = Some(Schemaversion::V34);
        sf.id = id(name);
        sf.kategorie = Sonderfertigkeitskategorie::Magisch;
        sf.merkmalskenntnis = Some(Zaubermerkmal {
            merkmal,
            aspekt: None,
        });
        i.sonderfertigkeit.insert(sf.id.clone(), index);
        p.kataloge.sonderfertigkeit.insert(sf.id.clone(), sf);
    }
    let beruf = p.kataloge.profession.values_mut().next().unwrap();
    beruf.merkmalskenntniswahlen = vec![
        wahl("gabe", "rabatt", Sonderfertigkeitsvergabeart::Automatisch),
        wahl("rabatt", "gabe", Sonderfertigkeitsvergabeart::Verbilligt),
    ];
    p
}

fn gruppe(p: &mut Regelpaket) -> &mut Wahlgruppe {
    &mut p
        .kataloge
        .profession
        .values_mut()
        .next()
        .unwrap()
        .merkmalskenntniswahlen[0]
        .gruppe
}

fn sf<'a>(p: &'a mut Regelpaket, name: &str) -> &'a mut Sonderfertigkeitseintrag {
    p.kataloge.sonderfertigkeit.get_mut(&id(name)).unwrap()
}

fn ungueltig(p: &Regelpaket, code: &str) {
    let fehler = pruefe_regeldaten(p);
    assert!(fehler.iter().any(|e| e.code.as_str() == code), "{fehler:?}");
}

const WAHL: &str = "MERKMALSKENNTNISWAHL_UNGUELTIG";
const SF: &str = "MERKMALSKENNTNIS_UNGUELTIG";

#[test]
fn bestehende_daten_schreiben_keine_neuen_pflichtfelder() {
    let mut p: Regelpaket = serde_json::from_slice(ALT).unwrap();
    p.manifest.schema_version = Schemaversion::V33;
    let json = serde_json::to_string(&p).unwrap();
    assert!(!json.contains("merkmalskenntnis"));
    assert_eq!(p, serde_json::from_str(&json).unwrap());
}

#[test]
fn gekoppelte_wahlen_funktionieren_an_beiden_ausbildungsarten_ab_schema_34() {
    let mut p = paket();
    assert_eq!(pruefe_regeldaten(&p), vec![]);
    let basis = p.kataloge.profession.values_mut().next().unwrap();
    p.kataloge
        .professionsvariante
        .values_mut()
        .next()
        .unwrap()
        .merkmalskenntniswahlen = std::mem::take(&mut basis.merkmalskenntniswahlen);
    sf(&mut p, "zwei").merkmalskenntnis.as_mut().unwrap().aspekt = Some("Feuer".into());
    assert_eq!(pruefe_regeldaten(&p), vec![]);
    let mut alt = p.clone();
    alt.manifest.schema_version = Schemaversion::V33;
    ungueltig(&alt, SF);
    ungueltig(&alt, WAHL);
    p.referenzindex
        .professionsvariante
        .values_mut()
        .next()
        .unwrap()
        .ursprungs_schema_version = None;
    p.referenzindex
        .sonderfertigkeit
        .get_mut(&id("eins"))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V33);
    ungueltig(&p, SF);
    ungueltig(&p, WAHL);
}

#[test]
fn nur_eindeutige_magische_einzelkenntnisse() {
    let pruefen = |aenderung: fn(&mut Sonderfertigkeitseintrag)| {
        let mut p = paket();
        aenderung(sf(&mut p, "eins"));
        ungueltig(&p, SF);
    };
    pruefen(|s| s.kategorie = Sonderfertigkeitskategorie::Allgemein);
    pruefen(|s| s.freie_auspraegung = Some("Name".into()));
    pruefen(|s| s.merkmalskenntnis.as_mut().unwrap().aspekt = Some("Feuer".into()));
    pruefen(|s| s.merkmalskenntnis.as_mut().unwrap().merkmal = Elementar);
    for aspekt in ["", "Gesamt", " Feuer", "feuer", "Feuer,Wasser"] {
        let mut p = paket();
        sf(&mut p, "zwei").merkmalskenntnis.as_mut().unwrap().aspekt = Some(aspekt.into());
        ungueltig(&p, SF);
    }
}

#[test]
fn wahlen_benoetigen_zwei_verschiedene_kenntnisse_und_eindeutige_kopplung() {
    let pruefen = |aenderung: fn(&mut Wahlgruppe)| {
        let mut p = paket();
        aenderung(gruppe(&mut p));
        ungueltig(&p, WAHL);
    };
    pruefen(|g| g.minimum = 0);
    pruefen(|g| g.maximum = 2);
    pruefen(|g| g.verschieden = false);
    pruefen(|g| g.wert_je_wahl = Wertausdruck::Ganzzahl { wert: 1 });
    pruefen(|g| g.punktebudget = Some(2));
    pruefen(|g| g.ziel_muss_aktiv_sein = true);
    pruefen(|g| g.optionen.truncate(1));
    pruefen(|g| g.optionen[0] = g.optionen[1].clone());
    pruefen(|g| {
        g.optionen[0] = RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Sonderfertigkeit,
            id: id("neutrale-sonderfertigkeit"),
        }
    });
    pruefen(|g| {
        g.optionen[0] = RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Fertigkeit,
            id: id("eins"),
        }
    });
    pruefen(|g| g.ausschluss_wahlgruppen.clear());
    pruefen(|g| g.ausschluss_wahlgruppen = BTreeSet::from([id("unbekannt")]));
    pruefen(|g| g.id = id("rabatt"));
    pruefen(|g| {
        g.ausschluss_wahlgruppen.insert(g.id.clone());
    });
    let mut p = paket();
    for (name, aspekt) in [("eins", "Feuer"), ("zwei", "Wasser")] {
        sf(&mut p, name).merkmalskenntnis = Some(Zaubermerkmal {
            merkmal: Elementar,
            aspekt: Some(aspekt.into()),
        });
    }
    ungueltig(&p, WAHL);
}

#[test]
fn tausch_erfordert_schema_76_eine_automatische_wahl_und_eindeutige_kosten() {
    let mut p = paket();
    p.manifest.schema_version = Schemaversion::V76;
    let (id, beruf) = p.kataloge.profession.iter_mut().next().unwrap();
    let id = id.clone();
    beruf.merkmalskenntniswahlen.truncate(1);
    let w = &mut beruf.merkmalskenntniswahlen[0];
    w.gruppe.ausschluss_wahlgruppen.clear();
    w.alternative = Some(Merkmalskenntnisalternative {
        sonderfertigkeit: w.gruppe.optionen[1].clone(),
        start_ap: 50,
        bedingung: "Abstimmung erforderlich.".into(),
        quelle: beruf.quelle.clone(),
    });
    ungueltig(&p, WAHL);
    p.referenzindex
        .profession
        .get_mut(&id)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V76);
    assert_eq!(pruefe_regeldaten(&p), vec![]);
    let mut alt = p.clone();
    alt.manifest.schema_version = Schemaversion::V75;
    ungueltig(&alt, WAHL);
    for fall in 0..4 {
        let mut falsch = p.clone();
        let w = &mut falsch
            .kataloge
            .profession
            .get_mut(&id)
            .unwrap()
            .merkmalskenntniswahlen[0];
        let a = w.alternative.as_mut().unwrap();
        match fall {
            0 => a.start_ap = 0,
            1 => a.bedingung = " ".into(),
            2 => w.vergabe = Sonderfertigkeitsvergabeart::Verbilligt,
            _ => {
                a.sonderfertigkeit = RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Sonderfertigkeit,
                    id: id.clone(),
                }
            }
        }
        ungueltig(&falsch, WAHL);
    }
}
