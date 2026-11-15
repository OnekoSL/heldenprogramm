use super::*;
use heldenprogramm_domain::{
    Auswahlen, Regelprofil, RegelprofilId, Sonderfertigkeitslernbeleg, Sonderfertigkeitszustand,
    Zahlungswaehrung,
};
use heldenprogramm_rule_engine::werte_heldenentwurf_aus;
use serde_json::json;

const FEST_A: &str = "paket-sf:kultur:neutrale-kultur:fest-a";
const FEST_B: &str = "paket-sf:kultur:neutrale-kultur:fest-b";
const WAHL: &str = "paket-sf:kultur:neutrale-kultur:wahl";
const OHNE_BELEG: &str = "paket-sf:kultur:neutrale-kultur:ohne-beleg";
const FREMDE_PROFESSION: &str = "paket-sf:profession:neutrale-profession:fest";

fn beleg(monate: u16) -> Sonderfertigkeitslernbeleg {
    Sonderfertigkeitslernbeleg {
        monate,
        laengere_unterbrechungen: true,
        anerkannt: true,
        begruendung: "Die dokumentierten Unterbrechungen sind anerkannt.".into(),
    }
}

fn sf<'a>(held: &'a Heldenentwurf, instanz: &str) -> &'a Sonderfertigkeitszustand {
    held.sonderfertigkeiten
        .iter()
        .find(|sf| sf.instanz_id.as_str() == instanz)
        .unwrap()
}

fn sf_mut<'a>(held: &'a mut Heldenentwurf, instanz: &str) -> &'a mut Sonderfertigkeitszustand {
    held.sonderfertigkeiten
        .iter_mut()
        .find(|sf| sf.instanz_id.as_str() == instanz)
        .unwrap()
}

fn variante(paket: &Regelpaket, id: &str) -> Katalogreferenz {
    let mut referenz = referenz(
        paket,
        Katalogart::Sonderfertigkeit,
        "neutrale-sonderfertigkeit",
    )
    .unwrap();
    if let Katalogreferenz::Aufgeloest { id: ziel, .. } = &mut referenz {
        *ziel = katalog_id(id);
    }
    referenz
}

