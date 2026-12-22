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

fn spezialisierung(stufen: i32) -> (Regelpaket, Heldenentwurf) {
    let (mut p, mut h) = testfall();
    h.sonderfertigkeiten.clear();
    p.kataloge
        .rasse
        .values_mut()
        .next()
        .unwrap()
        .altersgrundgruppe = Some(RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Altersgrundgruppe,
        id: katalog_id("neutrale-altersgrundgruppe"),
    });
    if let heldenprogramm_rule_data::Fertigkeitseintrag::Talent {
        spezialisierung, ..
    } = p
        .kataloge
        .fertigkeit
        .get_mut(&katalog_id("neutrales-talent"))
        .unwrap()
    {
        *spezialisierung = heldenprogramm_rule_data::Spezialisierungsregel::Frei {
            vorschlaege: BTreeSet::new(),
        };
    }
    let id = katalog_id("talentspezialisierung-neutrales-talent");
    let original = katalog_id("neutrale-ohne-beleg");
    let mut sf = p.kataloge.sonderfertigkeit[&original].clone();
    sf.id = id.clone();
    let talent = json!({"status":"aufgeloest","katalogart":"fertigkeit","id":"neutrales-talent"});
    sf.voraussetzungen = serde_json::from_value(json!([{
        "typ":"vergleich","operator":"mindestens",
        "links":{"typ":"fertigkeitswert","fertigkeit":talent},
        "rechts":{"typ":"ganzzahl","wert":7}
    }]))
    .unwrap();
    let kultur = p.kataloge.kultur.values_mut().next().unwrap();
    kultur.modifikationen.clear();
    kultur.talentwerte = serde_json::from_value(json!([{"typ":"wert","vergabe":{"referenz":talent,"wert":{"typ":"ganzzahl","wert":stufen}}}])).unwrap();
    p.kataloge
        .profession
        .values_mut()
        .next()
        .unwrap()
        .operationen = serde_json::from_value(json!([{
        "operation": "sonderfertigkeit-vergeben", "id": "fest",
        "sonderfertigkeit": { "status": "aufgeloest", "katalogart": "sonderfertigkeit", "id": id },
        "vergabe": "automatisch", "variante": {"art":"fest","id":"ort-a"}, "quelle": sf.quelle,
    }]))
    .unwrap();
    p.referenzindex.sonderfertigkeit.insert(
        id.clone(),
        p.referenzindex.sonderfertigkeit[&original].clone(),
    );
    p.kataloge.sonderfertigkeit.insert(id, sf);
    p.manifest.eintragsanzahlen.sonderfertigkeit += 1;
    let h = wende_wizardaenderung_an(
        &h,
        &p,
        WizardAenderungDto::EigenschaftenUndSozialstatus {
            basiswerte: alle_eigenschaften().map(|e| (e, 12)).into(),
            sozialstatus: 6,
        },
    )
    .unwrap()
    .heldenentwurf;
    (p, h)
}

fn steigerung(steigern: bool) -> WizardAenderungDto {
    WizardAenderungDto::SpezialisierungSteigern {
        alterswahl: Alterswahl::Frei {
            alter: Fachzahl::neu(20.0).unwrap(),
        },
        talent: katalog_id("neutrales-talent"),
        variante: katalog_id("ort-a"),
        steigern,
    }
}

