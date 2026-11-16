use super::*;

const SLOT: &str = "paket-sf:kultur:neutrale-kultur:kontext-fest";

#[test]
fn kontextverlust_entfernt_nur_belegte_ableitung_und_erhaelt_benutzereingaben() {
    let p = kontextpaket();
    let mut h = vollstaendiger_held(&p);
    h.geschlecht = Some(Geschlecht::Maennlich);
    let mut h = werte_heldenentwurf_aus(&h, &p).unwrap();
    h.geschlecht = Some(Geschlecht::Divers);
    assert!(!werte_heldenentwurf_aus(&h, &p)
        .unwrap()
        .sonderfertigkeiten
        .iter()
        .any(|s| s.instanz_id.as_str() == SLOT));
    // Historical/unreleased rules must not identify a removable derived slot.
    let mut alt = p.clone();
    alt.referenzindex
        .kultur
        .values_mut()
        .next()
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V7);
    assert!(werte_heldenentwurf_aus(&h, &alt)
        .unwrap()
        .sonderfertigkeiten
        .iter()
        .any(|s| s.instanz_id.as_str() == SLOT && !s.einsetzbar));
    let mut offen = p.clone();
    let regeln = &mut offen
        .kataloge
        .kultur
        .values_mut()
        .next()
        .unwrap()
        .kontextregeln;
    regeln[1].regel = regeln[0].regel.clone();
    assert!(werte_heldenentwurf_aus(&h, &offen)
        .unwrap()
        .sonderfertigkeiten
        .iter()
        .any(|s| s.instanz_id.as_str() == SLOT && !s.einsetzbar));
    let s = h
        .sonderfertigkeiten
        .iter_mut()
        .find(|s| s.instanz_id.as_str() == SLOT)
        .unwrap();
    s.lernbeleg = Some(Sonderfertigkeitslernbeleg {
        monate: 17,
        reisebeleg: false,
        laengere_unterbrechungen: false,
        anerkannt: false,
        begruendung: "Eingabe erhalten".into(),
    });
    let beleg = s.lernbeleg.clone();
    h.sonderfertigkeiten.push(parameterkauf(&p, "parameter-b"));
    let neu = werte_heldenentwurf_aus(&h, &p).unwrap();
    let sf = neu
        .sonderfertigkeiten
        .iter()
        .find(|s| s.instanz_id.as_str() == SLOT)
        .unwrap();
    assert_eq!(sf.lernbeleg, beleg);
    assert!(!sf.einsetzbar);
    assert!(neu
        .pruefergebnisse
        .iter()
        .any(|r| r.code.as_str() == "SF_VERGABE_VERWAIST"));
    assert!(neu
        .sonderfertigkeiten
        .iter()
        .any(|s| s.herkunft == Sonderfertigkeitsherkunft::Gekauft && s.erworben));
}

fn kontextpaket() -> Regelpaket {
    let mut p = parameterpaket();
    p.manifest.schema_version = Schemaversion::V14;
    p.referenzindex
        .kultur
        .get_mut(&KatalogId::neu("neutrale-kultur").unwrap())
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V14);
    let vergabe = parametervergabe(
        &p,
        "kontext-fest",
        Sonderfertigkeitsvergabeart::Automatisch,
        feste_parameterbindung("parameter-a"),
    );
    let kultur = p
        .kataloge
        .kultur
        .get_mut(&KatalogId::neu("neutrale-kultur").unwrap())
        .unwrap();
    let regel = BedingteRegel {
        regel: Regelreferenz::Aufgeloest {
            id: RegelId::neu(KULTUR_REGEL).unwrap(),
        },
        status: Katalogauswahlstatus::Standard,
        wenn: Bedingung::MindestensEine {
            bedingungen: ["maennlich", "weiblich"]
                .map(|wert| Bedingung::Vergleich {
                    links: Wertausdruck::Geschlecht,
                    operator: Vergleichsoperator::Gleich,
                    rechts: Wertausdruck::Text { wert: wert.into() },
                })
                .to_vec(),
        },
        dann: vec![vergabe],
        sonst: vec![],
        quelle: kultur.quelle.clone(),
    };
    let mut offen = regel.clone();
    offen.regel = serde_json::from_value(serde_json::json!({
        "status": "ausstehend", "grund": "regel-nicht-formalisiert",
        "detail": "Ungeprüftes historisches Vollprofil", "quelle": kultur.quelle,
    }))
    .unwrap();
    offen.dann = vec![Paketoperation::WertAddieren {
        ziel: Wertziel {
            art: Wertzielart::Eigenschaft,
            id: None,
            eigenschaft: Some(RegelEigenschaft::Mu),
        },
        wert: Wertausdruck::Ganzzahl { wert: 90 },
    }];
    kultur.kontextregeln = vec![offen, regel];
    p
}

