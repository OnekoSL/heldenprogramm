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
