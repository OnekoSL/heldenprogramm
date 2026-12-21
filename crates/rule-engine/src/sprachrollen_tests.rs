use super::*;

fn id(s: &str) -> KatalogId {
    KatalogId::neu(s).unwrap()
}
fn r(s: &str) -> RegeldatenKatalogreferenz {
    RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Fertigkeit,
        id: id(s),
    }
}
fn beruf(p: &mut Regelpaket) -> &mut Professionseintrag {
    p.kataloge
        .profession
        .get_mut(&id("neutrale-profession"))
        .unwrap()
}
fn kultur(p: &mut Regelpaket) -> &mut Kultureintrag {
    p.kataloge.kultur.get_mut(&id("neutrale-kultur")).unwrap()
}
fn grundlage() -> (Regelpaket, Heldenentwurf) {
    let mut p: Regelpaket = serde_json::from_slice(include_bytes!(
        "../tests/fixtures/sprachschriftwahl.rulepack.json"
    ))
    .unwrap();
    p.manifest.schema_version = Schemaversion::V33;
    p.referenzindex
        .profession
        .get_mut(&id("neutrale-profession"))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V33);
    p.referenzindex
        .kultur
        .get_mut(&id("neutrale-kultur"))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V33);
    beruf(&mut p).operationen.clear();
    kultur(&mut p).sprachwerte.clear();
    kultur(&mut p).sprachprofil = Some(Kultursprachprofil {
        muttersprache: ReferenzOderWahlgruppe::Referenz {
            referenz: r("sprache-a"),
        },
        zweitsprache: Some(ReferenzOderWahlgruppe::Referenz {
            referenz: r("sprache-b"),
        }),
        weitere: vec![],
        entfallende_talentwahlen: Default::default(),
        entfallende_talentwerte: Default::default(),
    });
    let mut h = vollstaendiger_held(&p);
    h.eigenschaften
        .as_mut()
        .unwrap()
        .insert(Eigenschaft::Klugheit, wert(12.));
    (p, h)
}
fn lehre(p: &mut Regelpaket, sprachen: &[&str]) {
    beruf(p).lehrsprachen = sprachen
        .iter()
        .map(|s| Lehrsprache::Referenz { referenz: r(s) })
        .collect();
}
fn aus(h: &Heldenentwurf, p: &Regelpaket) -> Heldenentwurf {
    werte_heldenentwurf_aus(h, p).unwrap()
}
fn werte(h: &Heldenentwurf) -> [i32; 3] {
    ["sprache-a", "sprache-b", "sprache-c"].map(|s| {
        h.talente
            .as_ref()
            .and_then(|t| t.get(&id(s)))
            .map_or(0, |t| t.endwert)
    })
}
#[test]
fn rollen_und_beide_lehrsprachen_mit_wirksamer_kl() {
    let (mut p, h) = grundlage();
    assert_eq!(werte(&aus(&h, &p)), [10, 8, 0]);
    lehre(&mut p, &["sprache-a", "sprache-c"]);
    let a = aus(&h, &p);
    assert_eq!(werte(&a), [14, 8, 8]);
    assert_eq!(a, aus(&a, &p));
    p.kataloge
        .rasse
        .get_mut(&id("neutrale-rasse"))
        .unwrap()
        .eigenschaftsmodifikatoren
        .insert(RegelEigenschaft::Kl, 1);
    assert_eq!(werte(&aus(&a, &p)), [15, 9, 9]);
    lehre(&mut p, &["sprache-b"]);
    let b = aus(&a, &p);
    assert_eq!(werte(&b), [11, 13, 0]);
    assert!(!b.talente.as_ref().unwrap().contains_key(&id("sprache-c")));
    assert_eq!(b, aus(&b, &p));
}
#[test]
fn nur_vor_der_profession_bekannte_sprachen_erhalten_den_zuschlag() {
    let (mut p, h) = grundlage();
    lehre(&mut p, &["sprache-c"]);
    beruf(&mut p)
        .operationen
        .push(Paketoperation::WertAddieren {
            ziel: Wertziel {
                art: Wertzielart::Sprachwert,
                id: Some(id("sprache-c")),
                eigenschaft: None,
            },
            wert: Wertausdruck::Ganzzahl { wert: 4 },
        });
    let a = aus(&h, &p);
    assert_eq!(werte(&a), [10, 8, 12]);
    assert_eq!(a, aus(&a, &p));
    kultur(&mut p).talentwerte.push(WertOderWahlgruppe::Wert {
        vergabe: Wertvergabe {
            referenz: r("sprache-c"),
            wert: Wertausdruck::Ganzzahl { wert: 3 },
        },
    });
    assert_eq!(werte(&aus(&a, &p)), [10, 8, 11]);
}
#[test]
fn lehrwahl_und_anderer_bonus_gelten_nur_gemeinsam() {
    let (mut p, mut h) = grundlage();
    let gruppe = super::super::sprachschriftwahl::gruppe(
        &id("lehrwahl"),
        1,
        0,
        BTreeSet::from([id("sprache-a"), id("sprache-c")]),
    );
    beruf(&mut p).lehrsprachen = vec![Lehrsprache::Wahl {
        gruppe,
        bonus_andere: Some(4),
    }];
    let wahl = |s: &str| Paketwahl {
        ursprung: referenz(&p, Katalogart::Profession, "neutrale-profession"),
        wahlgruppen_id: id("lehrwahl"),
        gewaehlt: vec![referenz(&p, Katalogart::Fertigkeit, s)],
        punkteverteilung: None,
        sonderfertigkeitsvariante: None,
    };
    for eingabe in [
        vec![],
        vec![wahl("sprache-b")],
        vec![wahl("sprache-c"), wahl("sprache-c")],
    ] {
        h.auswahlen.as_mut().unwrap().paketwahlen = eingabe;
        let a = aus(&h, &p);
        assert!(a
            .pruefergebnisse
            .iter()
            .any(|e| e.code.as_str() == "LEHRSPRACHE_WAHL_UNGUELTIG"));
        assert_eq!(werte(&a), [10, 8, 0]);
    }
    h.auswahlen.as_mut().unwrap().paketwahlen = vec![wahl("sprache-a")];
    let mut a = aus(&h, &p);
    assert_eq!(werte(&a), [14, 8, 4]);
    a.auswahlen.as_mut().unwrap().paketwahlen = vec![wahl("sprache-c")];
    assert_eq!(werte(&aus(&a, &p)), [14, 8, 8]);
}
#[test]
fn ohne_kl_oder_kultur_keine_erfundene_lehrsprache() {
    let (mut p, mut h) = grundlage();
    lehre(&mut p, &["sprache-c"]);
    let k = h.auswahlen.as_mut().unwrap().kultur.take();
    let a = aus(&h, &p);
    assert!(a
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "LEHRSPRACHE_KULTUR_FEHLT"));
    assert_eq!(werte(&a), [0, 0, 0]);
    h.auswahlen.as_mut().unwrap().kultur = k;
    h.eigenschaften
        .as_mut()
        .unwrap()
        .remove(&Eigenschaft::Klugheit);
    let b = aus(&h, &p);
    assert!(b
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "LEHRSPRACHE_KL_FEHLT"));
    assert_eq!(werte(&b), [0, 0, 0]);
}

