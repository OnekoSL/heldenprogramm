use heldenprogramm_domain::{Alterswahl, Heldenentwurf, Regelprofil, RegelprofilId, Regelversion};
use heldenprogramm_hero_file::{
    lade_heldendatei, serialisiere_heldendatei, Heldendatei, Heldendateifehler, Migrationsschritt,
    Regelpaketfeld, Regelpaketreferenz,
};
use heldenprogramm_hld_import::{
    HldAltbestand, HldHeldenId, HldHerkunft, HldSha256Pruefsumme, XmlKnoten, XmlKnoteninhalt,
    XmlName,
};
use heldenprogramm_rule_data::{
    Pruefsummenalgorithmus, Regelpaketeintragsanzahlen, Regelpaketformatversion,
    Regelpaketmanifest, Regelpaketpruefsumme, Regelpaketversion, Schemaversion, Sha256Pruefsumme,
};

const AKTUELL: &[u8] = include_bytes!("fixtures/aktuell-v3.held.json");
const V2: &[u8] = include_bytes!("fixtures/aktuell-v2.held.json");
const V1: &[u8] = include_bytes!("fixtures/aktuell-v1.held.json");
const ALT: &[u8] = include_bytes!("fixtures/alt-v0.held.json");
const ZUKUENFTIG: &[u8] = include_bytes!("fixtures/zukuenftig-v7.held.json");
const BESCHAEDIGT: &[u8] = include_bytes!("fixtures/beschaedigt.held.json");

fn manifest() -> Regelpaketmanifest {
    Regelpaketmanifest {
        format_version: Regelpaketformatversion::V2,
        regelversion: Regelversion::neu("dsa-4.1-wdh3").unwrap(),
        paket_version: Regelpaketversion::neu("0.1.0-alpha.1").unwrap(),
        schema_version: Schemaversion::V7,
        eintragsanzahlen: Regelpaketeintragsanzahlen {
            tier: 0,
            tierausbildung: 0,
            tierfaehigkeit: 0,
            vertrautenprofil: 0,
            tierregel: 0,
            altersgrundgruppe: 0,
            ausruestung: 0,
            fertigkeit: 0,
            liturgie: 0,
            rasse: 0,
            rassenvariante: 0,
            kultur: 0,
            kulturvariante: 0,
            profession: 0,
            professionsvariante: 0,
            merkmal: 0,
            repraesentation: 0,
            ritual: 0,
            sonderfertigkeit: 0,
            tradition: 0,
            weihe: 0,
            zauber: 0,
        },
        pruefsumme: Regelpaketpruefsumme {
            algorithmus: Pruefsummenalgorithmus::Sha256,
            wert: Sha256Pruefsumme::neu("0".repeat(64)).unwrap(),
        },
    }
}

fn neuer_held(regelversion: &str) -> Heldenentwurf {
    Heldenentwurf::neu(
        Regelversion::neu(regelversion).unwrap(),
        Regelprofil {
            id: RegelprofilId::neu("standard").unwrap(),
            standardregeln_aktiv: true,
            optionale_regeln: Default::default(),
            spielleiterentscheidungen: Default::default(),
        },
    )
}

#[test]
fn doc001_unvollstaendiger_entwurf_bewahrt_unbekannte_druckwerte() {
    let held = neuer_held("neutral-document-probe");
    assert_eq!(held.status, heldenprogramm_domain::Heldenstatus::Entwurf);
    assert!(held.biografie.is_none());
    assert!(held.eigenschaften.is_none());
    assert!(held.talente.is_none());
    assert!(held.abgeleitete_werte.is_none());
    assert!(held.ausruestung.is_none());
    assert!(held.zauber.is_none());
    // An absent result is not a zero-valued result. DOC-002 must preserve this
    // distinction when projecting an unfinished draft for a document.
    let bytes = serde_json::to_vec(&held).unwrap();
    let restored: Heldenentwurf = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(held, restored);
}