#[test]
fn aufgeloeste_kultur_sf_aktiviert_keine_ungeprueften_nachbarregeln() {
    let p = kontextpaket();
    assert!(pruefe_regeldaten(&p).is_empty());
    let mut baseline = p.clone();
    baseline
        .kataloge
        .kultur
        .values_mut()
        .next()
        .unwrap()
        .kontextregeln
        .remove(0);
    for g in [Geschlecht::Maennlich, Geschlecht::Weiblich] {
        let mut h = vollstaendiger_held(&p);
        h.geschlecht = Some(g);
        let result = werte_heldenentwurf_aus(&h, &p).unwrap();
        assert_eq!(
            result.eigenschaften,
            werte_heldenentwurf_aus(&h, &baseline)
                .unwrap()
                .eigenschaften
        );
        assert_eq!(
            result
                .sonderfertigkeiten
                .iter()
                .filter(|s| s.instanz_id.as_str() == SLOT)
                .count(),
            1
        );
        assert!(result
            .pruefergebnisse
            .iter()
            .any(|r| r.code.as_str() == "KONTEXTREGEL_NICHT_FREIGEGEBEN"));
    }
}

#[test]
fn unbelegter_oder_historischer_kulturkontext_erzeugt_keine_sf() {
    let p = kontextpaket();
    for g in [None, Some(Geschlecht::Divers)] {
        let mut h = vollstaendiger_held(&p);
        h.geschlecht = g;
        assert!(!werte_heldenentwurf_aus(&h, &p)
            .unwrap()
            .sonderfertigkeiten
            .iter()
            .any(|s| s.instanz_id.as_str() == SLOT));
    }
    let mut alt = p.clone();
    alt.referenzindex
        .kultur
        .values_mut()
        .next()
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V7);
    let mut h = vollstaendiger_held(&alt);
    h.geschlecht = Some(Geschlecht::Maennlich);
    assert!(!werte_heldenentwurf_aus(&h, &alt)
        .unwrap()
        .sonderfertigkeiten
        .iter()
        .any(|s| s.instanz_id.as_str() == SLOT));
}

#[test]
fn gleicher_kulturplatz_behaelt_beleg_bei_wechsel_innerhalb_der_bedingung() {
    let p = kontextpaket();
    let mut h = vollstaendiger_held(&p);
    h.geschlecht = Some(Geschlecht::Maennlich);
    let mut h = werte_heldenentwurf_aus(&h, &p).unwrap();
    let sf = h
        .sonderfertigkeiten
        .iter_mut()
        .find(|s| s.instanz_id.as_str() == SLOT)
        .unwrap();
    sf.lernbeleg = Some(Sonderfertigkeitslernbeleg {
        monate: 17,
        reisebeleg: false,
        laengere_unterbrechungen: false,
        anerkannt: false,
        begruendung: "Dokumentierte Biografie".into(),
    });
    let vorher = sf.clone();
    h.geschlecht = Some(Geschlecht::Weiblich);
    let neu = werte_heldenentwurf_aus(&h, &p).unwrap();
    let sf = neu
        .sonderfertigkeiten
        .iter()
        .find(|s| s.instanz_id.as_str() == SLOT)
        .unwrap();
    assert_eq!(sf.lernbeleg, vorher.lernbeleg);
    assert_eq!(sf.variante, vorher.variante);
    assert_eq!(sf.zahlungswaehrung, Zahlungswaehrung::Enthalten);
}
