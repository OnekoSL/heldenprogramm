use super::*;

fn id(s: &str) -> KatalogId {
    KatalogId::neu(s).unwrap()
}
fn datenref(s: &str) -> RegeldatenKatalogreferenz {
    RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Merkmal,
        id: id(s),
    }
}
fn paket() -> Regelpaket {
    let mut p: Regelpaket =
        serde_json::from_slice(include_bytes!("../tests/fixtures/talentwahl.rulepack.json"))
            .unwrap();
    p.manifest.schema_version = Schemaversion::V16;
    for s in ["punkte-a", "punkte-b"] {
        let mut d = p.kataloge.merkmal[&id("neutrales-merkmal")].clone();
        d.id = id(s);
        d.anzeig_name = s.into();
        d.art = Merkmalsart::Nachteil;
        d.auspraegung = Merkmalsdefinitionauspraegung::Punkte;
        d.punktebereich = Some(Punktebereich {
            minimum: 4,
            maximum: 11,
        });
        d.marker.schlechte_eigenschaft = true;
        d.gp_berechnung = Wertausdruck::Merkmalswert {
            merkmal: datenref(s),
        };
        let mut i = p.referenzindex.merkmal[&id("neutrales-merkmal")].clone();
        i.anzeig_name = s.into();
        i.ursprungs_schema_version = Some(Schemaversion::V16);
        p.referenzindex.merkmal.insert(id(s), i);
        p.kataloge.merkmal.insert(id(s), d);
    }
    p.referenzindex
        .profession
        .get_mut(&id("neutrale-profession"))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V16);
    let quelle = p.kataloge.profession[&id("neutrale-profession")]
        .quelle
        .clone();
    p.kataloge
        .profession
        .get_mut(&id("neutrale-profession"))
        .unwrap()
        .operationen = vec![Paketoperation::MerkmalVergeben {
        definition: Merkmalsvergabe {
            id: id("punktewahl"),
            beschreibung: "Punktewahl".into(),
            wert: 4,
            quelle,
            auswahl: Merkmalsauswahl::Wahl {
                optionen: vec![datenref("punkte-a"), datenref("punkte-b")],
            },
        },
    }];
    p.manifest.eintragsanzahlen.merkmal = p.kataloge.merkmal.len() as u32;
    p
}
fn held(p: &Regelpaket, ziele: &[&str]) -> Heldenentwurf {
    let mut h = vollstaendiger_held(p);
    h.auswahlen.as_mut().unwrap().paketwahlen = vec![Paketwahl {
        sonderfertigkeitsvariante: None,
        ursprung: referenz(p, Katalogart::Profession, "neutrale-profession"),
        wahlgruppen_id: id("punktewahl"),
        gewaehlt: ziele
            .iter()
            .map(|s| referenz(p, Katalogart::Merkmal, s))
            .collect(),
        punkteverteilung: None,
    }];
    h
}
fn aus(h: &Heldenentwurf, p: &Regelpaket) -> Heldenentwurf {
    werte_heldenentwurf_aus(h, p).unwrap()
}
fn automatisch(h: &Heldenentwurf) -> Vec<&Merkmalswahl> {
    h.nachteile
        .iter()
        .flatten()
        .filter(|m| m.automatisch)
        .collect()
}