fn testfall() -> (Regelpaket, Heldenentwurf) {
    let mut wert: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../rule-engine/tests/fixtures/neutral.rulepack.json"
    ))
    .unwrap();
    wert["manifest"]["schema_version"] = json!(11);
    let quelle =
        wert["kataloge"]["sonderfertigkeit"]["neutrale-sonderfertigkeit"]["quelle"].clone();
    let definition = &mut wert["kataloge"]["sonderfertigkeit"]["neutrale-sonderfertigkeit"];
    definition["voraussetzungen"] = json!([]);
    definition["aufenthalt_monate"] = json!(12);
    definition["varianten"] = json!(["ort-a", "ort-b", "ort-c", "ort-d"].map(|id| json!({
        "id": id, "anzeig_name": id, "voraussetzungen": [],
        "verbreitung": null, "kosten": null, "quelle": quelle,
    })));
    let mut ohne_beleg = definition.clone();
    ohne_beleg["id"] = json!("neutrale-ohne-beleg");
    ohne_beleg["aufenthalt_monate"] = serde_json::Value::Null;
    wert["kataloge"]["sonderfertigkeit"]["neutrale-ohne-beleg"] = ohne_beleg;
    wert["referenzindex"]["sonderfertigkeit"]["neutrale-ohne-beleg"] =
        wert["referenzindex"]["sonderfertigkeit"]["neutrale-sonderfertigkeit"].clone();
    wert["manifest"]["eintragsanzahlen"]["sonderfertigkeit"] = json!(2);
    let vergabe = |id: &str, parent: &str, bindung: serde_json::Value| {
        json!({
            "operation": "sonderfertigkeit-vergeben", "id": id,
            "sonderfertigkeit": { "status": "aufgeloest", "katalogart": "sonderfertigkeit", "id": parent },
            "vergabe": "automatisch", "variante": bindung, "quelle": quelle,
        })
    };
    wert["kataloge"]["kultur"]["neutrale-kultur"]["modifikationen"] = json!([
        vergabe(
            "fest-a",
            "neutrale-sonderfertigkeit",
            json!({ "art": "fest", "id": "ort-a" })
        ),
        vergabe(
            "fest-b",
            "neutrale-sonderfertigkeit",
            json!({ "art": "fest", "id": "ort-b" })
        ),
        vergabe(
            "wahl",
            "neutrale-sonderfertigkeit",
            json!({ "art": "auswahl", "optionen": ["ort-a", "ort-b", "ort-c"] })
        ),
        vergabe(
            "ohne-beleg",
            "neutrale-ohne-beleg",
            json!({ "art": "auswahl", "optionen": ["ort-a", "ort-b"] })
        ),
    ]);
    wert["kataloge"]["profession"]["neutrale-profession"]["operationen"] = json!([vergabe(
        "fest",
        "neutrale-sonderfertigkeit",
        json!({ "art": "fest", "id": "ort-a" })
    ),]);
    let paket: Regelpaket = serde_json::from_value(wert).unwrap();
    let mut held = Heldenentwurf::neu(
        paket.manifest.regelversion.clone(),
        Regelprofil {
            id: RegelprofilId::neu("standard").unwrap(),
            standardregeln_aktiv: true,
            optionale_regeln: BTreeSet::new(),
            spielleiterentscheidungen: BTreeSet::new(),
        },
    );
    held.auswahlen = Some(Auswahlen {
        rasse: Some(referenz(&paket, Katalogart::Rasse, "neutrale-rasse").unwrap()),
        kultur: Some(referenz(&paket, Katalogart::Kultur, "neutrale-kultur").unwrap()),
        profession: Some(referenz(&paket, Katalogart::Profession, "neutrale-profession").unwrap()),
        ..Default::default()
    });
    let mut held = werte_heldenentwurf_aus(&held, &paket).unwrap();
    for instanz in [FEST_A, FEST_B, WAHL, FREMDE_PROFESSION] {
        sf_mut(&mut held, instanz).lernbeleg = Some(beleg(12));
    }
    sf_mut(&mut held, WAHL).variante = Some(variante(&paket, "ort-c"));
    let mut gekauft = sf(&held, FEST_A).clone();
    gekauft.instanz_id = InstanzId::neu("gekauft").unwrap();
    gekauft.herkunft = Sonderfertigkeitsherkunft::Gekauft;
    gekauft.zahlungswaehrung = Zahlungswaehrung::Gp;
    gekauft.variante = Some(variante(&paket, "ort-d"));
    gekauft.lernbeleg = Some(beleg(18));
    held.sonderfertigkeiten.push(gekauft);
    (
        paket.clone(),
        werte_heldenentwurf_aus(&held, &paket).unwrap(),
    )
}

fn uebernehmen(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    auswahl: WizardPaketaenderungDto,
) -> Result<Heldenentwurf, WizardAenderungsfehler> {
    wende_wizardaenderung_an(held, paket, WizardAenderungDto::Paketauswahl { auswahl })
        .map(|e| e.heldenentwurf)
}

fn kontextfall() -> (Regelpaket, Heldenentwurf) {
    use heldenprogramm_rule_data::{
        Paketoperation, Schemaversion, Sonderfertigkeitskontextoption,
        Sonderfertigkeitsparameterbindung,
    };
    let (mut paket, mut held) = testfall();
    paket.manifest.schema_version = Schemaversion::V13;
    paket
        .referenzindex
        .kultur
        .get_mut(&katalog_id("neutrale-kultur"))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V13);
    let Paketoperation::SonderfertigkeitVergeben {
        variante: bindung,
        quelle,
        ..
    } = &mut paket
        .kataloge
        .kultur
        .get_mut(&katalog_id("neutrale-kultur"))
        .unwrap()
        .modifikationen[2]
    else {
        panic!()
    };
    *bindung = Sonderfertigkeitsparameterbindung::Kontextauswahl {
        beschreibung: "Nur belegte Kontexte.".into(),
        optionen: ["ort-a", "ort-b"]
            .map(|id| Sonderfertigkeitskontextoption {
                variante: katalog_id(id),
                bezeichnung: format!("Kontext {id}"),
                voraussetzungen: vec![],
                quelle: quelle.clone(),
            })
            .to_vec(),
    };
    sf_mut(&mut held, WAHL).variante = Some(variante(&paket, "ort-a"));
    (paket, held)
}

