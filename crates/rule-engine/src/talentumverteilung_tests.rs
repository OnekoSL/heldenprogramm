use super::*;

fn id(s: &str) -> KatalogId {
    KatalogId::neu(s).unwrap()
}
fn testpaket() -> Regelpaket {
    serde_json::from_slice(include_bytes!("../tests/fixtures/talentwahl.rulepack.json")).unwrap()
}
fn definition(p: &mut Regelpaket) -> &mut Talentumverteilung {
    let Paketoperation::TalentwahlUmverteilung { definition } = &mut p
        .kataloge
        .profession
        .get_mut(&id("neutrale-profession"))
        .unwrap()
        .operationen[1]
    else {
        panic!()
    };
    definition
}
fn wahl(p: &Regelpaket, g: &str, talente: &[&str]) -> Paketwahl {
    Paketwahl {
        sonderfertigkeitsvariante: None,
        ursprung: referenz(p, Katalogart::Profession, "neutrale-profession"),
        wahlgruppen_id: id(&format!("neutrale-wahl-{g}")),
        gewaehlt: talente
            .iter()
            .map(|t| referenz(p, Katalogart::Fertigkeit, t))
            .collect(),
        punkteverteilung: None,
    }
}
fn held(p: &Regelpaket) -> Heldenentwurf {
    let mut h = vollstaendiger_held(p);
    h.auswahlen.as_mut().unwrap().paketwahlen = vec![
        wahl(p, "vier", &["talent-a"]),
        wahl(p, "zwei", &["talent-b"]),
        wahl(p, "eins", &["talent-c", "talent-d"]),
        wahl(p, "umverteilung-talent-a", &["talent-e"]),
    ];
    h
}
fn wert(h: &Heldenentwurf, t: &str) -> i32 {
    h.talente
        .as_ref()
        .and_then(|ts| ts.get(&id(t)))
        .and_then(|t| t.startwert_aus_paketen)
        .unwrap_or(0)
}
fn pruefe(h: &Heldenentwurf, p: &Regelpaket) -> Heldenentwurf {
    werte_heldenentwurf_aus(h, p).unwrap()
}
fn atomar(h: &Heldenentwurf, p: &Regelpaket, code: &str) {
    let h = pruefe(h, p);
    assert!(
        h.pruefergebnisse.iter().any(|e| e.code.as_str() == code),
        "{:?}",
        h.pruefergebnisse
    );
    assert_eq!(wert(&h, "talent-a"), 7); // Kultur +5 und ursprÃ¼ngliche Profession +2.
    assert_eq!(wert(&h, "talent-c"), 0);
    assert_eq!(wert(&h, "talent-e"), 0);
}
#[test]
fn talentwahl_verschiebt_nur_eigenen_bonus_und_ist_idempotent() {
    let p = testpaket();
    let h = pruefe(&held(&p), &p);
    assert_eq!(
        [
            wert(&h, "talent-a"),
            wert(&h, "talent-b"),
            wert(&h, "talent-c"),
            wert(&h, "talent-d"),
            wert(&h, "talent-e")
        ],
        [9, 2, 1, 1, 2]
    );
    assert_eq!(pruefe(&h, &p), h);
}
#[test]
fn talentwahl_unvollstaendige_umverteilung_vergibt_keine_teilboni() {
    let p = testpaket();
    let mut h = held(&p);
    h.auswahlen.as_mut().unwrap().paketwahlen.pop();
    atomar(&h, &p, "TALENTWAHL_UNVOLLSTAENDIG");
}
#[test]
fn talentwahl_doppelte_ziele_und_gruppen_sind_unwirksam() {
    let p = testpaket();
    let mut h = held(&p);
    h.auswahlen.as_mut().unwrap().paketwahlen[1] = wahl(&p, "zwei", &["talent-a"]);
    atomar(&h, &p, "TALENTWAHL_DOPPELT");
    let mut h = held(&p);
    let w = h.auswahlen.as_ref().unwrap().paketwahlen[0].clone();
    h.auswahlen.as_mut().unwrap().paketwahlen.push(w);
    atomar(&h, &p, "TALENTWAHL_UNGUELTIG");
}
#[test]
fn talentwahl_exakte_kardinalitaet_und_keine_freie_verteilung() {
    let p = testpaket();
    for n in [0, 1, 3] {
        let mut h = held(&p);
        h.auswahlen.as_mut().unwrap().paketwahlen[2]
            .gewaehlt
            .resize(n, referenz(&p, Katalogart::Fertigkeit, "talent-f"));
        atomar(&h, &p, "TALENTWAHL_UNGUELTIG");
    }
    let mut h = held(&p);
    h.auswahlen.as_mut().unwrap().paketwahlen[3].punkteverteilung =
        Some(BTreeMap::from([(id("talent-e"), 1)]));
    atomar(&h, &p, "TALENTWAHL_UNGUELTIG");
}
#[test]
fn talentwahl_fremde_talente_und_selbstziel_werden_abgewiesen() {
    let p = testpaket();
    for (t, c) in [
        ("neutrales-talent", "TALENTWAHL_UNGUELTIG"),
        ("talent-a", "TALENTUMVERTEILUNG_SELBSTZIEL"),
    ] {
        let mut h = held(&p);
        h.auswahlen.as_mut().unwrap().paketwahlen[3] = wahl(&p, "umverteilung-talent-a", &[t]);
        atomar(&h, &p, c);
    }
}
#[test]
fn talentwahl_variantensnapshot_erzeugt_keine_kaskaden() {
    let p = testpaket();
    let mut h = held(&p);
    let a = h.auswahlen.as_mut().unwrap();
    a.professionsvarianten = vec![referenz(
        &p,
        Katalogart::Professionsvariante,
        "neutrale-professionsvariante",
    )];
    a.paketwahlen[3] = wahl(&p, "umverteilung-talent-a", &["talent-b"]);
    a.paketwahlen
        .push(wahl(&p, "umverteilung-talent-b", &["talent-a"]));
    let normal = pruefe(&h, &p);
    assert_eq!(
        [wert(&normal, "talent-a"), wert(&normal, "talent-b")],
        [10, 4]
    );
    h.auswahlen.as_mut().unwrap().paketwahlen.reverse();
    assert_eq!(pruefe(&h, &p).talente, normal.talente);
}
#[test]
fn talentwahl_mehrere_quellen_duerfen_dasselbe_ziel_haben() {
    let p = testpaket();
    let mut h = held(&p);
    let a = h.auswahlen.as_mut().unwrap();
    a.professionsvarianten = vec![referenz(
        &p,
        Katalogart::Professionsvariante,
        "neutrale-professionsvariante",
    )];
    a.paketwahlen
        .push(wahl(&p, "umverteilung-talent-b", &["talent-e"]));
    let h = pruefe(&h, &p);
    assert_eq!(wert(&h, "talent-e"), 3);
    assert_eq!(wert(&h, "talent-b"), 2);
}
#[test]
fn talentwahl_abgleich_meldet_entfallene_umverteilung() {
    let p = testpaket();
    let mut h = held(&p);
    h.auswahlen.as_mut().unwrap().paketwahlen[0] = wahl(&p, "vier", &["talent-f"]);
    atomar(&h, &p, "TALENTWAHL_VERALTET");
    let a =
        gleiche_heldenentwurf_nach_aenderung_ab(&h, &p, Erstellungsschritt::Profession).unwrap();
    assert!(!a.verworfene_folgeentscheidungen.is_empty());
    assert_eq!(a.heldenentwurf.auswahlen.unwrap().paketwahlen.len(), 3);
}
#[test]
fn talentwahl_projektion_verlangt_nur_betroffene_umverteilungen() {
    let p = testpaket();
    let mut h = held(&p);
    let angebote = aktive_paketwahlgruppen(&h, &p);
    assert_eq!(angebote.len(), 4);
    assert!(!angebote.last().unwrap().gruppe.optionen.iter().any(
        |r| matches!(r,RegeldatenKatalogreferenz::Aufgeloest{id: t,..} if t==&id("talent-a"))
    ));
    h.auswahlen.as_mut().unwrap().paketwahlen.clear();
    assert_eq!(aktive_paketwahlgruppen(&h, &p).len(), 3);
}
#[test]
fn talentwahl_schema_und_quellversion_muessen_beide_neu_sein() {
    for manifest in [true, false] {
        let mut p = testpaket();
        if manifest {
            p.manifest.schema_version = Schemaversion::V14;
        } else {
            p.referenzindex
                .profession
                .get_mut(&id("neutrale-profession"))
                .unwrap()
                .ursprungs_schema_version = Some(Schemaversion::V14);
        }
        assert!(matches!(
            werte_heldenentwurf_aus(&held(&p), &p),
            Err(Regelenginefehler::Paketinkonsistent { .. })
        ));
        assert!(aktive_paketwahlgruppen(&held(&p), &p).is_empty());
    }
}
#[test]
fn talentwahl_fehlende_oder_verfaelschte_quellboni_bleiben_unwirksam() {
    for art in 0..5 {
        let mut p = testpaket();
        let d = definition(&mut p);
        match art {
            0 => {
                d.quellboni.remove(0);
            }
            1 => d.quellboni[0].bonus = 3,
            2 => d.stufen[0].bonus = 0,
            3 => d.stufen[1].id = d.stufen[0].id.clone(),
            _ => d
                .talente
                .insert(id("neutrale-kenntnis"))
                .then_some(())
                .unwrap(),
        };
        assert!(matches!(
            werte_heldenentwurf_aus(&held(&p), &p),
            Err(Regelenginefehler::Paketinkonsistent { .. })
        ));
    }
}
#[test]
fn talentwahl_doppelte_definition_vergibt_keinen_bonus() {
    let mut p = testpaket();
    let ops = &mut p
        .kataloge
        .profession
        .get_mut(&id("neutrale-profession"))
        .unwrap()
        .operationen;
    ops.push(ops[1].clone());
    assert!(matches!(
        werte_heldenentwurf_aus(&held(&p), &p),
        Err(Regelenginefehler::Paketinkonsistent { .. })
    ));
}