#[test]
fn migriert_v3_und_serialisiert_v6_deterministisch() {
    let original = AKTUELL.to_vec();
    let geladen = lade_heldendatei(&original).unwrap();

    assert_eq!(
        geladen.migrationen,
        vec![
            Migrationsschritt { von: 3, nach: 4 },
            Migrationsschritt { von: 4, nach: 5 },
            Migrationsschritt { von: 5, nach: 6 }
        ]
    );
    assert_eq!(geladen.dokument.format_version.wert(), 6);
    assert_eq!(geladen.dokument.heldenentwurf().unwrap().geschlecht, None);
    assert_eq!(geladen.dokument.heldenentwurf().unwrap().konzept, None);
    assert!(geladen
        .dokument
        .heldenentwurf()
        .unwrap()
        .sonderfertigkeiten
        .is_empty());
    let erste = serialisiere_heldendatei(&geladen.dokument).unwrap();
    assert_eq!(erste, serialisiere_heldendatei(&geladen.dokument).unwrap());
    let erneut = lade_heldendatei(&erste).unwrap();
    assert!(erneut.migrationen.is_empty());
    assert_eq!(erneut.dokument, geladen.dokument);
    assert_eq!(original, AKTUELL);
}

#[test]
fn migriert_v0_bis_v3_sequenziell_auf_v6() {
    let original = ALT.to_vec();
    let alt = lade_heldendatei(&original).unwrap();
    let aktuell = lade_heldendatei(AKTUELL).unwrap();

    let v1 = lade_heldendatei(V1).unwrap();
    let v2 = lade_heldendatei(V2).unwrap();

    assert_eq!(
        alt.migrationen,
        vec![
            Migrationsschritt { von: 0, nach: 1 },
            Migrationsschritt { von: 1, nach: 2 },
            Migrationsschritt { von: 2, nach: 3 },
            Migrationsschritt { von: 3, nach: 4 },
            Migrationsschritt { von: 4, nach: 5 },
            Migrationsschritt { von: 5, nach: 6 }
        ]
    );
    assert_eq!(
        v1.migrationen,
        vec![
            Migrationsschritt { von: 1, nach: 2 },
            Migrationsschritt { von: 2, nach: 3 },
            Migrationsschritt { von: 3, nach: 4 },
            Migrationsschritt { von: 4, nach: 5 },
            Migrationsschritt { von: 5, nach: 6 }
        ]
    );
    assert_eq!(
        v2.migrationen,
        vec![
            Migrationsschritt { von: 2, nach: 3 },
            Migrationsschritt { von: 3, nach: 4 },
            Migrationsschritt { von: 4, nach: 5 },
            Migrationsschritt { von: 5, nach: 6 }
        ]
    );
    assert_eq!(alt.dokument, aktuell.dokument);
    assert_eq!(v1.dokument, aktuell.dokument);
    assert_eq!(v2.dokument, aktuell.dokument);
    assert_eq!(
        serialisiere_heldendatei(&alt.dokument).unwrap(),
        serialisiere_heldendatei(&aktuell.dokument).unwrap()
    );
    assert_eq!(original, ALT);
}

#[test]
fn migriert_historische_buchungen_mit_expliziter_leerer_zweckbindung() {
    let buchung = r#""buchungen": [
        {
          "id": "start-ap",
          "betrag": 100,
          "kategorie": "start-ap",
          "ursprung_id": "gen-schritt-07-startwerte",
          "zahlungsart": "automatisch",
          "quelle": {
            "quelle_id": "WdH3",
            "buchseiten": [{ "von": 18, "bis": 18 }],
            "pdf_seiten": [{ "von": 19, "bis": 19 }],
            "hinweis": null
          }
        }
      ]"#;
    let alt = String::from_utf8(V1.to_vec())
        .unwrap()
        .replacen("\"buchungen\": []", buchung, 1);

    let geladen = lade_heldendatei(alt.as_bytes()).unwrap();
    let buchung = &geladen.dokument.heldenentwurf().unwrap().gp_konto.buchungen[0];
    assert_eq!(buchung.zweckbindung, None);
    assert_eq!(
        serde_json::to_value(buchung).unwrap()["zweckbindung"],
        serde_json::Value::Null
    );
}

