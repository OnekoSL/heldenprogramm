use super::*;
use heldenprogramm_contracts::WizardMerkmalswahlDto;
use heldenprogramm_domain::{Auswahlen, Regelprofil, RegelprofilId};
use heldenprogramm_rule_data::{
    MagischeAusbildungsart, Paketoperation, RegeldatenKatalogreferenz, Sammlungsziel,
    Schemaversion, Sonderfertigkeitskategorie, Zaubermerkmal, Zaubermerkmalart,
};

const ID: &str = "neutrale-sonderfertigkeit";
const BERUF: &str = "neutrale-profession";

fn angebot(held: &Heldenentwurf, paket: &Regelpaket) -> Vec<WizardMerkmalskenntnisDto> {
    formular(held, paket).0
}

fn kl(wert: i32) -> WizardAenderungDto {
    WizardAenderungDto::EigenschaftenUndSozialstatus {
        basiswerte: alle_eigenschaften()
            .map(|e| (e, if e == Eigenschaft::Klugheit { wert } else { 10 }))
            .into(),
        sozialstatus: 6,
    }
}

fn auswahl(kaufen: Option<WizardKaufwaehrung>) -> WizardAenderungDto {
    kaeuferwunsch(&[(ID, kaufen)])
}

fn kaeuferwunsch(wahlen: &[(&str, Option<WizardKaufwaehrung>)]) -> WizardAenderungDto {
    WizardAenderungDto::VorNachteileUndSonderfertigkeiten {
        veteran: false,
        gebildet: None,
        punkte_nachteile: BTreeMap::new(),
        besonderer_besitz_stufe: None,
        sprachbegabung: None,
        ersatzverbilligungen: None,
        freie_merkmale: Some(WizardMerkmalswahlDto {
            wahlen: BTreeMap::new(),
            freigaben: vec![],
            lernbelege: BTreeMap::new(),
            merkmalskenntnisse: wahlen.iter().map(|(id, w)| (katalog_id(id), *w)).collect(),
        }),
    }
}

fn fall() -> (Regelpaket, Heldenentwurf) {
    let mut p: Regelpaket = serde_json::from_slice(include_bytes!(
        "../../rule-engine/tests/fixtures/sprachschriftwahl.rulepack.json"
    ))
    .unwrap();
    p.manifest.schema_version = Schemaversion::V34;
    p.manifest.eintragsanzahlen.profession += 1;
    p.manifest.eintragsanzahlen.sonderfertigkeit += 1;
    let sf_id = katalog_id(ID);
    let mut sf = p.kataloge.sonderfertigkeit[&sf_id].clone();
    let mut index = p.referenzindex.sonderfertigkeit[&sf_id].clone();
    index.ursprungs_schema_version = Some(Schemaversion::V34);
    sf.voraussetzungen.clear();
    sf.kategorie = Sonderfertigkeitskategorie::Magisch;
    let mut op = vec![];
    for (name, merkmal, ziel) in [
        (
            "erste",
            Zaubermerkmalart::Heilung,
            Sammlungsziel::Sonderfertigkeiten,
        ),
        (
            ID,
            Zaubermerkmalart::Form,
            Sammlungsziel::VerbilligteSonderfertigkeiten,
        ),
    ] {
        sf.id = katalog_id(name);
        sf.merkmalskenntnis = Some(Zaubermerkmal {
            merkmal,
            aspekt: None,
        });
        p.referenzindex
            .sonderfertigkeit
            .insert(sf.id.clone(), index.clone());
        p.kataloge
            .sonderfertigkeit
            .insert(sf.id.clone(), sf.clone());
        op.push(Paketoperation::ReferenzHinzufuegen {
            ziel,
            referenz: RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Sonderfertigkeit,
                id: sf.id.clone(),
            },
        });
    }
    let beruf = katalog_id(BERUF);
    let mut index = p.referenzindex.profession[&beruf].clone();
    index.ursprungs_schema_version = Some(Schemaversion::V34);
    p.referenzindex
        .profession
        .insert(beruf.clone(), index.clone());
    p.referenzindex
        .profession
        .insert(katalog_id(PROFESSION_ID), index);
    let basis = p.kataloge.profession.get_mut(&beruf).unwrap();
    basis.operationen = op;
    let mut andere = basis.clone();
    andere.id = katalog_id(PROFESSION_ID);
    andere.operationen.clear();
    p.kataloge.profession.insert(andere.id.clone(), andere);

    let mut h = Heldenentwurf::neu(
        p.manifest.regelversion.clone(),
        Regelprofil {
            id: RegelprofilId::neu("standard").unwrap(),
            standardregeln_aktiv: true,
            optionale_regeln: Default::default(),
            spielleiterentscheidungen: Default::default(),
        },
    );
    h.auswahlen = Some(Auswahlen {
        profession: Some(referenz(&p, Katalogart::Profession, BERUF).unwrap()),
        ..Default::default()
    });
    let h = wende_wizardaenderung_an(&h, &p, kl(13))
        .unwrap()
        .heldenentwurf;
    (p, h)
}