#[test]
fn spezialisierung_bucht_nur_die_fehlende_stufe_und_ist_umkehrbar() {
    let (mut p, h) = spezialisierung(6);
    assert!(!sf(&h, FREMDE_PROFESSION).einsetzbar);
    let id = katalog_id("neutrales-talent");
    let form = crate::spezialisierung::formular(&h, &p);
    let [wahl] = form.as_slice() else {
        panic!("Angebot fehlt")
    };
    assert_eq!((wahl.start, wahl.ziel, wahl.gesteigert), (6, 7, false));
    assert!(wahl.ap > 0);
    let mit = wende_wizardaenderung_an(&h, &p, steigerung(true))
        .unwrap()
        .heldenentwurf;
    let konto = mit.ap_konto.as_ref().unwrap();
    assert_eq!(konto.startwert - konto.saldo, wahl.ap);
    assert_eq!(mit.talente.as_ref().unwrap()[&id].endwert, 7);
    assert!(sf(&mit, FREMDE_PROFESSION).einsetzbar);
    assert!(wende_wizardaenderung_an(&mit, &p, steigerung(true)).is_err());
    let nachher = werte_heldenentwurf_aus(&mit, &p).unwrap();
    assert_eq!(nachher.ap_konto, mit.ap_konto);
    let ohne = wende_wizardaenderung_an(&nachher, &p, steigerung(false))
        .unwrap()
        .heldenentwurf;
    assert!(!sf(&ohne, FREMDE_PROFESSION).einsetzbar);
    assert_eq!(ohne.talente.as_ref().unwrap()[&id].endwert, 6);
    assert_eq!(ohne.ap_konto.unwrap().saldo, konto.startwert);
    let mut wechsel = aktueller_entwurf(&mit, &p, WizardPaketbereich::Profession);
    let original = katalog_id("neutrale-profession");
    let mut neu = p.kataloge.profession[&original].clone();
    neu.id = katalog_id("anderer-beruf");
    neu.operationen.clear();
    wechsel.eintrag = Some(schluessel(Katalogart::Profession, &neu.id));
    p.referenzindex.profession.insert(
        neu.id.clone(),
        p.referenzindex.profession[&original].clone(),
    );
    p.kataloge.profession.insert(neu.id.clone(), neu);
    p.manifest.eintragsanzahlen.profession += 1;
    let weg = wende_wizardaenderung_an(
        &mit,
        &p,
        WizardAenderungDto::Paketauswahl { auswahl: wechsel },
    )
    .unwrap();
    assert_eq!(weg.heldenentwurf.talente.as_ref().unwrap()[&id].endwert, 6);
    assert!(weg
        .verworfene_folgeentscheidungen
        .iter()
        .any(|e| e.urspruenglicher_pfad.as_str().starts_with("/talente/")));
}

#[test]
fn spezialisierung_schuetzt_fremde_stufen_und_unpassende_varianten() {
    for wert in [5, 7] {
        let (p, h) = spezialisierung(wert);
        assert!(crate::spezialisierung::formular(&h, &p).is_empty());
        assert!(wende_wizardaenderung_an(&h, &p, steigerung(true)).is_err());
    }
    let (p, h) = spezialisierung(6);
    let mut falsch = steigerung(true);
    if let WizardAenderungDto::SpezialisierungSteigern { variante, .. } = &mut falsch {
        *variante = katalog_id("ort-b");
    }
    assert!(wende_wizardaenderung_an(&h, &p, falsch).is_err());
    assert!(wende_wizardaenderung_an(&h, &p, steigerung(false)).is_err());
    let mut mit = wende_wizardaenderung_an(&h, &p, steigerung(true))
        .unwrap()
        .heldenentwurf;
    mit.talente
        .as_mut()
        .unwrap()
        .get_mut(&katalog_id("neutrales-talent"))
        .unwrap()
        .steigerungen[0]
        .quelle
        .hinweis = None;
    assert!(wende_wizardaenderung_an(&mit, &p, steigerung(false)).is_err());
}

