use std::collections::{BTreeMap, BTreeSet};

use super::*;

fn paket() -> Regelpaket {
    serde_json::from_slice(include_bytes!("../tests/fixtures/neutral.rulepack.json")).unwrap()
}

fn profil() -> Regelprofil {
    Regelprofil {
        id: RegelprofilId::neu("standard").unwrap(),
        standardregeln_aktiv: true,
        optionale_regeln: BTreeSet::new(),
        spielleiterentscheidungen: BTreeSet::new(),
    }
}

fn referenz(paket: &Regelpaket, art: Katalogart, id: &str) -> Katalogreferenz {
    let id = KatalogId::neu(id).unwrap();
    let index = indexeintrag(paket, art, &id).unwrap();
    Katalogreferenz::Aufgeloest {
        katalogart: art,
        id,
        anzeig_name: index.anzeig_name.clone(),
        katalogversion: index.katalogversion.clone(),
        quelle: index.quelle.clone(),
    }
}

fn wert(wert: f64) -> Wertzustand {
    let wert = Fachzahl::neu(wert).unwrap();
    Wertzustand {
        basiswert: wert,
        modifikatoren: Vec::new(),
        endwert: wert,
    }
}

fn ausstehendes_alter() -> Katalogreferenz {
    Katalogreferenz::Ausstehend {
        katalogart: Katalogart::Altersgrundgruppe,
        erwartete_id: Some(KatalogId::neu("neutrale-altersgruppe").unwrap()),
        anzeig_name: "Neutrale Altersgruppe".to_owned(),
        grund: AusstehenderReferenzgrund::KatalogtypNochNichtFormalisiert,
        detail: Some("Altersgrundgruppen sind noch nicht formalisiert".to_owned()),
        quelle: None,
    }
}

fn vollstaendiger_held(paket: &Regelpaket) -> Heldenentwurf {
    let mut held = Heldenentwurf::neu(paket.manifest.regelversion.clone(), profil());
    held.geschlecht = Some(Geschlecht::Divers);
    held.aussehen = Some(Aussehenszustand {
        wuerfe: vec![Aussehenswurf {
            tabelle_id: KatalogId::neu("groesse").unwrap(),
            ergebnisse: vec![4],
        }],
        tabellenwerte: BTreeMap::from([(
            KatalogId::neu("alt").unwrap(),
            "darf nicht erhalten bleiben".to_owned(),
        )]),
        groesse_cm: Some(999),
        gewicht_stein: Some(Fachzahl::neu(999.0).unwrap()),
    });
    held.konzept = Some(Konzept {
        rolle: "Neutraler Referenzheld".to_owned(),
        notizen: None,
    });
    held.auswahlen = Some(Auswahlen {
        rasse: Some(referenz(paket, Katalogart::Rasse, "neutrale-rasse")),
        rassenvarianten: Vec::new(),
        kultur: Some(referenz(paket, Katalogart::Kultur, "neutrale-kultur")),
        kulturvarianten: Vec::new(),
        profession: Some(referenz(
            paket,
            Katalogart::Profession,
            "neutrale-profession",
        )),
        professionsvarianten: Vec::new(),
        weitere_professionen: Vec::new(),
        paketwahlen: Vec::new(),
    });
    held.eigenschaften = Some(BTreeMap::from([
        (Eigenschaft::Mut, wert(12.0)),
        (Eigenschaft::Klugheit, wert(13.0)),
        (Eigenschaft::Intuition, wert(12.0)),
        (Eigenschaft::Charisma, wert(11.0)),
        (Eigenschaft::Fingerfertigkeit, wert(14.0)),
        (Eigenschaft::Gewandtheit, wert(12.0)),
        (Eigenschaft::Konstitution, wert(13.0)),
        (Eigenschaft::Koerperkraft, wert(13.0)),
    ]));
    held.sozialstatus = Some(Sozialstatus {
        profession_minimum: 0,
        kultur_maximum: None,
        profession_maximum: 10,
        effektives_maximum: 10,
        gewaehlt: 0,
        gp_kosten: 999,
    });
    held.vorteile = Some(Vec::new());
    held.nachteile = Some(Vec::new());
    held.ap_konto = Some(Punktekonto {
        waehrung: Waehrung::Ap,
        startwert: 999,
        buchungen: Vec::new(),
        saldo: -999,
    });
    held.talente = Some(BTreeMap::new());
    held.alter = Some(Alterszustand {
        grundgruppe: ausstehendes_alter(),
        minimum: Fachzahl::neu(16.0).unwrap(),
        maximum: Fachzahl::neu(18.0).unwrap(),
        zufallsformel: Formeltext::neu("15+W3").unwrap(),
        wahl: Alterswahl::Frei {
            alter: Fachzahl::neu(17.0).unwrap(),
        },
        modifikatoren: Vec::new(),
        endalter: Fachzahl::neu(999.0).unwrap(),
    });
    let null = wert(0.0);
    held.abgeleitete_werte = Some(AbgeleiteteWerte {
        lebensenergie: null.clone(),
        ausdauer: null.clone(),
        wundschwelle: null.clone(),
        astralenergie: None,
        karmaenergie: None,
        at_basis: null.clone(),
        pa_basis: null.clone(),
        fk_basis: null.clone(),
        ini_basis: null.clone(),
        magieresistenz: null.clone(),
        geschwindigkeit: null,
    });
    held.kampfwerte = Some(Vec::new());
    held.ausruestung = Some(Ausruestung {
        professionspaket: Vec::new(),
        startkapital_silbertaler: 999,
        zusatzbudget_silbertaler: 0,
        kauefe: Vec::new(),
        restgeld_silbertaler: Fachzahl::neu(-999.0).unwrap(),
        besonderer_besitz: Vec::new(),
    });
    held.biografie = Some(Biografie {
        name: "Alrik Neutral".to_owned(),
        aussehen: None,
        hintergrund: None,
        motivation: None,
        zwanzig_fragen: BTreeMap::new(),
    });
    held
}