#[test]
fn gekauft_einmal_mit_gp_und_ausdruecklich_widerrufbar() {
    let (p, h) = fall();
    let options = angebot(&h, &p);
    assert_eq!(options.len(), 1);
    assert_eq!(options[0].gewaehlt, None);
    assert_eq!(options[0].gp, Some(1));
    let gekauft = wende_wizardaenderung_an(&h, &p, auswahl(Some(WizardKaufwaehrung::Gp)))
        .unwrap()
        .heldenentwurf;
    let kauf = gekauft
        .sonderfertigkeiten
        .iter()
        .find(|s| kaufquelle(s).is_some())
        .unwrap();
    assert_eq!(kauf.effektive_gp_kosten, Some(1));
    assert!(kauf.einsetzbar);
    assert_eq!(
        angebot(&gekauft, &p)[0].gewaehlt,
        Some(WizardKaufwaehrung::Gp)
    );
    assert!(
        !wende_wizardaenderung_an(&gekauft, &p, auswahl(Some(WizardKaufwaehrung::Gp)))
            .unwrap()
            .geaendert
    );
    let ohne = wende_wizardaenderung_an(&gekauft, &p, auswahl(None))
        .unwrap()
        .heldenentwurf;
    assert_eq!(ohne.sonderfertigkeiten, h.sonderfertigkeiten);
}

#[test]
fn start_ap_legt_konto_an_und_wechsel_bucht_ausschliesslich_die_gewaehlte_waehrung() {
    let (p, h) = fall();
    assert!(h.ap_konto.is_none());
    assert_eq!(angebot(&h, &p)[0].ap, Some(50));
    let ap = wende_wizardaenderung_an(&h, &p, auswahl(Some(WizardKaufwaehrung::Ap)))
        .unwrap()
        .heldenentwurf;
    let konto = ap.ap_konto.as_ref().unwrap();
    assert_eq!(konto.startwert - konto.saldo, 50);
    assert_eq!(ap.gp_konto, h.gp_konto);
    assert_eq!(angebot(&ap, &p)[0].gewaehlt, Some(WizardKaufwaehrung::Ap));
    assert_eq!(
        werte_heldenentwurf_aus(&ap, &p).unwrap().ap_konto,
        ap.ap_konto
    );
    let gp = wende_wizardaenderung_an(&ap, &p, auswahl(Some(WizardKaufwaehrung::Gp)))
        .unwrap()
        .heldenentwurf;
    assert_eq!(gp.ap_konto.as_ref().unwrap().saldo, konto.startwert);
    assert_eq!(gp.gp_konto.saldo, h.gp_konto.saldo - 1);
    let ap_neu = wende_wizardaenderung_an(&gp, &p, auswahl(Some(WizardKaufwaehrung::Ap)))
        .unwrap()
        .heldenentwurf;
    assert_eq!(ap_neu.ap_konto, ap.ap_konto);
    assert_eq!(ap_neu.gp_konto, ap.gp_konto);
    let ohne = wende_wizardaenderung_an(&ap_neu, &p, auswahl(None))
        .unwrap()
        .heldenentwurf;
    assert_eq!(ohne.ap_konto.as_ref().unwrap().saldo, konto.startwert);
    assert_eq!(ohne.gp_konto, h.gp_konto);
}