#[test]
fn ersatzverbilligung_hat_einen_eigenen_aenderungspfad() {
    use heldenprogramm_rule_data::{Paketoperation, Sammlungsziel, Schemaversion};

    let (mut paket, mut held) = testfall();
    held.sonderfertigkeiten.clear();
    let quell_id = katalog_id("neutrale-sonderfertigkeit");
    let ziel_id = katalog_id("neutrale-ohne-beleg");
    let sf_referenz = |id| RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Sonderfertigkeit,
        id,
    };
    for id in [&quell_id, &ziel_id] {
        let sf = paket.kataloge.sonderfertigkeit.get_mut(id).unwrap();
        sf.varianten.clear();
        sf.aufenthalt_monate = None;
        sf.kosten.ap_berechnung = Wertausdruck::Ganzzahl { wert: 150 };
        sf.kosten.gp_bei_generierung = Wertausdruck::Ganzzahl { wert: 3 };
    }
    paket
        .kataloge
        .kultur
        .values_mut()
        .next()
        .unwrap()
        .modifikationen = vec![Paketoperation::ReferenzHinzufuegen {
        ziel: Sammlungsziel::VerbilligteSonderfertigkeiten,
        referenz: sf_referenz(quell_id.clone()),
    }];
    paket
        .kataloge
        .profession
        .values_mut()
        .next()
        .unwrap()
        .operationen = vec![Paketoperation::ReferenzHinzufuegen {
        ziel: Sammlungsziel::Sonderfertigkeiten,
        referenz: sf_referenz(quell_id.clone()),
    }];

    assert!(crate::ersatzverbilligung::formular(&held, &paket).is_empty());
    paket.manifest.schema_version = Schemaversion::V26;
    paket
        .referenzindex
        .sonderfertigkeit
        .get_mut(&quell_id)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V26);
    let quelle = paket.kataloge.sonderfertigkeit.get_mut(&quell_id).unwrap();
    quelle.ersatzverbilligung_uebertragbar = true;
    quelle.ersatzverbilligungsziele = vec![sf_referenz(ziel_id.clone())];
    assert_eq!(
        heldenprogramm_rule_engine::ersatzverbilligungsangebote(&held, &paket)
            .unwrap()
            .len(),
        1
    );
    let angebote = crate::ersatzverbilligung::formular(&held, &paket);
    let [angebot] = angebote.as_slice() else {
        panic!("Eine Ersatzverbilligung erwartet")
    };
    assert!(angebot.aktuelle_wahl.gewaehlt.is_empty());
    let leer = angebot.aktuelle_wahl.clone();
    let mut gueltig = leer.clone();
    gueltig.gewaehlt = vec![schluessel(Katalogart::Sonderfertigkeit, &ziel_id)];
    let mut falsches_ziel = gueltig.clone();
    falsches_ziel.gewaehlt = vec![schluessel(Katalogart::Sonderfertigkeit, &quell_id)];
    let mut falscher_slot = gueltig.clone();
    falscher_slot.ursprung = schluessel(Katalogart::Profession, &katalog_id("neutrale-profession"));
    let eingabe = |ersatzverbilligungen| WizardAenderungDto::VorNachteileUndSonderfertigkeiten {
        veteran: false,
        gebildet: None,
        punkte_nachteile: BTreeMap::new(),
        besonderer_besitz_stufe: None,
        freie_merkmale: None,
        sprachbegabung: None,
        ersatzverbilligungen,
    };
    for ungueltig in [
        vec![falsches_ziel],
        vec![falscher_slot],
        vec![gueltig.clone(), gueltig.clone()],
    ] {
        assert!(wende_wizardaenderung_an(&held, &paket, eingabe(Some(ungueltig))).is_err());
    }
    let mut ohne_kollision = held.clone();
    ohne_kollision.auswahlen.as_mut().unwrap().profession = None;
    assert!(crate::ersatzverbilligung::formular(&ohne_kollision, &paket).is_empty());
    assert!(wende_wizardaenderung_an(
        &ohne_kollision,
        &paket,
        eingabe(Some(vec![gueltig.clone()]))
    )
    .is_err());
    let gewaehlt = wende_wizardaenderung_an(&held, &paket, eingabe(Some(vec![gueltig.clone()])))
        .unwrap()
        .heldenentwurf;
    let gruppen = crate::ersatzverbilligung::formular(&gewaehlt, &paket);
    assert_eq!(gruppen[0].aktuelle_wahl, gueltig);
    assert_eq!(
        gruppen[0].optionen[0].gruende,
        ["Mit Ersatzverbilligung: 2 GP / 75 AP"]
    );
    let erneut = wende_wizardaenderung_an(&gewaehlt, &paket, eingabe(None)).unwrap();
    assert_eq!(erneut.heldenentwurf, gewaehlt);
    let kultur = aktueller_entwurf(&gewaehlt, &paket, WizardPaketbereich::Kultur);
    assert!(!kultur
        .paketwahlen
        .iter()
        .any(|w| w.wahlgruppen_id == gueltig.wahlgruppen_id));
    let kultur_bestaetigt = uebernehmen(&gewaehlt, &paket, kultur).unwrap();
    assert_eq!(
        crate::ersatzverbilligung::formular(&kultur_bestaetigt, &paket)[0].aktuelle_wahl,
        gueltig
    );
    let zurueckgesetzt = wende_wizardaenderung_an(
        &kultur_bestaetigt,
        &paket,
        eingabe(Some(vec![leer.clone()])),
    )
    .unwrap()
    .heldenentwurf;
    assert_eq!(
        crate::ersatzverbilligung::formular(&zurueckgesetzt, &paket)[0].aktuelle_wahl,
        leer
    );

    // Das zusätzliche Variantenfeld bleibt explizit, auch im Zwischenentwurf.
    paket.manifest.schema_version = Schemaversion::V27;
    for id in [&quell_id, &ziel_id] {
        paket
            .referenzindex
            .sonderfertigkeit
            .get_mut(id)
            .unwrap()
            .ursprungs_schema_version = Some(Schemaversion::V27);
    }
    let varianten = testfall().0.kataloge.sonderfertigkeit[&ziel_id].varianten[..2].to_vec();
    let ziel = paket.kataloge.sonderfertigkeit.get_mut(&ziel_id).unwrap();
    ziel.exklusive_variantenwahl = true;
    ziel.varianten = varianten;
    let form = crate::ersatzverbilligung::formular(&held, &paket);
    assert_eq!(form[0].optionen[0].sonderfertigkeitsvarianten.len(), 2);
    assert!(form[0].aktuelle_wahl.sonderfertigkeitsvariante.is_none());
    let offen = wende_wizardaenderung_an(&held, &paket, eingabe(Some(vec![gueltig.clone()])))
        .unwrap()
        .heldenentwurf;
    let form = crate::ersatzverbilligung::formular(&offen, &paket);
    assert_eq!(form[0].aktuelle_wahl, gueltig);
    assert!(form[0].optionen[0].gruende.is_empty());
    assert!(offen
        .pruefergebnisse
        .iter()
        .any(|p| p.code.as_str() == "SF_ERSATZVERBILLIGUNG_AUSSTEHEND"));
    for id in ["ort-a", "ort-b"] {
        let mut wahl = gueltig.clone();
        wahl.sonderfertigkeitsvariante = Some(katalog_id(id));
        let ausgewaehlt =
            wende_wizardaenderung_an(&offen, &paket, eingabe(Some(vec![wahl.clone()])))
                .unwrap()
                .heldenentwurf;
        let form = crate::ersatzverbilligung::formular(&ausgewaehlt, &paket);
        assert_eq!(form[0].aktuelle_wahl, wahl);
        assert_eq!(
            form[0].optionen[0].gruende,
            ["Mit Ersatzverbilligung: 2 GP / 75 AP"]
        );
        let gespeicherte = ausgewaehlt
            .auswahlen
            .as_ref()
            .unwrap()
            .paketwahlen
            .iter()
            .find(|w| w.wahlgruppen_id == wahl.wahlgruppen_id)
            .unwrap();
        assert_eq!(
            gespeicherte
                .sonderfertigkeitsvariante
                .as_ref()
                .and_then(referenz_id),
            Some(id)
        );
        assert_eq!(
            wende_wizardaenderung_an(&ausgewaehlt, &paket, eingabe(Some(vec![wahl])))
                .unwrap()
                .heldenentwurf,
            ausgewaehlt
        );
    }
    let mut fremd = gueltig.clone();
    fremd.sonderfertigkeitsvariante = Some(katalog_id("fremde-variante"));
    assert!(wende_wizardaenderung_an(&offen, &paket, eingabe(Some(vec![fremd]))).is_err());
    let mut ohne_ziel = leer;
    ohne_ziel.sonderfertigkeitsvariante = Some(katalog_id("ort-a"));
    assert!(wende_wizardaenderung_an(&offen, &paket, eingabe(Some(vec![ohne_ziel]))).is_err());
    let mut kultur = aktueller_entwurf(&offen, &paket, WizardPaketbereich::Kultur);
    gueltig.sonderfertigkeitsvariante = Some(katalog_id("ort-a"));
    kultur.paketwahlen.push(gueltig);
    assert!(uebernehmen(&offen, &paket, kultur).is_err());
}

