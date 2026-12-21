use super::*;
use serde_json::{json, Value};

const ALT: &[u8] =
    include_bytes!("../../rule-engine/tests/fixtures/sprachschriftwahl.rulepack.json");

fn paket() -> Regelpaket {
    let mut p: Regelpaket = serde_json::from_slice(ALT).unwrap();
    p.manifest.schema_version = Schemaversion::V33;
    let i = &mut p.referenzindex;
    for index in [
        &mut i.kultur,
        &mut i.kulturvariante,
        &mut i.profession,
        &mut i.professionsvariante,
    ] {
        index.values_mut().next().unwrap().ursprungs_schema_version = Some(Schemaversion::V33);
    }
    p
}

fn id(name: &str) -> KatalogId {
    KatalogId::neu(name).unwrap()
}
fn ziel(name: &str) -> RegeldatenKatalogreferenz {
    RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Fertigkeit,
        id: id(name),
    }
}
fn gruppe(name: &str, sprachen: &[&str], wert: i32) -> Wahlgruppe {
    Wahlgruppe {
        id: id(name),
        minimum: 1,
        maximum: 1,
        verschieden: true,
        ausschluss_wahlgruppen: BTreeSet::new(),
        ausgeschlossene_optionen: BTreeSet::new(),
        optionen: sprachen.iter().map(|name| ziel(name)).collect(),
        wert_je_wahl: Wertausdruck::Ganzzahl { wert },
        punktebudget: None,
        maximum_pro_option: None,
        ziel_muss_aktiv_sein: false,
    }
}
fn wahl(gruppe: Wahlgruppe, bonus_andere: Option<u16>) -> Lehrsprache {
    Lehrsprache::Wahl {
        gruppe,
        bonus_andere,
    }
}
fn fest(name: &str) -> Lehrsprache {
    Lehrsprache::Referenz {
        referenz: ziel(name),
    }
}
fn profil() -> Kultursprachprofil {
    Kultursprachprofil {
        muttersprache: ReferenzOderWahlgruppe::Referenz {
            referenz: ziel("sprache-a"),
        },
        zweitsprache: None,
        weitere: vec![],
        entfallende_talentwahlen: BTreeSet::new(),
        entfallende_talentwerte: BTreeSet::new(),
    }
}
fn kultur(p: &mut Regelpaket) -> &mut Kultureintrag {
    p.kataloge.kultur.values_mut().next().unwrap()
}
fn variante(p: &mut Regelpaket) -> &mut Kulturvariante {
    p.kataloge.kulturvariante.values_mut().next().unwrap()
}
fn beruf(p: &mut Regelpaket) -> &mut Professionseintrag {
    p.kataloge.profession.values_mut().next().unwrap()
}
fn gueltig(p: &Regelpaket) {
    assert_eq!(pruefe_regeldaten(p), vec![]);
}
fn ungueltig(p: &Regelpaket, pfad: &str) {
    let fehler = pruefe_regeldaten(p);
    assert!(
        fehler.iter().any(|e| e.pfad.as_str() == pfad
            && matches!(
                e.code.as_str(),
                "LEHRSPRACHEN_UNGUELTIG" | "KULTURSPRACHPROFIL_UNGUELTIG"
            )),
        "{fehler:?}"
    );
}
const BERUF: &str = "/kataloge/profession/neutrale-profession/lehrsprachen";
const KULTUR: &str = "/kataloge/kultur/neutrale-kultur/sprachprofil";
const VARIANTE: &str = "/kataloge/kulturvariante/neutrale-kulturvariante/sprachprofil";

#[test]
fn historischer_bestand_bleibt_ohne_neue_felder_lesbar() {
    let mut alt: Value = serde_json::from_slice(ALT).unwrap();
    for version in 7..=32 {
        alt["manifest"]["schema_version"] = json!(version);
        let p: Regelpaket = serde_json::from_value(alt.clone()).unwrap();
        let aktuell = serde_json::to_value(p.kataloge).unwrap();
        for art in [
            "profession",
            "professionsvariante",
            "kultur",
            "kulturvariante",
        ] {
            let eintrag = aktuell[art].as_object().unwrap().values().next().unwrap();
            assert!(eintrag.get("sprachprofil").is_none() && eintrag.get("lehrsprachen").is_none());
        }
    }
    let knapp = json!({"muttersprache":{"typ":"referenz","referenz":ziel("sprache-a")}});
    assert_eq!(
        serde_json::from_value::<Kultursprachprofil>(knapp.clone()).unwrap(),
        profil()
    );
    assert_eq!(serde_json::to_value(profil()).unwrap(), knapp);
    let mut form = serde_json::to_value(fest("sprache-a")).unwrap();
    form["bonus_andere"] = json!(4);
    assert!(serde_json::from_value::<Lehrsprache>(form).is_err());
}