#[test]
fn alte_eingaben_bleiben_unveraendert_und_enthalten_ist_keine_zahlungswahl() {
    let alt = serde_json::json!({"wahlen": {}, "freigaben": []});
    let dto: WizardMerkmalswahlDto = serde_json::from_value(alt.clone()).unwrap();
    assert_eq!(serde_json::to_value(dto).unwrap(), alt);
    for wert in ["enthalten", "unbekannt"] {
        let json = serde_json::json!({"wahlen": {}, "merkmalskenntnisse": {"eins": wert}});
        assert!(serde_json::from_value::<WizardMerkmalswahlDto>(json).is_err());
    }
}

#[test]
fn sinkende_kl_behaelt_widerruf_ohne_neuen_kauf_zu_erlauben() {
    let (p, h) = fall();
    let gekauft = wende_wizardaenderung_an(&h, &p, auswahl(Some(WizardKaufwaehrung::Gp)))
        .unwrap()
        .heldenentwurf;
    let vorher = wende_wizardaenderung_an(&gekauft, &p, kl(12)).unwrap();
    assert!(vorher.verworfene_folgeentscheidungen.is_empty());
    let korrigieren = angebot(&vorher.heldenentwurf, &p);
    assert_eq!(korrigieren.len(), 1);
    assert_eq!(korrigieren[0].gewaehlt, Some(WizardKaufwaehrung::Gp));
    assert_eq!(korrigieren[0].gp, None);
    assert_eq!(korrigieren[0].ap, None);
    let ohne = wende_wizardaenderung_an(&vorher.heldenentwurf, &p, auswahl(None))
        .unwrap()
        .heldenentwurf;
    assert!(angebot(&ohne, &p).is_empty());
    assert!(wende_wizardaenderung_an(&ohne, &p, auswahl(Some(WizardKaufwaehrung::Gp))).is_err());
}

#[test]
fn ausbildungswechsel_entfernt_nur_den_zugeordneten_kauf() {
    let (p, h) = fall();
    let gekauft = wende_wizardaenderung_an(&h, &p, auswahl(Some(WizardKaufwaehrung::Gp)))
        .unwrap()
        .heldenentwurf;
    let neu = wende_wizardaenderung_an(
        &gekauft,
        &p,
        WizardAenderungDto::Profession {
            id: katalog_id(PROFESSION_ID),
        },
    )
    .unwrap();
    assert!(neu.heldenentwurf.sonderfertigkeiten.is_empty());
    assert!(neu
        .verworfene_folgeentscheidungen
        .iter()
        .any(|e| e.grund == Verwerfungsgrund::UrsprungEntfallen
            && e.regel_id.as_str() == "gen-sf-kauf"));
    let mut manipuliert = h.clone();
    manipuliert.auswahlen = neu.heldenentwurf.auswahlen;
    assert!(
        wende_wizardaenderung_an(&manipuliert, &p, auswahl(Some(WizardKaufwaehrung::Gp))).is_err()
    );
}

#[test]
fn andere_rabatte_und_fremde_kaeufe_sind_nicht_editierbar() {
    let (mut p, h) = fall();
    let mut gekauft = wende_wizardaenderung_an(&h, &p, auswahl(Some(WizardKaufwaehrung::Gp)))
        .unwrap()
        .heldenentwurf;
    let kauf = gekauft
        .sonderfertigkeiten
        .iter_mut()
        .find(|s| kaufquelle(s).is_some())
        .unwrap();
    kauf.instanz_id = InstanzId::neu("freier-kauf").unwrap();
    assert!(angebot(&gekauft, &p).is_empty());
    assert!(wende_wizardaenderung_an(&gekauft, &p, auswahl(None)).is_err());
    p.kataloge
        .sonderfertigkeit
        .get_mut(&katalog_id(ID))
        .unwrap()
        .merkmalskenntnis = None;
    assert!(angebot(&h, &p).is_empty());
    assert!(wende_wizardaenderung_an(&h, &p, auswahl(Some(WizardKaufwaehrung::Gp))).is_err());
}