#[test]
fn lehnt_systemische_regelversions_und_paketfehler_ab() {
    let paket = paket();
    let mut held = vollstaendiger_held(&paket);
    held.regelversion = Regelversion::neu("dsa-4.1-anders").unwrap();
    assert!(matches!(
        werte_heldenentwurf_aus(&held, &paket),
        Err(Regelenginefehler::RegelversionWiderspruch { .. })
    ));

    let mut inkonsistent = paket;
    inkonsistent.manifest.eintragsanzahlen.rasse = 2;
    assert!(matches!(
        werte_heldenentwurf_aus(&vollstaendiger_held(&inkonsistent), &inkonsistent),
        Err(Regelenginefehler::Paketinkonsistent { .. })
    ));
}

#[test]
fn auswertung_ist_rein_kanonisch_und_bytegleich() {
    let paket = paket();
    let held = vollstaendiger_held(&paket);
    let original = held.clone();
    let erste = werte_heldenentwurf_aus(&held, &paket).unwrap();
    let zweite = werte_heldenentwurf_aus(&held, &paket).unwrap();

    assert_eq!(held, original);
    assert_eq!(erste, zweite);
    assert_eq!(
        serde_json::to_vec(&erste).unwrap(),
        serde_json::to_vec(&zweite).unwrap()
    );
    assert_eq!(erste.ap_konto.as_ref().unwrap().startwert, 500);
    assert_ne!(
        erste
            .abgeleitete_werte
            .as_ref()
            .unwrap()
            .lebensenergie
            .endwert
            .wert(),
        0.0
    );
    assert_eq!(erste.alter.as_ref().unwrap().endalter.wert(), 17.0);
    assert_eq!(erste.aussehen.as_ref().unwrap().groesse_cm, Some(164));
    assert_eq!(
        erste
            .aussehen
            .as_ref()
            .unwrap()
            .gewicht_stein
            .as_ref()
            .unwrap()
            .wert(),
        64.0
    );
    assert!(erste.aussehen.as_ref().unwrap().tabellenwerte.is_empty());
    assert_eq!(
        erste
            .ausruestung
            .as_ref()
            .unwrap()
            .restgeld_silbertaler
            .wert(),
        0.0
    );
}