#[test]
fn kontextformular_projeziert_quelle_und_leert_beleg_beim_bewussten_wechsel() {
    let (paket, held) = kontextfall();
    let form = formular(&held, &paket, WizardPaketbereich::Kultur);
    let w = form
        .sonderfertigkeitswahlen
        .iter()
        .find(|w| w.instanz_id.as_str() == WAHL)
        .unwrap();
    assert_eq!(
        w.kontext.as_ref().unwrap().optionen[0].anzeig_name,
        "Kontext ort-a"
    );
    assert_eq!(w.optionen[0].anzeig_name, "ort-a");
    let mut a = form.aktuelle_auswahl;
    a.sonderfertigkeitswahlen
        .insert(InstanzId::neu(WAHL).unwrap(), Some(katalog_id("ort-b")));
    a.sonderfertigkeitsbelege
        .remove(&InstanzId::neu(WAHL).unwrap());
    let neu = uebernehmen(&held, &paket, a).unwrap();
    assert!(sf(&neu, WAHL).lernbeleg.is_none());
    assert_eq!(sf(&neu, FEST_A).lernbeleg, sf(&held, FEST_A).lernbeleg);
}

#[test]
fn kontextprofilwechsel_akzeptiert_formular_altwerte_als_unwirksamen_konflikt() {
    use heldenprogramm_rule_data::{
        Bedingung, Paketoperation, RegeldatenKatalogreferenz, Sonderfertigkeitsparameterbindung,
        Sonderfertigkeitsvergabeart,
    };
    let (mut paket, mut held) = kontextfall();
    let Paketoperation::SonderfertigkeitVergeben {
        variante: Sonderfertigkeitsparameterbindung::Kontextauswahl { optionen, .. },
        vergabe,
        ..
    } = &mut paket
        .kataloge
        .kultur
        .get_mut(&katalog_id("neutrale-kultur"))
        .unwrap()
        .modifikationen[2]
    else {
        panic!()
    };
    *vergabe = Sonderfertigkeitsvergabeart::Verbilligt;
    for (option, gewaehlt) in optionen.iter_mut().zip([false, true]) {
        option.voraussetzungen = vec![Bedingung::Katalogauswahl {
            referenz: RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Kulturvariante,
                id: katalog_id("neutrale-kulturvariante"),
            },
            gewaehlt,
        }];
    }
    for erworben in [false, true] {
        sf_mut(&mut held, WAHL).erworben = erworben;
        let vorher = werte_heldenentwurf_aus(&held, &paket).unwrap();
        let mut a = aktueller_entwurf(&vorher, &paket, WizardPaketbereich::Kultur);
        a.varianten.push(schluessel(
            Katalogart::Kulturvariante,
            &katalog_id("neutrale-kulturvariante"),
        ));
        let neu = uebernehmen(&vorher, &paket, a.clone()).unwrap();
        assert_eq!(sf(&neu, WAHL).variante, sf(&vorher, WAHL).variante);
        assert_eq!(sf(&neu, WAHL).lernbeleg, sf(&vorher, WAHL).lernbeleg);
        assert_eq!(sf(&neu, WAHL).erworben, erworben);
        assert!(!sf(&neu, WAHL).einsetzbar);
        let form = formular(&neu, &paket, WizardPaketbereich::Kultur);
        let wahl = form
            .sonderfertigkeitswahlen
            .iter()
            .find(|w| w.instanz_id.as_str() == WAHL)
            .unwrap();
        assert_eq!(
            wahl.optionen
                .iter()
                .map(|o| o.id.as_str())
                .collect::<Vec<_>>(),
            vec!["ort-b"]
        );
        assert_eq!(
            uebernehmen(&neu, &paket, form.aktuelle_auswahl).unwrap(),
            neu
        );
        a.sonderfertigkeitswahlen
            .insert(InstanzId::neu(WAHL).unwrap(), Some(katalog_id("ort-d")));
        assert!(uebernehmen(&vorher, &paket, a).is_err());
    }
    // Auch noch nicht übernommene, zuvor angebotene Eingaben sind zulässig.
    let mut ohne_altwert = held.clone();
    sf_mut(&mut ohne_altwert, WAHL).variante = None;
    sf_mut(&mut ohne_altwert, WAHL).lernbeleg = None;
    let mut a = aktueller_entwurf(&ohne_altwert, &paket, WizardPaketbereich::Kultur);
    a.varianten.push(schluessel(
        Katalogart::Kulturvariante,
        &katalog_id("neutrale-kulturvariante"),
    ));
    a.sonderfertigkeitswahlen
        .insert(InstanzId::neu(WAHL).unwrap(), Some(katalog_id("ort-a")));
    a.sonderfertigkeitsbelege
        .insert(InstanzId::neu(WAHL).unwrap(), Some(beleg(18)));
    let neu = uebernehmen(&ohne_altwert, &paket, a).unwrap();
    assert_eq!(
        sf(&neu, WAHL).variante.as_ref().and_then(referenz_id),
        Some("ort-a")
    );
    assert_eq!(sf(&neu, WAHL).lernbeleg, Some(beleg(18)));
    assert!(!sf(&neu, WAHL).einsetzbar);
}