#[test]
fn lehrsprachen_verlangen_container_und_quellversion_je_katalog() {
    let mut p = paket();
    let w = wahl(
        gruppe("ausbildung", &["sprache-b", "sprache-c"], 0),
        Some(4),
    );
    beruf(&mut p).lehrsprachen = vec![fest("sprache-a"), w.clone()];
    p.kataloge
        .professionsvariante
        .values_mut()
        .next()
        .unwrap()
        .lehrsprachen = vec![w];
    gueltig(&p);
    p.manifest.schema_version = Schemaversion::V32;
    ungueltig(&p, BERUF);
    p.manifest.schema_version = Schemaversion::V33;
    p.referenzindex
        .professionsvariante
        .values_mut()
        .next()
        .unwrap()
        .ursprungs_schema_version = None;
    ungueltig(
        &p,
        "/kataloge/professionsvariante/neutrale-professionsvariante/lehrsprachen",
    );
    p.referenzindex
        .profession
        .values_mut()
        .next()
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V32);
    ungueltig(&p, BERUF);
}

#[test]
fn lehrsprachen_verlangen_eindeutige_typgerechte_ziele_und_ids() {
    let mut p = paket();
    let a = gruppe("ausbildung", &["sprache-a", "sprache-b"], 0);
    let b = gruppe("ausbildung", &["sprache-c", "sprache-d"], 0);
    let drei = gruppe("drei", &["sprache-a", "sprache-b", "sprache-c"], 0);
    beruf(&mut p).lehrsprachen = vec![wahl(drei.clone(), None)];
    gueltig(&p);
    for liste in [
        vec![fest("sprache-a"), fest("sprache-b"), fest("sprache-c")],
        vec![fest("sprache-a"), fest("sprache-a")],
        vec![fest("sprache-a"), wahl(a.clone(), None)],
        vec![fest("schrift-x")],
        vec![fest("talent-a")],
        vec![fest("fehlt")],
        vec![Lehrsprache::Referenz {
            referenz: RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Zauber,
                id: id("sprache-a"),
            },
        }],
        vec![Lehrsprache::Referenz {
            referenz: RegeldatenKatalogreferenz::Ausstehend {
                katalogart: Katalogart::Fertigkeit,
                erwartete_id: Some(id("sprache-a")),
                anzeig_name: "Offen".into(),
                grund: AusstehenderReferenzgrund::KatalogeintragFehlt,
                detail: None,
                quelle: None,
            },
        }],
        vec![wahl(a.clone(), None), wahl(b, None)],
        vec![wahl(a.clone(), Some(0))],
        vec![wahl(drei, Some(4))],
        vec![wahl(
            gruppe("sprachblock-hoch", &["sprache-c", "sprache-d"], 0),
            None,
        )],
        vec![wahl(
            gruppe("doppelt", &["sprache-a", "sprache-a"], 0),
            None,
        )],
        vec![wahl(gruppe("einzeln", &["sprache-a"], 0), None)],
    ] {
        beruf(&mut p).lehrsprachen = liste;
        ungueltig(&p, BERUF);
    }
    beruf(&mut p).lehrsprachen = vec![wahl(a.clone(), Some(4))];
    beruf(&mut p).wahlgruppen.push(a);
    ungueltig(&p, BERUF);
}

#[test]
fn sprachgruppen_erlauben_nur_einfache_einzelwahlen() {
    let mut p = paket();
    let g = gruppe("ausbildung", &["sprache-b", "sprache-c"], 0);
    for fehler in [
        Wahlgruppe {
            minimum: 0,
            ..g.clone()
        },
        Wahlgruppe {
            maximum: 2,
            ..g.clone()
        },
        Wahlgruppe {
            verschieden: false,
            ..g.clone()
        },
        Wahlgruppe {
            ziel_muss_aktiv_sein: true,
            ..g.clone()
        },
        Wahlgruppe {
            punktebudget: Some(2),
            ..g.clone()
        },
        Wahlgruppe {
            maximum_pro_option: Some(1),
            ..g.clone()
        },
        Wahlgruppe {
            wert_je_wahl: Wertausdruck::Dezimalzahl { wert: 0.0 },
            ..g.clone()
        },
        Wahlgruppe {
            wert_je_wahl: Wertausdruck::Ganzzahl { wert: 1 },
            ..g.clone()
        },
        Wahlgruppe {
            ausschluss_wahlgruppen: BTreeSet::from([id("x")]),
            ..g.clone()
        },
        Wahlgruppe {
            ausgeschlossene_optionen: BTreeSet::from([id("sprache-b")]),
            ..g.clone()
        },
    ] {
        beruf(&mut p).lehrsprachen = vec![wahl(fehler, None)];
        ungueltig(&p, BERUF);
    }
}