#[test]
fn eigene_steigerung_darf_geaenderten_startwert_nicht_ueberschreiben() {
    let (mut p, h) = grundlage();
    lehre(&mut p, &["sprache-c"]);
    let mut a = aus(&h, &p);
    let ziel = id("sprache-c");
    a.talente
        .as_mut()
        .unwrap()
        .get_mut(&ziel)
        .unwrap()
        .steigerungen
        .push(Steigerung {
            von: Some(8),
            auf: 9,
            ap_kosten: 0,
            grund: Steigerungsgrund::Wertsteigerung,
            quelle: p.referenzindex.fertigkeit[&ziel].quelle.clone(),
        });
    let mut bezahlt = aus(&a, &p);
    assert_eq!(werte(&bezahlt), [10, 8, 9]);
    assert!(bezahlt.talente.as_ref().unwrap()[&ziel].steigerungen[0].ap_kosten > 0);
    bezahlt
        .eigenschaften
        .as_mut()
        .unwrap()
        .insert(Eigenschaft::Klugheit, wert(14.));
    let neu = aus(&bezahlt, &p);
    assert_eq!(werte(&neu), [12, 10, 10]);
    let kauf = &neu.talente.as_ref().unwrap()[&ziel].steigerungen[0];
    assert_eq!((kauf.von, kauf.auf, kauf.ap_kosten), (Some(8), 9, 0));
    assert!(neu
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "SPRACHE_STEIGERUNG_VERALTET"));
    assert_eq!(neu, aus(&neu, &p));
}