#[test]
fn feste_sf_zeigen_kanonische_bindung_und_nur_belegpflichtige_slots_erhalten_belegmaps() {
    let (paket, held) = testfall();
    let vorher = held.clone();
    let form = formular(&held, &paket, WizardPaketbereich::Kultur);
    let fest = form
        .sonderfertigkeitswahlen
        .iter()
        .find(|w| w.instanz_id.as_str() == FEST_A)
        .unwrap();
    assert!(fest.bindung_fest);
    assert_eq!(
        fest.vergabe,
        heldenprogramm_rule_data::Sonderfertigkeitsvergabeart::Automatisch
    );
    assert!(fest.erworben);
    assert_eq!(
        fest.optionen
            .iter()
            .map(|o| o.id.as_str())
            .collect::<Vec<_>>(),
        vec!["ort-a"]
    );
    assert_eq!(fest.aufenthalt_minimum_monate, Some(12));
    assert_eq!(fest.aktueller_lernbeleg, Some(beleg(12)));
    assert!(form
        .aktuelle_auswahl
        .sonderfertigkeitswahlen
        .keys()
        .all(|id| ![FEST_A, FEST_B].contains(&id.as_str())));
    assert_eq!(form.aktuelle_auswahl.sonderfertigkeitsbelege.len(), 3);
    assert!(!form
        .aktuelle_auswahl
        .sonderfertigkeitsbelege
        .contains_key(&InstanzId::neu(OHNE_BELEG).unwrap()));
    assert!(
        !form
            .sonderfertigkeitswahlen
            .iter()
            .find(|w| w.instanz_id.as_str() == WAHL)
            .unwrap()
            .bindung_fest
    );
    assert_eq!(held, vorher);
}

#[test]
fn feste_sf_verbilligung_bleibt_ein_angebot_ohne_erfundenen_erwerb() {
    use heldenprogramm_rule_data::{Paketoperation, Sonderfertigkeitsvergabeart};
    let (mut paket, mut held) = testfall();
    let Paketoperation::SonderfertigkeitVergeben { vergabe, .. } = &mut paket
        .kataloge
        .kultur
        .get_mut(&katalog_id("neutrale-kultur"))
        .unwrap()
        .modifikationen[0]
    else {
        panic!("feste Vergabe erwartet")
    };
    *vergabe = Sonderfertigkeitsvergabeart::Verbilligt;
    held.sonderfertigkeiten
        .retain(|sf| sf.instanz_id.as_str() != FEST_A);
    let held = werte_heldenentwurf_aus(&held, &paket).unwrap();
    let vorher = held.clone();
    let form = formular(&held, &paket, WizardPaketbereich::Kultur);
    let angebot = form
        .sonderfertigkeitswahlen
        .iter()
        .find(|sf| sf.instanz_id.as_str() == FEST_A)
        .unwrap();
    assert!(angebot.bindung_fest);
    assert_eq!(angebot.vergabe, Sonderfertigkeitsvergabeart::Verbilligt);
    assert!(!angebot.erworben);
    assert_eq!(angebot.aufenthalt_minimum_monate, Some(12));
    assert_eq!(angebot.aktueller_lernbeleg, None);
    assert!(!sf(&held, FEST_A).erworben);
    assert_eq!(held, vorher);
}