#[test]
fn rollen_duerfen_optionen_teilen_benoetigen_aber_eine_vollstaendige_zuordnung() {
    let mut p = paket();
    kultur(&mut p).sprachwerte.clear();
    let g = gruppe("erste", &["sprache-a", "sprache-b", "sprache-c"], 0);
    let mut profil = profil();
    profil.muttersprache = ReferenzOderWahlgruppe::Wahl { gruppe: g };
    profil.zweitsprache = Some(ReferenzOderWahlgruppe::Wahl {
        gruppe: gruppe("zweite", &["sprache-a", "sprache-b"], 0),
    });
    profil
        .weitere
        .push(gruppe("weitere", &["sprache-a", "sprache-b"], 3));
    kultur(&mut p).sprachprofil = Some(profil.clone());
    gueltig(&p);
    for weitere in [
        gruppe("zweite", &["sprache-a", "sprache-b"], 1),
        gruppe("weitere", &["sprache-a", "sprache-b"], 0),
        gruppe("weitere", &["schrift-x", "sprache-b"], 1),
        gruppe("weitere", &["sprache-a", "sprache-a"], 1),
    ] {
        kultur(&mut p).sprachprofil.as_mut().unwrap().weitere = vec![weitere];
        ungueltig(&p, KULTUR);
    }
    profil
        .weitere
        .push(gruppe("nicht-belegbar", &["sprache-a", "sprache-b"], 1));
    kultur(&mut p).sprachprofil = Some(profil);
    ungueltig(&p, KULTUR);
}

#[test]
fn kulturprofil_verlangt_eindeutige_herkunft_ohne_alte_sprachwerte() {
    let mut p = paket();
    kultur(&mut p).sprachprofil = Some(profil());
    ungueltig(&p, KULTUR);
    kultur(&mut p).sprachwerte.clear();
    gueltig(&p);
    p.manifest.schema_version = Schemaversion::V32;
    ungueltig(&p, KULTUR);
    p.manifest.schema_version = Schemaversion::V33;
    p.referenzindex
        .kultur
        .values_mut()
        .next()
        .unwrap()
        .ursprungs_schema_version = None;
    ungueltig(&p, KULTUR);
}

#[test]
fn nur_eine_variante_darf_belegte_sprachtalentwahlen_und_festwerte_streichen() {
    let mut p = paket();
    kultur(&mut p).talentwerte = vec![
        WertOderWahlgruppe::Wert {
            vergabe: Wertvergabe {
                referenz: ziel("sprache-c"),
                wert: Wertausdruck::Ganzzahl { wert: 2 },
            },
        },
        WertOderWahlgruppe::Wahl {
            gruppe: gruppe("alt", &["sprache-a", "sprache-b"], 2),
        },
    ];
    let mut profil = profil();
    profil.entfallende_talentwerte.insert(id("sprache-c"));
    profil.entfallende_talentwahlen.insert(id("alt"));
    variante(&mut p).sprachprofil = Some(profil.clone());
    gueltig(&p);
    let mut basis = p.clone();
    kultur(&mut basis).sprachwerte.clear();
    kultur(&mut basis).sprachprofil = Some(profil);
    ungueltig(&basis, KULTUR);
    for ziel in ["sprache-b", "schrift-x", "talent-a"] {
        let mut falsch = p.clone();
        let profil = variante(&mut falsch).sprachprofil.as_mut().unwrap();
        profil.entfallende_talentwerte.insert(id(ziel));
        ungueltig(&falsch, VARIANTE);
    }
    let mut falsch = p.clone();
    kultur(&mut falsch).talentwerte[1] = WertOderWahlgruppe::Wahl {
        gruppe: gruppe("alt", &["schrift-x", "sprache-b"], 2),
    };
    ungueltig(&falsch, VARIANTE);
    p.referenzindex
        .kulturvariante
        .values_mut()
        .next()
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V32);
    ungueltig(&p, VARIANTE);
}