const WEITERE: &str = "weitere-sf";
const SPRUCH: &str = "neutraler-zauber";

fn magischer_fall(art: MagischeAusbildungsart) -> (Regelpaket, Heldenentwurf) {
    use heldenprogramm_rule_data::{
        Bedingung, Magiestatus, ProfessionsMagiepaket, Vergleichsoperator, WertOderWahlgruppe,
        Wertausdruck, Wertvergabe,
    };
    let (mut p, h) = fall();
    p.manifest.schema_version = Schemaversion::V35;
    let id = katalog_id(WEITERE);
    let quelle = katalog_id(ID);
    let mut sf = p.kataloge.sonderfertigkeit[&quelle].clone();
    let mut index = p.referenzindex.sonderfertigkeit[&quelle].clone();
    let spruch = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Zauber,
        id: katalog_id(SPRUCH),
    };
    let rep = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Repraesentation,
        id: katalog_id("neutrale-repraesentation"),
    };
    index.ursprungs_schema_version = Some(Schemaversion::V35);
    sf.id = id.clone();
    sf.merkmalskenntnis = None;
    sf.magische_ausbildung = Some(MagischeAusbildung {
        art,
        hinweis: "Ein Testzauber muss auf 6 gesteigert sein.".into(),
        repraesentation: (art == MagischeAusbildungsart::ZweiteRepraesentation)
            .then_some(rep.clone()),
        elemente: vec![],
    });
    sf.voraussetzungen = vec![Bedingung::Vergleich {
        links: Wertausdruck::Zauberwert {
            zauber: spruch.clone(),
        },
        operator: Vergleichsoperator::Mindestens,
        rechts: Wertausdruck::Ganzzahl { wert: 6 },
    }];
    p.kataloge.sonderfertigkeit.insert(id.clone(), sf);
    p.referenzindex.sonderfertigkeit.insert(id.clone(), index);
    p.manifest.eintragsanzahlen.sonderfertigkeit += 1;
    let beruf = p.kataloge.profession.get_mut(&katalog_id(BERUF)).unwrap();
    beruf.magiepaket = Some(ProfessionsMagiepaket {
        akademielehre: None,
        magiestatus: Some(Magiestatus::Vollzauberer),
        asp_modifikation: None,
        repraesentation: Some(rep),
        fremdzauber: vec![],
        ritualkenntnis: None,
        merkmale: vec![],
        hauszauber: vec![],
        zauber: vec![WertOderWahlgruppe::Wert {
            vergabe: Wertvergabe {
                referenz: spruch,
                wert: Wertausdruck::Ganzzahl { wert: 5 },
            },
        }],
        verbilligte_zauber: vec![],
        sonderfertigkeiten: vec![],
    });
    beruf.operationen.push(Paketoperation::ReferenzHinzufuegen {
        ziel: Sammlungsziel::VerbilligteSonderfertigkeiten,
        referenz: RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Sonderfertigkeit,
            id,
        },
    });
    let h = werte_heldenentwurf_aus(&h, &p).unwrap();
    (p, h)
}