#[test]
fn bedingter_fester_kulturplatz_projiziert_beleg_ohne_zusaetzliche_auswahl() {
    use heldenprogramm_domain::Geschlecht;
    use heldenprogramm_rule_data::Schemaversion;
    let (mut paket, mut held) = testfall();
    paket.manifest.schema_version = Schemaversion::V14;
    paket
        .referenzindex
        .kultur
        .get_mut(&katalog_id("neutrale-kultur"))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V14);
    let kultur = paket
        .kataloge
        .kultur
        .get_mut(&katalog_id("neutrale-kultur"))
        .unwrap();
    let operation = kultur.modifikationen.remove(0);
    kultur.kontextregeln.push(serde_json::from_value(json!({
        "regel": { "status": "aufgeloest", "id": "gen-schritt-03-kultur" },
        "status": "standard", "quelle": kultur.quelle,
        "wenn": { "typ": "mindestens-eine", "bedingungen": (["maennlich", "weiblich"].map(|wert| json!({
            "typ": "vergleich", "links": { "typ": "geschlecht" }, "operator": "gleich",
            "rechts": { "typ": "text", "wert": wert }
        }))) },
        "dann": [operation], "sonst": []
    })).unwrap());
    held.geschlecht = Some(Geschlecht::Maennlich);
    sf_mut(&mut held, FEST_A).lernbeleg = None;
    let held = werte_heldenentwurf_aus(&held, &paket).unwrap();
    let form = formular(&held, &paket, WizardPaketbereich::Kultur);
    let w = form
        .sonderfertigkeitswahlen
        .iter()
        .find(|w| w.instanz_id.as_str() == FEST_A)
        .unwrap();
    assert!(w.bindung_fest);
    assert_eq!(w.optionen.len(), 1);
    assert_eq!(w.aufenthalt_minimum_monate, Some(12));
    assert!(w.aktueller_lernbeleg.is_none());
    let mut a = form.aktuelle_auswahl;
    a.sonderfertigkeitsbelege
        .insert(InstanzId::neu(FEST_A).unwrap(), Some(beleg(12)));
    let mit_beleg = uebernehmen(&held, &paket, a).unwrap();
    let vorher = sf(&mit_beleg, FEST_A).clone();
    let gewechselt = wende_wizardaenderung_an(
        &mit_beleg,
        &paket,
        WizardAenderungDto::Konzept {
            rolle: "Kontextwechsel".into(),
            notizen: None,
            geschlecht: Geschlecht::Weiblich,
        },
    )
    .unwrap()
    .heldenentwurf;
    assert_eq!(sf(&gewechselt, FEST_A), &vorher);
    let ohne_kontext = wende_wizardaenderung_an(
        &gewechselt,
        &paket,
        WizardAenderungDto::Konzept {
            rolle: "Offener Kontext".into(),
            notizen: None,
            geschlecht: Geschlecht::Divers,
        },
    )
    .unwrap();
    assert_eq!(
        sf(&ohne_kontext.heldenentwurf, FEST_A).lernbeleg,
        vorher.lernbeleg
    );
    assert!(!sf(&ohne_kontext.heldenentwurf, FEST_A).einsetzbar);
    assert!(!ohne_kontext
        .verworfene_folgeentscheidungen
        .iter()
        .any(|v| v.art
            == heldenprogramm_rule_engine::Folgeentscheidungsart::Sonderfertigkeitslernbeleg));
}

