use super::*;

fn kontextpaket() -> Regelpaket {
    let mut paket = parameterpaket();
    paket.manifest.schema_version = Schemaversion::V13;
    paket
        .referenzindex
        .kultur
        .get_mut(&KatalogId::neu("neutrale-kultur").unwrap())
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V13);
    let quelle = paket
        .kataloge
        .kultur
        .values()
        .next()
        .unwrap()
        .quelle
        .clone();
    let optionen = [false, true]
        .into_iter()
        .zip(["parameter-a", "parameter-b"])
        .map(|(gewaehlt, parameter)| Sonderfertigkeitskontextoption {
            variante: KatalogId::neu(parameter).unwrap(),
            bezeichnung: format!("Kontext {parameter}"),
            voraussetzungen: vec![Bedingung::Katalogauswahl {
                referenz: RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Kulturvariante,
                    id: KatalogId::neu("neutrale-kulturvariante").unwrap(),
                },
                gewaehlt,
            }],
            quelle: quelle.clone(),
        })
        .collect();
    let vergabe = parametervergabe(
        &paket,
        "kontext",
        Sonderfertigkeitsvergabeart::Verbilligt,
        Sonderfertigkeitsparameterbindung::Kontextauswahl {
            beschreibung: "Nur belegte Kontexte wählen.".into(),
            optionen,
        },
    );
    paket
        .kataloge
        .kultur
        .values_mut()
        .next()
        .unwrap()
        .modifikationen
        .push(vergabe);
    paket
}

#[test]
fn kontextangebot_wird_gefiltert_aber_nicht_automatisch_gewaehlt_oder_erworben() {
    let paket = kontextpaket();
    assert!(pruefe_regeldaten(&paket).is_empty());
    let mut held = vollstaendiger_held(&paket);
    held.auswahlen.as_mut().unwrap().kulturvarianten.clear();
    let wahl = paketsonderfertigkeitswahlen(&held, &paket)
        .unwrap()
        .remove(0);
    assert_eq!(wahl.optionen, vec![KatalogId::neu("parameter-a").unwrap()]);
    assert!(wahl.zustand.variante.is_none());
    assert!(wahl.zustand.lernbeleg.is_none());
    assert!(!wahl.zustand.erworben);
    assert!(wahl.kontext.is_some());
}

#[test]
fn kontextwechsel_sperrt_alte_bindung_und_erhaelt_beleg_und_kauf() {
    let paket = kontextpaket();
    let mut held = vollstaendiger_held(&paket);
    held.auswahlen.as_mut().unwrap().kulturvarianten.clear();
    let mut held = werte_heldenentwurf_aus(&held, &paket).unwrap();
    let sf = &mut held.sonderfertigkeiten[0];
    sf.variante = Some(parameterreferenz(&paket, "parameter-a"));
    sf.erworben = true;
    sf.lernbeleg = Some(Sonderfertigkeitslernbeleg {
        reisebeleg: false,
        monate: 12,
        laengere_unterbrechungen: false,
        anerkannt: false,
        begruendung: "Alter Kontext".into(),
    });
    let vorher = sf.clone();
    held.auswahlen.as_mut().unwrap().kulturvarianten = vec![referenz(
        &paket,
        Katalogart::Kulturvariante,
        "neutrale-kulturvariante",
    )];
    let held = werte_heldenentwurf_aus(&held, &paket).unwrap();
    let nachher = &held.sonderfertigkeiten[0];
    assert_eq!(
        nachher.variante.as_ref().and_then(heldenreferenz_id),
        vorher.variante.as_ref().and_then(heldenreferenz_id)
    );
    assert_eq!(nachher.lernbeleg, vorher.lernbeleg);
    assert!(nachher.erworben);
    assert!(!nachher.einsetzbar);
    assert!(held
        .pruefergebnisse
        .iter()
        .any(|p| p.code.as_str() == "SF_VERGABEBINDUNG_UNGUELTIG"));
    assert_eq!(
        paketsonderfertigkeitswahlen(&held, &paket).unwrap()[0].optionen,
        vec![KatalogId::neu("parameter-b").unwrap()]
    );
}

#[test]
fn kontextvertrag_verlangt_neues_schema_und_eindeutige_auspraegungen() {
    let mut paket = kontextpaket();
    paket.manifest.schema_version = Schemaversion::V12;
    assert!(pruefe_regeldaten(&paket)
        .iter()
        .any(|p| p.code.as_str() == "SF_KONTEXT_SCHEMA_UNGUELTIG"));
    paket.manifest.schema_version = Schemaversion::V13;
    let operation = paket
        .kataloge
        .kultur
        .values_mut()
        .next()
        .unwrap()
        .modifikationen
        .last_mut()
        .unwrap();
    let Paketoperation::SonderfertigkeitVergeben {
        variante: Sonderfertigkeitsparameterbindung::Kontextauswahl { optionen, .. },
        ..
    } = operation
    else {
        panic!()
    };
    optionen.push(optionen[0].clone());
    assert!(pruefe_regeldaten(&paket)
        .iter()
        .any(|p| p.code.as_str() == "SF_VERGABE_UNGUELTIG"));
}