#[test]
fn ruhend_gekauft_und_nach_zaubersteigerung_einsetzbar() {
    use heldenprogramm_domain::{Steigerung, Steigerungsgrund};
    let (p, h) = magischer_fall(MagischeAusbildungsart::Standard);
    let erste = formular(&h, &p).1.remove(0);
    assert!(!erste.voraussetzungen_erfuellt && erste.sperrgrund.is_none());
    assert_eq!(
        (erste.ap, erste.gp, erste.gewaehlt),
        (Some(50), Some(1), None)
    );
    let mut kauf = wende_wizardaenderung_an(
        &h,
        &p,
        kaeuferwunsch(&[(WEITERE, Some(WizardKaufwaehrung::Ap))]),
    )
    .unwrap()
    .heldenentwurf;
    let konto = kauf.ap_konto.as_ref().unwrap();
    assert_eq!(konto.startwert - konto.saldo, 50);
    let ruhend = formular(&kauf, &p).1.remove(0);
    assert!(!ruhend.voraussetzungen_erfuellt && ruhend.sperrgrund.is_none());
    assert_eq!(ruhend.gewaehlt, Some(WizardKaufwaehrung::Ap));
    kauf.zauber
        .as_mut()
        .unwrap()
        .get_mut(&katalog_id(SPRUCH))
        .unwrap()
        .steigerungen
        .push(Steigerung {
            von: Some(5),
            auf: 6,
            ap_kosten: 0,
            grund: Steigerungsgrund::Wertsteigerung,
            quelle: p.kataloge.zauber[&katalog_id(SPRUCH)].quelle.clone(),
        });
    let gesteigert = werte_heldenentwurf_aus(&kauf, &p).unwrap();
    assert_eq!(
        gesteigert.zauber.as_ref().unwrap()[&katalog_id(SPRUCH)].endwert,
        6
    );
    let aktiv = formular(&gesteigert, &p).1.remove(0);
    assert!(aktiv.voraussetzungen_erfuellt);
    assert_eq!(aktiv.gewaehlt, ruhend.gewaehlt);
}

#[test]
fn gemischte_kaeufe_behalten_fremde_entscheidungen_und_zahlungsweise() {
    use WizardKaufwaehrung::{Ap, Gp};
    let (p, h) = magischer_fall(MagischeAusbildungsart::Standard);
    let kaufen = |h, w| {
        wende_wizardaenderung_an(h, &p, kaeuferwunsch(w))
            .unwrap()
            .heldenentwurf
    };
    let beide = kaufen(&h, &[(ID, Some(Gp)), (WEITERE, Some(Ap))]);
    let (mk, sf) = formular(&beide, &p);
    assert_eq!((mk[0].gewaehlt, sf[0].gewaehlt), (Some(Gp), Some(Ap)));
    let wechsel = kaufen(&beide, &[(ID, Some(Ap))]);
    let (mk, sf) = formular(&wechsel, &p);
    assert_eq!((mk[0].gewaehlt, sf[0].gewaehlt), (Some(Ap), Some(Ap)));
    let eine = kaufen(&wechsel, &[(WEITERE, None)]);
    let (mk, sf) = formular(&eine, &p);
    assert_eq!((mk[0].gewaehlt, sf[0].gewaehlt), (Some(Ap), None));
    assert_eq!(
        eine.ap_konto.as_ref().unwrap().saldo,
        beide.ap_konto.as_ref().unwrap().saldo
    );
    let ohne = kaufen(&eine, &[(ID, None)]);
    assert_eq!(ohne.sonderfertigkeiten, h.sonderfertigkeiten);
}

#[test]
fn gesperrte_ausbildung_zeigt_preis_und_lernzeit_ohne_erwerb() {
    let (p, h) = magischer_fall(MagischeAusbildungsart::ZweiteRepraesentation);
    let sf = formular(&h, &p).1.remove(0);
    assert!(sf.sperrgrund.is_some());
    assert_eq!(sf.lernmonate, Some(12));
    assert_eq!((sf.ap, sf.gp, sf.gewaehlt), (Some(50), Some(1), None));
    assert!(wende_wizardaenderung_an(
        &h,
        &p,
        kaeuferwunsch(&[(WEITERE, Some(WizardKaufwaehrung::Gp))])
    )
    .is_err());
    let mut eingabe = auswahl(Some(WizardKaufwaehrung::Gp));
    let WizardAenderungDto::VorNachteileUndSonderfertigkeiten {
        freie_merkmale: Some(wahl),
        ..
    } = &mut eingabe
    else {
        unreachable!()
    };
    wahl.lernbelege.insert(
        katalog_id(ID),
        Sonderfertigkeitslernbeleg {
            monate: 12,
            anerkannt: true,
            laengere_unterbrechungen: false,
            reisebeleg: false,
            begruendung: "Beispiel".into(),
        },
    );
    assert!(wende_wizardaenderung_an(&h, &p, eingabe).is_err());
}