#[test]
fn fehlende_katalogfamilie_bleibt_lesbar_und_blockiert_abschluss() {
    let paket = paket();
    let ergebnis = werte_heldenentwurf_aus(&vollstaendiger_held(&paket), &paket).unwrap();

    assert_eq!(ergebnis.status, Heldenstatus::Pruefbar);
    assert!(ergebnis
        .pruefergebnisse
        .iter()
        .any(|wert| wert.code.as_str() == "REFERENZ_AUSSTEHEND"));
    assert!(ergebnis
        .pruefergebnisse
        .windows(2)
        .all(|paar| paar[0].pfad.as_str() <= paar[1].pfad.as_str()));
}

#[test]
fn akzeptierte_sl_entscheidung_schliesst_nur_passende_freigabe() {
    let paket = paket();
    let mut held = vollstaendiger_held(&paket);
    let entscheidungs_id = EntscheidungsId::neu("sl-001").unwrap();
    held.regelprofil
        .spielleiterentscheidungen
        .insert(entscheidungs_id.clone());
    held.entscheidungen.push(Entscheidung {
        id: entscheidungs_id,
        regel_id: RegelId::neu(KULTUR_REGEL).unwrap(),
        entscheidung: Entscheidungswert::Akzeptiert,
        begruendung: "Neutrale Ausnahme".to_owned(),
        entschieden_von: "SL".to_owned(),
        zeitpunkt: Zeitstempel::neu("2026-08-25T12:00:00Z").unwrap(),
    });
    held.pruefergebnisse = vec![Pruefergebnis {
        regel_id: RegelId::neu(KULTUR_REGEL).unwrap(),
        code: Pruefcode::neu("SL_TEST").unwrap(),
        schweregrad: Pruefschweregrad::FreigabeErforderlich,
        pfad: Pruefpfad::neu("/auswahlen/kultur").unwrap(),
        meldung: "Freigabe erforderlich.".to_owned(),
        quelle: quelle_fuer(KULTUR_REGEL),
    }];
    let mut auswertung = Auswertung::neu(held);
    auswertung.leite_status_ab();

    assert_eq!(auswertung.held.status, Heldenstatus::Freigegeben);
    assert_eq!(
        auswertung.held.pruefergebnisse[0].schweregrad,
        Pruefschweregrad::Hinweis
    );
}

#[test]
fn ap_zweckbindung_wird_gegen_ausgabenkategorie_geprueft() {
    let paket = paket();
    let held = vollstaendiger_held(&paket);
    let quelle = quelle_fuer(AP_REGEL);
    let bindung = ApZweckbindung::neu(
        BTreeSet::from([ApAusgabenkategorie::Talent]),
        BTreeSet::new(),
    )
    .unwrap();
    let mut auswertung = Auswertung::neu(held);
    auswertung.ap_buchungen = vec![
        neue_buchung(
            AP_REGEL,
            "zweckbindung",
            100,
            "gutschrift",
            &quelle,
            Some(bindung),
            0,
        ),
        neue_buchung(
            AP_REGEL,
            "neutrale-sonderfertigkeit",
            -100,
            "sonderfertigkeit",
            &quelle,
            None,
            1,
        ),
    ];

    auswertung.pruefe_ap_zweckbindungen(0);

    assert!(auswertung
        .held
        .pruefergebnisse
        .iter()
        .any(|wert| wert.code.as_str() == "AP_ZWECKBINDUNG_VERLETZT"));
}

#[test]
fn besonderer_besitz_als_bargeld_bleibt_sichtbar_und_wird_abgelehnt() {
    let paket = paket();
    let mut held = vollstaendiger_held(&paket);
    held.ausruestung
        .as_mut()
        .unwrap()
        .besonderer_besitz
        .push(BesondererBesitz::Bargeld {
            betrag_silbertaler: Fachzahl::neu(100.0).unwrap(),
        });

    let ergebnis = werte_heldenentwurf_aus(&held, &paket).unwrap();
    assert!(ergebnis.pruefergebnisse.iter().any(|wert| {
        wert.code.as_str() == "BESONDERER_BESITZ_ALS_GELD"
            && wert.pfad.as_str() == "/ausruestung/besonderer_besitz"
    }));
    assert!(matches!(
        ergebnis.ausruestung.unwrap().besonderer_besitz.last(),
        Some(BesondererBesitz::Bargeld { .. })
    ));
}