#[test]
fn migriert_v2_eingaben_ohne_fachentscheidungen_zu_erfinden() {
    let mut dokument: serde_json::Value = serde_json::from_slice(V2).unwrap();
    dokument["heldenentwurf"]["auswahlen"] = serde_json::json!({
        "rasse": null,
        "rassenvarianten": [],
        "kultur": null,
        "kulturvarianten": [],
        "profession": null,
        "professionsvarianten": []
    });
    dokument["heldenentwurf"]["alter"] = serde_json::json!({
        "grundgruppe": {
            "status": "ausstehend",
            "katalogart": "altersgrundgruppe",
            "erwartete_id": "mittellaender",
            "anzeig_name": "Mittelländer",
            "grund": "katalogeintrag-fehlt",
            "detail": null,
            "quelle": null
        },
        "minimum": 16.0,
        "maximum": 40.0,
        "zufallsformel": "16+2W6",
        "gewaehlt_oder_gewuerfelt": 24.0,
        "modifikatoren": [],
        "endalter": 24.0
    });

    let geladen = lade_heldendatei(&serde_json::to_vec(&dokument).unwrap()).unwrap();
    let auswahlen = geladen
        .dokument
        .heldenentwurf()
        .unwrap()
        .auswahlen
        .clone()
        .unwrap();
    assert!(auswahlen.weitere_professionen.is_empty());
    assert!(auswahlen.paketwahlen.is_empty());
    assert_eq!(geladen.dokument.heldenentwurf().unwrap().aussehen, None);
    assert!(matches!(
        geladen.dokument.heldenentwurf().unwrap().alter.clone().unwrap().wahl,
        Alterswahl::Frei { alter } if alter.wert() == 24.0
    ));
}

#[test]
fn unterscheidet_versionsfehler() {
    assert_eq!(
        lade_heldendatei(b"{}"),
        Err(Heldendateifehler::FehlendeFormatversion)
    );
    for input in [
        br#"{"format_version":"1"}"#.as_slice(),
        br#"{"format_version":-1}"#.as_slice(),
        br#"{"format_version":1.5}"#.as_slice(),
    ] {
        assert!(matches!(
            lade_heldendatei(input),
            Err(Heldendateifehler::UngueltigeFormatversion(_))
        ));
    }
    assert!(matches!(
        lade_heldendatei(ZUKUENFTIG),
        Err(Heldendateifehler::NichtUnterstuetzteFormatversion {
            gefunden: 7,
            aktuell: 6
        })
    ));
}

