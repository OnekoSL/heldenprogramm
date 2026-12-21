use super::*;

fn paket_mit_grundausruestung() -> Regelpaket {
    let mut p = paket();
    let id = KatalogId::neu("neutrale-profession").unwrap();
    p.manifest.schema_version = Schemaversion::V18;
    p.referenzindex
        .profession
        .get_mut(&id)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V18);
    let profession = p.kataloge.profession.get_mut(&id).unwrap();
    profession
        .operationen
        .push(Paketoperation::Grundausruestung {
            definition: Grundausruestung {
                gegenstaende: vec![Grundausruestungsgegenstand {
                    gegenstand: RegeldatenKatalogreferenz::Aufgeloest {
                        katalogart: Katalogart::Ausruestung,
                        id: KatalogId::neu("neutrales-werkzeug").unwrap(),
                    },
                    anzahl: 20,
                    voraussetzungen: Vec::new(),
                }],
                wahlen: vec![],
                quelle: profession.quelle.clone(),
            },
        });
    p
}

#[test]
fn berechnet_grundausruestungsmenge_stabil_ohne_kauf() {
    let p = paket_mit_grundausruestung();
    let h = werte_heldenentwurf_aus(&vollstaendiger_held(&p), &p).unwrap();
    let a = h.ausruestung.as_ref().unwrap();
    let positionen = a.paketpositionen().collect::<Vec<_>>();
    assert_eq!(positionen.len(), 1);
    assert_eq!(positionen[0].2, 20);
    assert_eq!(
        a.startkapital_silbertaler as f64,
        a.restgeld_silbertaler.wert()
    );
    assert!(a.kauefe.is_empty());
    assert_eq!(werte_heldenentwurf_aus(&h, &p).unwrap(), h);
}

#[test]
fn grundausruestung_ist_an_ausdrueckliches_ursprungsschema_gebunden() {
    let mut p = paket_mit_grundausruestung();
    p.referenzindex
        .profession
        .get_mut(&KatalogId::neu("neutrale-profession").unwrap())
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V17);
    assert!(matches!(
        werte_heldenentwurf_aus(&vollstaendiger_held(&p), &p),
        Err(Regelenginefehler::Paketinkonsistent { detail })
            if detail.contains("GRUNDAUSRUESTUNG_DEFINITION_UNGUELTIG")
    ));
}

fn bedingte_ausruestung(geschlecht: &str, ursprung: Schemaversion) -> Regelpaket {
    let mut p = paket();
    p.manifest.schema_version = Schemaversion::V40;
    let id = KatalogId::neu("neutrale-professionsvariante").unwrap();
    p.referenzindex
        .professionsvariante
        .get_mut(&id)
        .unwrap()
        .ursprungs_schema_version = Some(ursprung);
    let eintrag = p.kataloge.professionsvariante.get_mut(&id).unwrap();
    eintrag.kontextregeln.push(BedingteRegel {
        status: Katalogauswahlstatus::Standard,
        regel: Regelreferenz::Aufgeloest {
            id: RegelId::neu("gen-schritt-04-profession").unwrap(),
        },
        quelle: eintrag.quelle.clone(),
        wenn: Bedingung::Vergleich {
            links: Wertausdruck::Geschlecht,
            operator: Vergleichsoperator::Gleich,
            rechts: Wertausdruck::Text {
                wert: geschlecht.into(),
            },
        },
        dann: vec![Paketoperation::ReferenzHinzufuegen {
            ziel: Sammlungsziel::Ausruestung,
            referenz: RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Ausruestung,
                id: KatalogId::neu("neutrales-werkzeug").unwrap(),
            },
        }],
        sonst: vec![],
    });
    p
}

#[test]
fn bedingte_ausruestung_folgt_geschlecht_und_professionsvariante_einmalig() {
    let p = bedingte_ausruestung("maennlich", Schemaversion::V40);
    let mut h = vollstaendiger_held(&p);
    let variante = referenz(
        &p,
        Katalogart::Professionsvariante,
        "neutrale-professionsvariante",
    );
    use Geschlecht::{Divers, Maennlich, Weiblich};
    for (geschlecht, profil, anzahl) in [
        (Maennlich, false, 0),
        (Maennlich, true, 1),
        (Maennlich, true, 1),
        (Weiblich, true, 0),
        (Divers, true, 0),
        (Maennlich, true, 1),
        (Maennlich, false, 0),
    ] {
        h.geschlecht = Some(geschlecht);
        h.auswahlen.as_mut().unwrap().professionsvarianten =
            profil.then(|| variante.clone()).into_iter().collect();
        h = werte_heldenentwurf_aus(&h, &p).unwrap();
        let a = h.ausruestung.as_ref().unwrap();
        assert_eq!(a.professionspaket.len(), anzahl);
        assert!(a.kauefe.is_empty());
        assert_eq!(
            a.startkapital_silbertaler as f64,
            a.restgeld_silbertaler.wert()
        );
    }
}

#[test]
fn kontextausruestung_ist_erst_ab_schema_40_am_paket_und_ursprung_aktiv() {
    for (schema, ursprung) in [
        (Schemaversion::V40, Schemaversion::V39),
        (Schemaversion::V39, Schemaversion::V39),
    ] {
        let mut p = bedingte_ausruestung("maennlich", ursprung);
        p.manifest.schema_version = schema;
        let mut h = vollstaendiger_held(&p);
        h.geschlecht = Some(Geschlecht::Maennlich);
        h.auswahlen
            .as_mut()
            .unwrap()
            .professionsvarianten
            .push(referenz(
                &p,
                Katalogart::Professionsvariante,
                "neutrale-professionsvariante",
            ));
        let h = werte_heldenentwurf_aus(&h, &p).unwrap();
        assert!(h.ausruestung.unwrap().professionspaket.is_empty());
    }
}

#[test]
fn kontextausruestung_weist_falsches_geschlecht_und_doppelvergabe_ab() {
    for wert in ["unbekannt", "maennlich"] {
        let mut p = bedingte_ausruestung(wert, Schemaversion::V40);
        if wert == "maennlich" {
            let id = KatalogId::neu("neutrale-professionsvariante").unwrap();
            let regeln = &mut p
                .kataloge
                .professionsvariante
                .get_mut(&id)
                .unwrap()
                .kontextregeln;
            regeln.push(regeln[0].clone());
        }
        assert!(matches!(
            werte_heldenentwurf_aus(&vollstaendiger_held(&p), &p),
            Err(Regelenginefehler::Paketinkonsistent { detail })
                if detail.contains("KONTEXTAUSRUESTUNG_UNGUELTIG")
        ));
    }
}