#[test]
fn punktmerkmale_ausdrueckliche_alternativen_ohne_gp_und_idempotent() {
    let p = paket();
    assert!(!pruefe_regeldaten(&p)
        .iter()
        .any(|e| e.code.as_str().contains("MERKMAL")));
    for s in ["punkte-a", "punkte-b"] {
        let h = aus(&held(&p, &[s]), &p);
        assert_eq!(automatisch(&h).len(), 1);
        let m = automatisch(&h)[0];
        assert_eq!(m.auspraegung, Merkmalsauspraegung::Integer(4));
        assert_eq!(m.gp_wert_effektiv, 0);
        assert!(!m.zaehlt_zum_nachteil_limit && !m.zaehlt_zum_schlechte_eigenschaft_limit);
        assert_eq!(h, aus(&h, &p));
    }
}
#[test]
fn punktmerkmale_ungueltige_wahlen_vergeben_nichts() {
    let p = paket();
    for ziele in [
        vec![],
        vec!["punkte-a", "punkte-b"],
        vec!["punkte-a", "punkte-a"],
        vec!["neutrales-merkmal"],
    ] {
        let h = aus(&held(&p, &ziele), &p);
        assert!(automatisch(&h).is_empty());
        assert!(h
            .pruefergebnisse
            .iter()
            .any(|e| e.code.as_str() == "MERKMALSWAHL_UNGUELTIG"));
    }
    let mut h = held(&p, &["punkte-a"]);
    let w = h.auswahlen.as_ref().unwrap().paketwahlen[0].clone();
    h.auswahlen.as_mut().unwrap().paketwahlen.push(w);
    assert!(automatisch(&aus(&h, &p)).is_empty());
    h.auswahlen.as_mut().unwrap().paketwahlen.pop();
    h.auswahlen.as_mut().unwrap().paketwahlen[0].punkteverteilung =
        Some(BTreeMap::from([(id("punkte-a"), 99)]));
    assert!(automatisch(&aus(&h, &p)).is_empty());
}
#[test]
fn punktmerkmale_nur_zusaetzliche_punkte_werden_bezahlt() {
    let p = paket();
    let mut h = aus(&held(&p, &["punkte-a"]), &p);
    let mut eigen = automatisch(&h)[0].clone();
    eigen.automatisch = false;
    eigen.herkunft = Merkmalsherkunft::Gewaehlt;
    eigen.instanz_id = InstanzId::neu("eigener-anteil").unwrap();
    eigen.auspraegung = Merkmalsauspraegung::Integer(3);
    h.nachteile.as_mut().unwrap().push(eigen);
    let h = aus(&h, &p);
    let m = h
        .nachteile
        .as_ref()
        .unwrap()
        .iter()
        .find(|m| !m.automatisch)
        .unwrap();
    assert_eq!(m.gp_wert_effektiv, 3);
    assert!(m.zaehlt_zum_schlechte_eigenschaft_limit);
    let k = Auswertungskontext {
        held: &h,
        gewaehlt: ausgewaehlte_ids(&h),
        magiestatus: magiestatus(&p, &h),
    };
    assert_eq!(
        werte_ausdruck_aus(
            &Wertausdruck::Merkmalswert {
                merkmal: datenref("punkte-a")
            },
            &k
        )
        .unwrap(),
        Ausdruckswert::Zahl(7.0)
    );
    let mut wechsel = h.clone();
    wechsel.auswahlen.as_mut().unwrap().profession = None;
    let abgleich =
        gleiche_heldenentwurf_nach_aenderung_ab(&wechsel, &p, Erstellungsschritt::Profession)
            .unwrap();
    assert!(abgleich
        .verworfene_folgeentscheidungen
        .iter()
        .any(|v| v.art == Folgeentscheidungsart::AutomatischesMerkmal));
    assert!(automatisch(&abgleich.heldenentwurf).is_empty());
    let eigen = &abgleich.heldenentwurf.nachteile.as_ref().unwrap()[0];
    assert_eq!(eigen.instanz_id.as_str(), "eigener-anteil");
    assert_eq!(eigen.gp_wert_effektiv, 0);
    assert!(abgleich
        .heldenentwurf
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "PUNKTMERKMAL_BEITRAG_UNGUELTIG"));
}
#[test]
fn punktmerkmale_historische_quellversion_aktiviert_keine_neue_regel() {
    let mut p = paket();
    p.referenzindex
        .profession
        .get_mut(&id("neutrale-profession"))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V15);
    assert!(werte_heldenentwurf_aus(&held(&p, &["punkte-a"]), &p).is_err());
    assert!(pruefe_regeldaten(&p)
        .iter()
        .any(|e| e.code.as_str() == "MERKMALSVERGABE_UNGUELTIG"));
}
#[test]
fn punktmerkmale_manipulierte_ableitungen_werden_neu_berechnet() {
    let p = paket();
    let mut h = aus(&held(&p, &["punkte-a"]), &p);
    h.nachteile.as_mut().unwrap()[0].auspraegung = Merkmalsauspraegung::Integer(99);
    h.nachteile.as_mut().unwrap()[0].gp_wert_effektiv = 99;
    let h = aus(&h, &p);
    assert_eq!(
        automatisch(&h)[0].auspraegung,
        Merkmalsauspraegung::Integer(4)
    );
    assert_eq!(automatisch(&h)[0].gp_wert_effektiv, 0);
}