#[test]
fn belegpflichtige_paketvariante_behaelt_paar_und_beleg_bis_zur_abwahl() {
    use heldenprogramm_rule_data::{
        Sonderfertigkeitsparameterbindung, Sonderfertigkeitsvariante, Sonderfertigkeitsvergabeart,
    };
    use WizardKaufwaehrung::{Ap, Gp};
    let (mut p, h) = magischer_fall(MagischeAusbildungsart::Standard);
    let [feuer, wasser] = ["Feuer", "Wasser"].map(|a| Zaubermerkmal {
        merkmal: Zaubermerkmalart::Elementar,
        aspekt: Some(a.into()),
    });
    p.kataloge
        .sonderfertigkeit
        .get_mut(&katalog_id("erste"))
        .unwrap()
        .merkmalskenntnis = Some(feuer.clone());
    let sf = p
        .kataloge
        .sonderfertigkeit
        .get_mut(&katalog_id(WEITERE))
        .unwrap();
    let m = sf.magische_ausbildung.as_mut().unwrap();
    m.art = MagischeAusbildungsart::ElementarharmonisierteAura;
    m.elemente = vec![feuer, wasser];
    sf.wirkungen.push(
        heldenprogramm_rule_data::Sonderfertigkeitswirkung::Kurzregel {
            regel: heldenprogramm_rule_data::Ritualkurzregel {
                text: "Ausschlüsse beim Nachweis prüfen.".into(),
                quelle: sf.quelle.clone(),
            },
        },
    );
    sf.voraussetzungen.clear();
    let paar = katalog_id("paar");
    sf.varianten = vec![Sonderfertigkeitsvariante {
        id: paar.clone(),
        anzeig_name: "Paar".into(),
        voraussetzungen: vec![],
        verbreitung: None,
        kosten: None,
        wirkungen: vec![],
        quelle: sf.quelle.clone(),
    }];
    let beruf = p.kataloge.profession.get_mut(&katalog_id(BERUF)).unwrap();
    *beruf.operationen.last_mut().unwrap() = Paketoperation::SonderfertigkeitVergeben {
        id: katalog_id("rabatt"),
        vergabe: Sonderfertigkeitsvergabeart::Verbilligt,
        sonderfertigkeit: RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Sonderfertigkeit,
            id: sf.id.clone(),
        },
        variante: Sonderfertigkeitsparameterbindung::Fest { id: paar.clone() },
        quelle: sf.quelle.clone(),
    };
    let h = werte_heldenentwurf_aus(&h, &p).unwrap();
    let angebot = formular(&h, &p).1.remove(0);
    assert_eq!(angebot.lernmonate, Some(6));
    assert!(angebot
        .hinweis
        .contains("Ausschlüsse beim Nachweis prüfen."));
    assert!(angebot.sperrgrund.is_none());
    let beleg = Sonderfertigkeitslernbeleg {
        monate: 6,
        anerkannt: true,
        laengere_unterbrechungen: false,
        reisebeleg: false,
        begruendung: "Anerkannte Kontemplation am geeigneten Ort ohne Ausschlussgründe.".into(),
    };
    let kauf = |h: &Heldenentwurf, zahlung, beleg: Option<Sonderfertigkeitslernbeleg>| {
        let mut eingabe = kaeuferwunsch(&[(WEITERE, zahlung)]);
        let WizardAenderungDto::VorNachteileUndSonderfertigkeiten {
            freie_merkmale: Some(wahl),
            ..
        } = &mut eingabe
        else {
            unreachable!()
        };
        if let Some(b) = beleg {
            wahl.lernbelege.insert(katalog_id(WEITERE), b);
        }
        wende_wizardaenderung_an(h, &p, eingabe)
    };
    assert!(kauf(&h, Some(Gp), None).is_err());
    assert!(kauf(
        &h,
        Some(Gp),
        Some(Sonderfertigkeitslernbeleg {
            monate: 5,
            ..beleg.clone()
        })
    )
    .is_err());
    let gp = kauf(&h, Some(Gp), Some(beleg.clone()))
        .unwrap()
        .heldenentwurf;
    let ap = kauf(&gp, Some(Ap), None).unwrap().heldenentwurf;
    let aktiv = formular(&ap, &p).1.remove(0);
    assert_eq!(aktiv.gewaehlt, Some(Ap));
    assert_eq!(aktiv.lernbeleg, Some(beleg));
    assert!(aktiv.voraussetzungen_erfuellt && aktiv.sperrgrund.is_none());
    let zustand = ap
        .sonderfertigkeiten
        .iter()
        .find(|s| kaufquelle(s).is_some())
        .unwrap();
    assert_eq!(
        zustand.variante.as_ref().and_then(referenz_id),
        Some(paar.as_str())
    );
    assert_eq!(
        kauf(&ap, None, None)
            .unwrap()
            .heldenentwurf
            .sonderfertigkeiten,
        h.sonderfertigkeiten
    );
}