#[test]
fn feste_sf_wehren_loeschen_und_tauschen_ab_und_erlauben_bewusste_konfliktkorrektur() {
    let (paket, held) = testfall();
    for ziel in [None, Some(katalog_id("ort-b"))] {
        let mut a = aktueller_entwurf(&held, &paket, WizardPaketbereich::Kultur);
        a.sonderfertigkeitswahlen
            .insert(InstanzId::neu(FEST_A).unwrap(), ziel);
        assert!(uebernehmen(&held, &paket, a).is_err());
    }
    let mut konflikt = held.clone();
    sf_mut(&mut konflikt, FEST_A).variante = Some(variante(&paket, "ort-b"));
    let mut a = aktueller_entwurf(&konflikt, &paket, WizardPaketbereich::Kultur);
    a.sonderfertigkeitsbelege
        .remove(&InstanzId::neu(FEST_A).unwrap());
    a.sonderfertigkeitswahlen
        .insert(InstanzId::neu(FEST_A).unwrap(), Some(katalog_id("ort-a")));
    let korrigiert = uebernehmen(&konflikt, &paket, a).unwrap();
    assert_eq!(
        sf(&korrigiert, FEST_A)
            .variante
            .as_ref()
            .and_then(referenz_id),
        Some("ort-a")
    );
    assert_eq!(sf(&korrigiert, FEST_A).lernbeleg, None);
    assert_eq!(sf(&korrigiert, FEST_B).lernbeleg, Some(beleg(12)));
}

#[test]
fn wechsel_und_leeren_einer_sf_variante_verlangen_ohne_neue_angabe_einen_neuen_beleg() {
    let (paket, held) = testfall();
    for ziel in [None, Some(katalog_id("ort-a"))] {
        let mut a = aktueller_entwurf(&held, &paket, WizardPaketbereich::Kultur);
        a.sonderfertigkeitsbelege.clear();
        a.sonderfertigkeitswahlen
            .insert(InstanzId::neu(WAHL).unwrap(), ziel);
        let neu = uebernehmen(&held, &paket, a).unwrap();
        assert_eq!(sf(&neu, WAHL).lernbeleg, None);
        for instanz in [FEST_A, FEST_B, FREMDE_PROFESSION, "gekauft"] {
            assert_eq!(sf(&neu, instanz).lernbeleg, sf(&held, instanz).lernbeleg);
            assert_eq!(sf(&neu, instanz).variante, sf(&held, instanz).variante);
        }
    }
}

#[test]
fn gleiche_variante_bewahrt_den_beleg_und_explizite_neue_belege_ersetzen_ihn() {
    let (paket, held) = testfall();
    let mut a = aktueller_entwurf(&held, &paket, WizardPaketbereich::Kultur);
    a.sonderfertigkeitsbelege.clear();
    let gleich = uebernehmen(&held, &paket, a.clone()).unwrap();
    assert_eq!(sf(&gleich, WAHL).lernbeleg, Some(beleg(12)));
    a.sonderfertigkeitswahlen
        .insert(InstanzId::neu(WAHL).unwrap(), Some(katalog_id("ort-a")));
    for neuer_beleg in [None, Some(beleg(12)), Some(beleg(24))] {
        a.sonderfertigkeitsbelege
            .insert(InstanzId::neu(WAHL).unwrap(), neuer_beleg.clone());
        let neu = uebernehmen(&held, &paket, a.clone()).unwrap();
        assert_eq!(sf(&neu, WAHL).lernbeleg, neuer_beleg);
    }
}

#[test]
fn sf_und_belege_anderer_scopes_gekaufte_und_unbekannte_slots_sind_nicht_schreibbar() {
    let (paket, held) = testfall();
    let vorher = serde_json::to_vec(&held).unwrap();
    for instanz in [FREMDE_PROFESSION, "gekauft", "unbekannt"] {
        for als_beleg in [false, true] {
            let mut a = aktueller_entwurf(&held, &paket, WizardPaketbereich::Kultur);
            if als_beleg {
                a.sonderfertigkeitsbelege
                    .insert(InstanzId::neu(instanz).unwrap(), Some(beleg(30)));
            } else {
                a.sonderfertigkeitswahlen
                    .insert(InstanzId::neu(instanz).unwrap(), Some(katalog_id("ort-b")));
            }
            assert!(uebernehmen(&held, &paket, a).is_err());
            assert_eq!(serde_json::to_vec(&held).unwrap(), vorher);
        }
    }
}

