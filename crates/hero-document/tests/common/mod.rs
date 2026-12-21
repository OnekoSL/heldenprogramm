use heldenprogramm_contracts::*;
use std::collections::BTreeMap;
pub fn paket() -> Regelpaket {
    serde_json::from_slice(include_bytes!(
        "../../../rule-engine/tests/fixtures/neutral.rulepack.json"
    ))
    .unwrap()
}
pub fn profil() -> Regelprofil {
    Regelprofil {
        id: RegelprofilId::neu("neutral").unwrap(),
        standardregeln_aktiv: true,
        optionale_regeln: Default::default(),
        spielleiterentscheidungen: Default::default(),
    }
}
pub fn referenz(p: &Regelpaket, art: Katalogart, id: &str) -> Katalogreferenz {
    let id = KatalogId::neu(id).unwrap();
    let map = match art {
        Katalogart::Rasse => &p.referenzindex.rasse,
        Katalogart::Kultur => &p.referenzindex.kultur,
        Katalogart::Profession => &p.referenzindex.profession,
        Katalogart::Altersgrundgruppe => &p.referenzindex.altersgrundgruppe,
        Katalogart::Fertigkeit => &p.referenzindex.fertigkeit,
        Katalogart::Ausruestung => &p.referenzindex.ausruestung,
        _ => panic!("Testkatalog"),
    };
    let i = &map[&id];
    Katalogreferenz::Aufgeloest {
        katalogart: art,
        id,
        anzeig_name: i.anzeig_name.clone(),
        katalogversion: i.katalogversion.clone(),
        quelle: i.quelle.clone(),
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

pub fn vollstaendiger_held(paket: &Regelpaket) -> Heldenentwurf {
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
        professionshauptvariante: None,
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
        grundgruppe: referenz(
            paket,
            Katalogart::Altersgrundgruppe,
            "neutrale-altersgrundgruppe",
        ),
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