fn beleg(monate: u16) -> Sonderfertigkeitslernbeleg {
    Sonderfertigkeitslernbeleg {
        reisebeleg: false,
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
fn feste_professionsvariante_erscheint_mit_bezeichnung_in_den_wirkungen() {
    let (paket, held) = testfall();
    let form = formular(&held, &paket, WizardPaketbereich::Profession);
    assert!(form
        .wirkungen
        .iter()
        .any(|text| text.contains("Neutrale Sonderfertigkeit (ort-a)")));
    assert!(!form.wirkungen.iter().any(|text| text.contains("(ort-d)")));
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

const ALT_WAHL: &str = "paket-sf:kultur:neutrale-kultur:alternative";
fn alternativfall() -> (Regelpaket, Heldenentwurf) {
    let (mut p, h) = testfall();
    p.manifest.schema_version = heldenprogramm_rule_data::Schemaversion::V14;
    p.referenzindex
        .kultur
        .get_mut(&katalog_id("neutrale-kultur"))
        .unwrap()
        .ursprungs_schema_version = Some(heldenprogramm_rule_data::Schemaversion::V14);
    p.referenzindex
        .sonderfertigkeit
        .get_mut(&katalog_id("neutrale-ohne-beleg"))
        .unwrap()
        .ursprungs_schema_version = Some(heldenprogramm_rule_data::Schemaversion::V14);
    let d = p
        .kataloge
        .sonderfertigkeit
        .get_mut(&katalog_id("neutrale-ohne-beleg"))
        .unwrap();
    d.freie_auspraegung = Some("Örtlichkeit begrenzen und benennen".into());
    d.aufenthalt_monate = Some(6);
    d.reisebeleg_erlaubt = true;
    let q = d.quelle.clone();
    p.kataloge.kultur.get_mut(&katalog_id("neutrale-kultur")).unwrap().modifikationen.push(serde_json::from_value(json!({
      "operation":"sonderfertigkeit-alternative","id":"alternative","beschreibung":"Genau ein Angebot wählen","vergabe":"verbilligt","quelle":q,
      "optionen":[
        {"id":"katalog","sonderfertigkeit":{"status":"aufgeloest","katalogart":"sonderfertigkeit","id":"neutrale-sonderfertigkeit"},"variante":{"art":"auswahl","optionen":["ort-a","ort-b"]}},
        {"id":"benannt","sonderfertigkeit":{"status":"aufgeloest","katalogart":"sonderfertigkeit","id":"neutrale-ohne-beleg"},"variante":{"art":"benannt"}}
      ]
    })).unwrap());
    let h = werte_heldenentwurf_aus(&h, &p).unwrap();
    (p, h)
}
fn alternativwahl(h: &Heldenentwurf, p: &Regelpaket, zweig: &str) -> Heldenentwurf {
    let mut a = aktueller_entwurf(h, p, WizardPaketbereich::Kultur);
    a.sonderfertigkeitsalternativen
        .insert(InstanzId::neu(ALT_WAHL).unwrap(), Some(katalog_id(zweig)));
    uebernehmen(h, p, a).unwrap()
}
#[test]
fn enthaltene_ortskenntnis_braucht_nur_den_ort_und_keinen_lernbeleg() {
    use heldenprogramm_rule_data::{Paketoperation, Sonderfertigkeitsparameterbindung};
    let (mut p, h) = alternativfall();
    let key = InstanzId::neu(OHNE_BELEG).unwrap();
    let bereich = WizardPaketbereich::Kultur;
    for benannt in [false, true] {
        if benannt {
            let Paketoperation::SonderfertigkeitVergeben { variante, .. } = &mut p
                .kataloge
                .kultur
                .get_mut(&katalog_id("neutrale-kultur"))
                .unwrap()
                .modifikationen[3]
            else {
                panic!()
            };
            *variante = Sonderfertigkeitsparameterbindung::Benannt;
        }
        let form = formular(&h, &p, bereich);
        let feld = form
            .sonderfertigkeitswahlen
            .iter()
            .find(|w| w.instanz_id == key)
            .unwrap();
        assert_eq!(feld.freie_auspraegung.is_some(), benannt);
        assert_eq!(feld.aufenthalt_minimum_monate, None);
        assert!(!feld.reisebeleg_erlaubt);
        let mut a = form.aktuelle_auswahl;
        assert!(!a.sonderfertigkeitsbelege.contains_key(&key));
        assert!(!sf(&h, OHNE_BELEG).einsetzbar);
        if benannt {
            a.sonderfertigkeitsbenennungen
                .insert(key.clone(), Some("Fischgrund".into()));
        } else {
            a.sonderfertigkeitswahlen
                .insert(key.clone(), Some(katalog_id("ort-a")));
        }
        a.sonderfertigkeitsbelege.insert(key.clone(), None);
        let mut neu = uebernehmen(&h, &p, a).unwrap();
        assert!(sf(&neu, OHNE_BELEG).einsetzbar);
        assert!(sf(&neu, OHNE_BELEG).lernbeleg.is_none());
        assert!(!neu
            .pruefergebnisse
            .iter()
            .any(|e| e.code.as_str() == "SF_AUFENTHALT_NICHT_BELEGT"));
        sf_mut(&mut neu, OHNE_BELEG).lernbeleg = Some(beleg(6));
        let wieder = uebernehmen(&neu, &p, aktueller_entwurf(&neu, &p, bereich)).unwrap();
        assert_eq!(sf(&wieder, OHNE_BELEG).lernbeleg, Some(beleg(6)));
        let mut wechsel = aktueller_entwurf(&wieder, &p, bereich);
        if benannt {
            wechsel
                .sonderfertigkeitsbenennungen
                .insert(key.clone(), Some("Hafen".into()));
        } else {
            wechsel
                .sonderfertigkeitswahlen
                .insert(key.clone(), Some(katalog_id("ort-b")));
        }
        wechsel.sonderfertigkeitsbelege.insert(key.clone(), None);
        let neu = uebernehmen(&wieder, &p, wechsel).unwrap();
        assert!(sf(&neu, OHNE_BELEG).einsetzbar);
        assert!(sf(&neu, OHNE_BELEG).lernbeleg.is_none());
    }
}

#[test]
fn alternative_projiziert_keine_stille_auswahl_und_keinen_erwerb() {
    let (p, h) = alternativfall();
    let f = sf_alternativenformular(&h, &p, WizardPaketbereich::Kultur);
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].optionen.len(), 2);
    assert!(f[0].aktuelle_wahl.is_none());
    let h = alternativwahl(&h, &p, "benannt");
    let w = sf_wahlformular(&h, &p, WizardPaketbereich::Kultur)
        .into_iter()
        .find(|w| w.instanz_id.as_str() == ALT_WAHL)
        .unwrap();
    assert!(w.freie_auspraegung.is_some());
    assert!(w.reisebeleg_erlaubt);
    assert!(!w.erworben);
    assert!(w.aktuelle_benennung.is_none());
}
#[test]
fn alternative_wechselt_nur_eigenen_slot_und_verwirft_alte_formularbelege() {
    let (p, h) = alternativfall();
    let mut h = alternativwahl(&h, &p, "katalog");
    sf_mut(&mut h, ALT_WAHL).variante = Some(variante(&p, "ort-a"));
    sf_mut(&mut h, ALT_WAHL).lernbeleg = Some(beleg(12));
    let fremd = sf(&h, FREMDE_PROFESSION).clone();
    let h = alternativwahl(&h, &p, "benannt");
    assert!(sf(&h, ALT_WAHL).lernbeleg.is_none());
    assert!(sf(&h, ALT_WAHL).variante.is_none());
    assert_eq!(sf(&h, FREMDE_PROFESSION), &fremd);
    let mut a = aktueller_entwurf(&h, &p, WizardPaketbereich::Kultur);
    a.sonderfertigkeitsbenennungen
        .insert(InstanzId::neu(ALT_WAHL).unwrap(), Some("Nordbezirk".into()));
    a.sonderfertigkeitsbelege
        .insert(InstanzId::neu(ALT_WAHL).unwrap(), Some(beleg(6)));
    let h = uebernehmen(&h, &p, a).unwrap();
    let mut a = aktueller_entwurf(&h, &p, WizardPaketbereich::Kultur);
    a.sonderfertigkeitsbenennungen
        .insert(InstanzId::neu(ALT_WAHL).unwrap(), Some("Südbezirk".into()));
    let h = uebernehmen(&h, &p, a).unwrap();
    assert!(sf(&h, ALT_WAHL).lernbeleg.is_none());
}
#[test]
fn alternative_nimmt_ui_nullfelder_an_und_weist_fremde_slots_ab() {
    let (p, h) = alternativfall();
    let mut a = aktueller_entwurf(&h, &p, WizardPaketbereich::Kultur);
    let key = InstanzId::neu(ALT_WAHL).unwrap();
    a.sonderfertigkeitsalternativen
        .insert(key.clone(), Some(katalog_id("benannt")));
    a.sonderfertigkeitswahlen.insert(key.clone(), None);
    a.sonderfertigkeitsbenennungen.insert(key.clone(), None);
    a.sonderfertigkeitsbelege.insert(key, None);
    let h = uebernehmen(&h, &p, a).unwrap();
    for fremd in [FREMDE_PROFESSION, "gekauft", "unbekannt"] {
        let mut a = aktueller_entwurf(&h, &p, WizardPaketbereich::Kultur);
        a.sonderfertigkeitsbenennungen
            .insert(InstanzId::neu(fremd).unwrap(), Some("Nordbezirk".into()));
        assert!(uebernehmen(&h, &p, a).is_err());
        let mut a = aktueller_entwurf(&h, &p, WizardPaketbereich::Kultur);
        a.sonderfertigkeitsalternativen
            .insert(InstanzId::neu(fremd).unwrap(), Some(katalog_id("benannt")));
        assert!(uebernehmen(&h, &p, a).is_err());
    }
}
#[test]
fn alternative_bezahlte_benennung_und_wahl_bleiben_unveraendert() {
    let (p, h) = alternativfall();
    let mut h = alternativwahl(&h, &p, "benannt");
    sf_mut(&mut h, ALT_WAHL).freie_auspraegung = Some("Nordbezirk".into());
    sf_mut(&mut h, ALT_WAHL).erworben = true;
    let vorher = h.clone();
    let mut a = aktueller_entwurf(&h, &p, WizardPaketbereich::Kultur);
    a.sonderfertigkeitsalternativen.insert(
        InstanzId::neu(ALT_WAHL).unwrap(),
        Some(katalog_id("katalog")),
    );
    assert!(uebernehmen(&h, &p, a).is_err());
    let mut a = aktueller_entwurf(&h, &p, WizardPaketbereich::Kultur);
    a.sonderfertigkeitsbenennungen
        .insert(InstanzId::neu(ALT_WAHL).unwrap(), Some("Südbezirk".into()));
    assert!(uebernehmen(&h, &p, a).is_err());
    assert_eq!(h, vorher);
}

#[test]
fn alternative_bezahlte_katalogauspraegung_ist_nicht_umdeutbar() {
    let (p, h) = alternativfall();
    let mut h = alternativwahl(&h, &p, "katalog");
    sf_mut(&mut h, ALT_WAHL).variante = Some(variante(&p, "ort-a"));
    sf_mut(&mut h, ALT_WAHL).erworben = true;
    let mut a = aktueller_entwurf(&h, &p, WizardPaketbereich::Kultur);
    a.sonderfertigkeitswahlen
        .insert(InstanzId::neu(ALT_WAHL).unwrap(), Some(katalog_id("ort-b")));
    assert!(uebernehmen(&h, &p, a).is_err());
    assert_eq!(sf(&h, ALT_WAHL).variante, Some(variante(&p, "ort-a")));
}