#[test]
fn anerkannter_lernnachweis_ohne_mindestdauer_erlaubt_ruhenden_kauf() {
    let (p, h) = magischer_fall(MagischeAusbildungsart::Lernnachweis);
    let angebot = formular(&h, &p).1.remove(0);
    assert_eq!(angebot.lernmonate, Some(0));
    assert!(angebot.sperrgrund.is_none());
    let mut eingabe = kaeuferwunsch(&[(WEITERE, Some(WizardKaufwaehrung::Gp))]);
    assert!(wende_wizardaenderung_an(&h, &p, eingabe.clone()).is_err());
    let WizardAenderungDto::VorNachteileUndSonderfertigkeiten {
        freie_merkmale: Some(wahl),
        ..
    } = &mut eingabe
    else {
        unreachable!()
    };
    wahl.lernbelege.insert(
        katalog_id(WEITERE),
        Sonderfertigkeitslernbeleg {
            monate: 0,
            reisebeleg: false,
            laengere_unterbrechungen: false,
            anerkannt: true,
            begruendung: "Vermittlung nachgewiesen".into(),
        },
    );
    let neu = wende_wizardaenderung_an(&h, &p, eingabe)
        .unwrap()
        .heldenentwurf;
    let sf = formular(&neu, &p).1.remove(0);
    assert_eq!(sf.gewaehlt, Some(WizardKaufwaehrung::Gp));
    assert!(!sf.voraussetzungen_erfuellt && sf.sperrgrund.is_none());
    assert_eq!(neu.gp_konto.saldo, h.gp_konto.saldo - 1);
}

#[test]
fn nur_uebertragener_kulturrabatt_eroeffnet_magischen_kauf() {
    let (p, mut h) = fall();
    let sf = h.sonderfertigkeiten.iter_mut().find(|s| rabatt(s)).unwrap();
    sf.herkunft = Herkunft::Kultur;
    sf.instanz_id = InstanzId::neu("paket-rabatt:quelle").unwrap();
    assert!(angebot(&h, &p).is_empty());
    let sf = h
        .sonderfertigkeiten
        .iter_mut()
        .find(|s| s.herkunft == Herkunft::Kultur)
        .unwrap();
    sf.rabattquellen
        .push(heldenprogramm_domain::Rabattbeleg::neu("ersatzverbilligung:ort:quelle").unwrap());
    assert_eq!(angebot(&h, &p).len(), 1);
    let mut vorlage = h.clone();
    let mut kauf = h
        .sonderfertigkeiten
        .iter()
        .find(|s| rabatt(s))
        .unwrap()
        .clone();
    kauf.herkunft = Herkunft::Gekauft;
    kauf.erworben = true;
    kauf.zahlungswaehrung = Zahlungswaehrung::Ap;
    kauf.instanz_id =
        InstanzId::neu(format!("{SONDERFERTIGKEIT}{ID}:paket-rabatt:quelle")).unwrap();
    assert_eq!(kaufquelle(&kauf), Some("paket-rabatt:quelle"));
    vorlage.sonderfertigkeiten.push(kauf);
    assert!(entferne_entfallene(&mut vorlage, &h).is_empty());
    h.sonderfertigkeiten
        .retain(|s| s.herkunft != Herkunft::Kultur);
    assert_eq!(entferne_entfallene(&mut vorlage, &h).len(), 1);
}