#[test]
fn migration_v5_erfindet_keinen_lernbeleg_und_v6_verlangt_das_feld() {
    use heldenprogramm_domain::*;
    let mut held = neuer_held("dsa-4.1-wdh3");
    held.sonderfertigkeiten.push(Sonderfertigkeitszustand {
        freie_auspraegung: None,
        katalog: Katalogreferenz::Ausstehend {
            katalogart: Katalogart::Sonderfertigkeit,
            erwartete_id: Some(KatalogId::neu("neutrale-kenntnis").unwrap()),
            anzeig_name: "Neutrale Kenntnis".into(),
            grund: AusstehenderReferenzgrund::KatalogeintragFehlt,
            detail: None,
            quelle: None,
        },
        instanz_id: InstanzId::neu("neutrale-kenntnis").unwrap(),
        variante: None,
        lernbeleg: None,
        herkunft: Sonderfertigkeitsherkunft::Gekauft,
        zahlungswaehrung: Zahlungswaehrung::Ap,
        listenpreis_ap: None,
        rabattquellen: vec![],
        effektive_ap_kosten: 0,
        effektive_gp_kosten: None,
        verbreitung: Verbreitung::Variantenabhaengig,
        voraussetzungen_erfuellt: false,
        erworben: true,
        einsetzbar: false,
    });
    // Schema-6 files without the optional additions retain their old semantics.
    let mut benannt = held.clone();
    benannt.sonderfertigkeiten[0].freie_auspraegung = Some("Nordbezirk".into());
    benannt.sonderfertigkeiten[0].lernbeleg = Some(Sonderfertigkeitslernbeleg {
        monate: 0,
        reisebeleg: true,
        laengere_unterbrechungen: false,
        anerkannt: true,
        begruendung: "Regelmäßige Fahrten bestätigt".into(),
    });
    let benannt = Heldendatei::neu(benannt, &manifest()).unwrap();
    let roundtrip = lade_heldendatei(&serialisiere_heldendatei(&benannt).unwrap()).unwrap();
    assert_eq!(roundtrip.dokument, benannt);
    assert!(roundtrip.migrationen.is_empty());
    let mut alt = serde_json::to_value(&benannt).unwrap();
    let sf = &mut alt["inhalt"]["heldenentwurf"]["sonderfertigkeiten"][0];
    sf.as_object_mut().unwrap().remove("freie_auspraegung");
    sf["lernbeleg"]
        .as_object_mut()
        .unwrap()
        .remove("reisebeleg");
    let alt = lade_heldendatei(&serde_json::to_vec(&alt).unwrap()).unwrap();
    let sf = &alt.dokument.heldenentwurf().unwrap().sonderfertigkeiten[0];
    assert!(sf.freie_auspraegung.is_none());
    assert!(!sf.lernbeleg.as_ref().unwrap().reisebeleg);
    let aktuell = Heldendatei::neu(held, &manifest()).unwrap();
    let mut json = serde_json::to_value(&aktuell).unwrap();
    json["inhalt"]["heldenentwurf"]["sonderfertigkeiten"][0]
        .as_object_mut()
        .unwrap()
        .remove("lernbeleg");
    assert!(lade_heldendatei(&serde_json::to_vec(&json).unwrap()).is_err());
    json["format_version"] = serde_json::json!(5);
    let original = serde_json::to_vec(&json).unwrap();
    let geladen = lade_heldendatei(&original).unwrap();
    assert_eq!(
        geladen.migrationen,
        vec![Migrationsschritt { von: 5, nach: 6 }]
    );
    assert_eq!(geladen.dokument, aktuell);
    assert_eq!(original, serde_json::to_vec(&json).unwrap());
    assert!(lade_heldendatei(br#"{"format_version":5,"format_version":6}"#).is_err());
}

#[test]
fn v4_freigaben_bleiben_als_protokoll_erhalten_und_benoetigen_neue_bestaetigung() {
    let mut wert = serde_json::to_value(lade_heldendatei(AKTUELL).unwrap().dokument).unwrap();
    wert["format_version"] = serde_json::json!(4);
    let held = &mut wert["inhalt"]["heldenentwurf"];
    held["entscheidungen"] = serde_json::json!([{
        "id": "sl-historisch", "regel_id": "gen-schritt-02-rasse", "entscheidung": "akzeptiert",
        "begruendung": "Historische Entscheidung", "entschieden_von": "SL", "zeitpunkt": "2026-10-20T10:00:00Z"
    }]);
    held["regelprofil"]["spielleiterentscheidungen"] = serde_json::json!(["sl-historisch"]);
    let bytes = serde_json::to_vec(&wert).unwrap();
    let geladen = lade_heldendatei(&bytes).unwrap();
    assert_eq!(
        geladen.migrationen,
        vec![
            Migrationsschritt { von: 4, nach: 5 },
            Migrationsschritt { von: 5, nach: 6 }
        ]
    );
    let held = geladen.dokument.heldenentwurf().unwrap();
    assert_eq!(held.entscheidungen.len(), 1);
    assert!(held.entscheidungen[0].kontext.is_none());
    assert_eq!(
        held.entscheidungen[0].begruendung,
        "Historische Entscheidung"
    );
    assert!(held.regelprofil.spielleiterentscheidungen.is_empty());
    let erneut = lade_heldendatei(&serialisiere_heldendatei(&geladen.dokument).unwrap()).unwrap();
    assert!(erneut.migrationen.is_empty());
    assert_eq!(erneut.dokument, geladen.dokument);
}

#[test]
fn unterscheidet_utf8_json_und_versionsstrukturfehler() {
    assert_eq!(
        lade_heldendatei(&[0xff, 0xfe]),
        Err(Heldendateifehler::UngueltigesUtf8)
    );
    let beschaedigt = BESCHAEDIGT.to_vec();
    assert!(matches!(
        lade_heldendatei(&beschaedigt),
        Err(Heldendateifehler::UngueltigesJson(_))
    ));
    assert_eq!(beschaedigt, BESCHAEDIGT);

    let ohne_biografie = String::from_utf8(AKTUELL.to_vec())
        .unwrap()
        .replace("    \"biografie\": null,\n", "");
    assert!(matches!(
        lade_heldendatei(ohne_biografie.as_bytes()),
        Err(Heldendateifehler::UngueltigeVersionsstruktur {
            format_version: 3,
            ..
        })
    ));
}

#[test]
fn lehnt_unbekannte_felder_auf_mehreren_ebenen_ab() {
    let source = String::from_utf8(AKTUELL.to_vec()).unwrap();
    for changed in [
        source.replacen(
            "  \"format_version\": 3,",
            "  \"format_version\": 3,\n  \"zusatz\": true,",
            1,
        ),
        source.replacen(
            "    \"id\": \"standard\",",
            "    \"id\": \"standard\",\n    \"zusatz\": true,",
            1,
        ),
        source.replacen(
            "    \"waehrung\": \"gp\",",
            "    \"waehrung\": \"gp\",\n    \"zusatz\": true,",
            1,
        ),
    ] {
        assert!(matches!(
            lade_heldendatei(changed.as_bytes()),
            Err(Heldendateifehler::UngueltigeVersionsstruktur {
                format_version: 3,
                ..
            })
        ));
    }
}

#[test]
fn lehnt_widerspruechliche_regelversionen_ab() {
    let source = String::from_utf8(AKTUELL.to_vec()).unwrap().replacen(
        "\"regelversion\": \"dsa-4.1-wdh3\"",
        "\"regelversion\": \"dsa-4.1-anders\"",
        1,
    );
    assert!(matches!(
        lade_heldendatei(source.as_bytes()),
        Err(Heldendateifehler::WiderspruechlicheRegelversion { .. })
    ));

    assert!(matches!(
        Heldendatei::neu(neuer_held("dsa-4.1-anders"), &manifest()),
        Err(Heldendateifehler::WiderspruechlicheRegelversion { .. })
    ));
}

#[test]
fn vergleicht_den_vollstaendigen_regelpaketfingerabdruck() {
    type Referenzmutation = (Regelpaketfeld, fn(&mut Regelpaketreferenz));

    let manifest = manifest();
    let reference = Regelpaketreferenz::aus_manifest(&manifest);
    assert_eq!(reference.pruefe_manifest(&manifest), Ok(()));

    let mutations: [Referenzmutation; 5] = [
        (Regelpaketfeld::FormatVersion, |value| {
            value.format_version = 1
        }),
        (Regelpaketfeld::Regelversion, |value| {
            value.regelversion = Regelversion::neu("dsa-4.1-anders").unwrap();
        }),
        (Regelpaketfeld::PaketVersion, |value| {
            value.paket_version = Regelpaketversion::neu("0.2.0").unwrap();
        }),
        (Regelpaketfeld::SchemaVersion, |value| {
            value.schema_version = 1
        }),
        (Regelpaketfeld::Pruefsumme, |value| {
            value.pruefsumme.wert = Sha256Pruefsumme::neu("f".repeat(64)).unwrap();
        }),
    ];
    for (expected, mutate) in mutations {
        let mut changed = reference.clone();
        mutate(&mut changed);
        let error = changed.pruefe_manifest(&manifest).unwrap_err();
        assert_eq!(error.felder, vec![expected]);
    }
}

#[test]
fn serialisiert_hld_altbestand_als_eigenstaendigen_v4_zweig() {
    let altbestand = HldAltbestand {
        id: serde_json::from_str::<HldHeldenId>("\"hld-neutral\"").unwrap(),
        herkunft: HldHerkunft {
            archivdateiname: "neutral.hld".into(),
            archiv_pruefsumme: serde_json::from_str::<HldSha256Pruefsumme>(&format!(
                "\"{}\"",
                "0".repeat(64)
            ))
            .unwrap(),
            eintragsname: "held.xml".into(),
            eintrag_pruefsumme: serde_json::from_str::<HldSha256Pruefsumme>(&format!(
                "\"{}\"",
                "1".repeat(64)
            ))
            .unwrap(),
            xml_version: Some("5.5.3".into()),
            legacy_key: "neutral".into(),
            regelsysteme: vec!["DSA 4.1".into()],
        },
        xml_baum: XmlKnoten {
            id: "xml-root".into(),
            inhalt: XmlKnoteninhalt::Element {
                name: XmlName {
                    lokal: "held".into(),
                    namensraum: None,
                },
                attribute: Vec::new(),
                kinder: Vec::new(),
            },
        },
        bereiche: Vec::new(),
        importbericht: Vec::new(),
    };
    let dokument = Heldendatei::aus_hld_altbestand(altbestand.clone());
    let bytes = serialisiere_heldendatei(&dokument).unwrap();
    let geladen = lade_heldendatei(&bytes).unwrap();
    assert!(geladen.migrationen.is_empty());
    assert_eq!(geladen.dokument.hld_altbestand(), Some(&altbestand));
    assert!(geladen.dokument.regelpaket().is_none());
    assert_eq!(bytes, serialisiere_heldendatei(&geladen.dokument).unwrap());
}