#[test]
fn profilwechsel_akzeptiert_alte_eigene_maps_und_meldet_belegverlust_statt_scopefehler() {
    use heldenprogramm_rule_engine::Folgeentscheidungsart;
    let (mut paket, held) = testfall();
    paket.manifest.schema_version = heldenprogramm_rule_data::Schemaversion::V12;
    paket
        .referenzindex
        .kulturvariante
        .get_mut(&katalog_id("neutrale-kulturvariante"))
        .unwrap()
        .ursprungs_schema_version = Some(heldenprogramm_rule_data::Schemaversion::V12);
    let quelle = paket.kataloge.kultur[&katalog_id("neutrale-kultur")]
        .quelle
        .clone();
    paket.kataloge.kulturvariante.get_mut(&katalog_id("neutrale-kulturvariante")).unwrap().operationen = vec![
        serde_json::from_value(json!({
            "operation": "sonderfertigkeit-ersetzen",
            "ziel": { "katalogart": "kultur", "ursprung_id": "neutrale-kultur", "vergabe_id": "fest-a" },
            "id": "ersatz", "sonderfertigkeit": { "status": "aufgeloest", "katalogart": "sonderfertigkeit", "id": "neutrale-sonderfertigkeit" },
            "vergabe": "automatisch", "variante": { "art": "fest", "id": "ort-c" }, "quelle": quelle,
        })).unwrap()
    ];
    let vorher = held.clone();
    let mut a = aktueller_entwurf(&held, &paket, WizardPaketbereich::Kultur);
    a.varianten.push(schluessel(
        Katalogart::Kulturvariante,
        &katalog_id("neutrale-kulturvariante"),
    ));
    a.sonderfertigkeitsbelege
        .insert(InstanzId::neu(FEST_A).unwrap(), Some(beleg(18)));
    let entwurf_vorher = a.clone();
    let ergebnis = wende_wizardaenderung_an(
        &held,
        &paket,
        WizardAenderungDto::Paketauswahl { auswahl: a },
    )
    .unwrap();
    assert!(!ergebnis
        .heldenentwurf
        .sonderfertigkeiten
        .iter()
        .any(|s| s.instanz_id.as_str() == FEST_A));
    let ersatz = sf(
        &ergebnis.heldenentwurf,
        "paket-sf:kulturvariante:neutrale-kulturvariante:ersatz",
    );
    assert_eq!(ersatz.lernbeleg, None);
    assert_eq!(
        ersatz.variante.as_ref().and_then(referenz_id),
        Some("ort-c")
    );
    assert!(ergebnis
        .verworfene_folgeentscheidungen
        .iter()
        .any(|v| v.art == Folgeentscheidungsart::Sonderfertigkeitslernbeleg));
    assert_eq!(
        held, vorher,
        "Die Vorschau ändert keine gespeicherten Eingaben"
    );
    assert_eq!(
        entwurf_vorher.sonderfertigkeitsbelege[&InstanzId::neu(FEST_A).unwrap()],
        Some(beleg(18))
    );
    let mut ohne_altbeleg = vorher.clone();
    ohne_altbeleg
        .sonderfertigkeiten
        .retain(|sf| sf.instanz_id.as_str() != FEST_A);
    let mut a = aktueller_entwurf(&ohne_altbeleg, &paket, WizardPaketbereich::Kultur);
    assert_eq!(
        a.sonderfertigkeitsbelege[&InstanzId::neu(FEST_A).unwrap()],
        None
    );
    a.varianten = entwurf_vorher.varianten.clone();
    let ohne_verlust = wende_wizardaenderung_an(
        &ohne_altbeleg,
        &paket,
        WizardAenderungDto::Paketauswahl { auswahl: a },
    )
    .unwrap();
    assert!(!ohne_verlust
        .verworfene_folgeentscheidungen
        .iter()
        .any(|v| v.art == Folgeentscheidungsart::Sonderfertigkeitslernbeleg));
    for fremd in [FREMDE_PROFESSION, "gekauft", "unbekannt"] {
        let mut a = entwurf_vorher.clone();
        a.sonderfertigkeitsbelege
            .insert(InstanzId::neu(fremd).unwrap(), Some(beleg(30)));
        assert!(uebernehmen(&held, &paket, a).is_err());
    }
    let mut a = entwurf_vorher;
    a.sonderfertigkeitswahlen
        .insert(InstanzId::neu(FEST_A).unwrap(), None);
    assert!(
        uebernehmen(&held, &paket, a).is_err(),
        "Auch ein entfallender fester Slot darf nicht gefälscht werden"
    );
}
