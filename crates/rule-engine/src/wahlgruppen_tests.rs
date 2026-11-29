use super::*;

fn gruppe(id: &str) -> Wahlgruppe {
    Wahlgruppe {
        id: KatalogId::neu(id).unwrap(),
        minimum: 1,
        maximum: 1,
        verschieden: true,
        ausschluss_wahlgruppen: BTreeSet::new(),
        ausgeschlossene_optionen: BTreeSet::new(),
        optionen: vec![RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Fertigkeit,
            id: KatalogId::neu("neutrales-talent").unwrap(),
        }],
        wert_je_wahl: Wertausdruck::Ganzzahl { wert: 4 },
        punktebudget: None,
        maximum_pro_option: None,
        ziel_muss_aktiv_sein: false,
    }
}

fn wahl(paket: &Regelpaket, id: &str, ursprung: &str) -> Paketwahl {
    Paketwahl {
        sonderfertigkeitsvariante: None,
        ursprung: referenz(paket, Katalogart::Profession, ursprung),
        wahlgruppen_id: KatalogId::neu(id).unwrap(),
        gewaehlt: vec![referenz(paket, Katalogart::Fertigkeit, "neutrales-talent")],
        punkteverteilung: None,
    }
}

#[test]
fn paketwahl_ausschluss_gilt_fuer_beide_gruppen_unabhaengig_der_reihenfolge() {
    for umgekehrt in [false, true] {
        let mut paket = paket();
        let mut a = gruppe("hilfe-vier");
        let b = gruppe("hilfe-zwei");
        a.ausschluss_wahlgruppen.insert(b.id.clone());
        let mut gruppen = vec![a, b];
        if umgekehrt {
            gruppen.reverse();
        }
        paket
            .kataloge
            .profession
            .get_mut(&KatalogId::neu("neutrale-profession").unwrap())
            .unwrap()
            .wahlgruppen = gruppen.clone();
        let mut held = vollstaendiger_held(&paket);
        held.auswahlen.as_mut().unwrap().paketwahlen = vec![
            wahl(&paket, "hilfe-vier", "neutrale-profession"),
            wahl(&paket, "hilfe-zwei", "neutrale-profession"),
        ];
        let vorher = held.auswahlen.as_ref().unwrap().paketwahlen.clone();
        let mut auswertung = Auswertung::neu(held.clone());
        for gruppe in &gruppen {
            auswertung.werte_wahlgruppe_aus(
                &KatalogId::neu("neutrale-profession").unwrap(),
                gruppe,
                &paket,
                PROFESSION_REGEL,
                "TEST_WAHL",
            );
        }
        assert_eq!(
            auswertung
                .held
                .pruefergebnisse
                .iter()
                .filter(|e| e.code.as_str() == "PAKETWAHL_AUSSCHLUSS")
                .count(),
            2
        );
        assert!(auswertung.held.talente.as_ref().unwrap().is_empty());
        let abgeglichen =
            gleiche_heldenentwurf_nach_aenderung_ab(&held, &paket, Erstellungsschritt::Profession)
                .unwrap();
        assert_eq!(
            abgeglichen.heldenentwurf.auswahlen.unwrap().paketwahlen,
            vorher
        );
        assert!(abgeglichen.verworfene_folgeentscheidungen.is_empty());
    }
}

#[test]
fn paketwahl_festes_haupttalent_ist_in_hilfswahl_unzulaessig() {
    let paket = paket();
    let mut gruppe = gruppe("hilfstalente");
    gruppe
        .ausgeschlossene_optionen
        .insert(KatalogId::neu("neutrales-talent").unwrap());
    let mut held = vollstaendiger_held(&paket);
    held.auswahlen.as_mut().unwrap().paketwahlen =
        vec![wahl(&paket, "hilfstalente", "neutrale-profession")];
    let mut auswertung = Auswertung::neu(held);
    auswertung.werte_wahlgruppe_aus(
        &KatalogId::neu("neutrale-profession").unwrap(),
        &gruppe,
        &paket,
        PROFESSION_REGEL,
        "TEST_WAHL",
    );
    assert!(auswertung
        .held
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "PAKETWAHL_AUSSCHLUSS"));
    assert!(auswertung.held.talente.as_ref().unwrap().is_empty());
}

#[test]
fn paketwahl_ausschluss_betrifft_nur_den_eigenen_paketursprung() {
    let paket = paket();
    let mut gruppe = gruppe("hilfstalente");
    gruppe
        .ausschluss_wahlgruppen
        .insert(KatalogId::neu("andere-wahl").unwrap());
    let mut andere_wahl = wahl(&paket, "andere-wahl", "neutrale-profession");
    andere_wahl.ursprung = referenz(&paket, Katalogart::Kultur, "neutrale-kultur");
    let mut held = vollstaendiger_held(&paket);
    held.auswahlen.as_mut().unwrap().paketwahlen = vec![
        wahl(&paket, "hilfstalente", "neutrale-profession"),
        andere_wahl,
    ];
    let mut auswertung = Auswertung::neu(held);
    auswertung.werte_wahlgruppe_aus(
        &KatalogId::neu("neutrale-profession").unwrap(),
        &gruppe,
        &paket,
        PROFESSION_REGEL,
        "TEST_WAHL",
    );
    assert!(auswertung.held.pruefergebnisse.is_empty());
    assert_eq!(
        auswertung.held.talente.as_ref().unwrap()[&KatalogId::neu("neutrales-talent").unwrap()]
            .startwert_aus_paketen,
        Some(4)
    );
}

#[test]
fn paketwahl_punktebudget_verlangt_exakte_nichtnegative_auswahlverteilung() {
    let paket = paket();
    let talent = KatalogId::neu("neutrales-talent").unwrap();
    let fremd = KatalogId::neu("neutrale-kenntnis").unwrap();
    for (verteilung, gueltig) in [
        (None, false),
        (Some(BTreeMap::new()), false),
        (Some(BTreeMap::from([(fremd.clone(), 3)])), false),
        (
            Some(BTreeMap::from([(talent.clone(), 3), (fremd.clone(), 0)])),
            false,
        ),
        (
            Some(BTreeMap::from([(talent.clone(), 4), (fremd.clone(), -1)])),
            false,
        ),
        (Some(BTreeMap::from([(talent.clone(), -1)])), false),
        (
            Some(BTreeMap::from([
                (talent.clone(), i32::MAX),
                (fremd, i32::MAX),
            ])),
            false,
        ),
        (Some(BTreeMap::from([(talent.clone(), 2)])), false),
        (Some(BTreeMap::from([(talent, 3)])), true),
    ] {
        let mut gruppe = gruppe("punktewahl");
        gruppe.punktebudget = Some(3);
        gruppe.maximum_pro_option = Some(3);
        let mut auswahl = wahl(&paket, "punktewahl", "neutrale-profession");
        auswahl.punkteverteilung = verteilung.clone();
        let mut held = vollstaendiger_held(&paket);
        held.auswahlen.as_mut().unwrap().paketwahlen = vec![auswahl];
        let mut auswertung = Auswertung::neu(held);
        auswertung.werte_wahlgruppe_aus(
            &KatalogId::neu("neutrale-profession").unwrap(),
            &gruppe,
            &paket,
            PROFESSION_REGEL,
            "TEST_WAHL",
        );
        assert_eq!(
            !auswertung
                .held
                .pruefergebnisse
                .iter()
                .any(|e| e.code.as_str() == "TEST_WAHL"),
            gueltig,
            "{verteilung:?}"
        );
        assert_eq!(
            !auswertung.held.talente.as_ref().unwrap().is_empty(),
            gueltig
        );
    }
}

#[test]
fn paketwahl_ohne_budget_darf_keine_freie_punkteverteilung_einschleusen() {
    let paket = paket();
    let gruppe = gruppe("feste-vergabe");
    let mut auswahl = wahl(&paket, "feste-vergabe", "neutrale-profession");
    auswahl.punkteverteilung = Some(BTreeMap::from([(
        KatalogId::neu("neutrales-talent").unwrap(),
        99,
    )]));
    let mut held = vollstaendiger_held(&paket);
    held.auswahlen.as_mut().unwrap().paketwahlen = vec![auswahl];
    let mut auswertung = Auswertung::neu(held);
    auswertung.werte_wahlgruppe_aus(
        &KatalogId::neu("neutrale-profession").unwrap(),
        &gruppe,
        &paket,
        PROFESSION_REGEL,
        "TEST_WAHL",
    );
    assert!(auswertung
        .held
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "TEST_WAHL"));
    assert!(auswertung.held.talente.as_ref().unwrap().is_empty());
}

#[test]
fn paketwahl_gleiche_id_in_falschem_katalog_ist_keine_zulaessige_option() {
    let paket = paket();
    let gruppe = gruppe("katalogwahl");
    let mut auswahl = wahl(&paket, "katalogwahl", "neutrale-profession");
    if let Katalogreferenz::Aufgeloest { katalogart, .. } = &mut auswahl.gewaehlt[0] {
        *katalogart = Katalogart::Ausruestung;
    }
    let mut held = vollstaendiger_held(&paket);
    held.auswahlen.as_mut().unwrap().paketwahlen = vec![auswahl];
    let mut auswertung = Auswertung::neu(held);
    auswertung.werte_wahlgruppe_aus(
        &KatalogId::neu("neutrale-profession").unwrap(),
        &gruppe,
        &paket,
        PROFESSION_REGEL,
        "TEST_WAHL",
    );
    assert!(auswertung
        .held
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "TEST_WAHL"));
    assert!(auswertung.held.talente.as_ref().unwrap().is_empty());
}

#[test]
fn paketgegenstand_ohne_kaufpreis_bleibt_enthalten_aber_ist_nicht_kaufbar() {
    let mut paket = paket();
    paket
        .kataloge
        .ausruestung
        .get_mut(&KatalogId::neu("neutrales-werkzeug").unwrap())
        .unwrap()
        .preis_silbertaler = None;
    paket
        .kataloge
        .profession
        .get_mut(&KatalogId::neu("neutrale-profession").unwrap())
        .unwrap()
        .ausruestung
        .push(ReferenzOderWahlgruppe::Referenz {
            referenz: RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Ausruestung,
                id: KatalogId::neu("neutrales-werkzeug").unwrap(),
            },
        });
    for kaufen in [false, true] {
        let mut held = vollstaendiger_held(&paket);
        if kaufen {
            held.ausruestung
                .as_mut()
                .unwrap()
                .kauefe
                .push(Ausruestungsposition {
                    katalog: referenz(&paket, Katalogart::Ausruestung, "neutrales-werkzeug"),
                    anzahl: 1,
                    gesamtpreis_silbertaler: Fachzahl::neu(0.0).unwrap(),
                    notiz: None,
                });
        }
        let ergebnis = werte_heldenentwurf_aus(&held, &paket).unwrap();
        assert_eq!(
            ergebnis
                .pruefergebnisse
                .iter()
                .any(|e| e.code.as_str() == "AUSRUESTUNG_KAUFPREIS_UNBEKANNT"),
            kaufen
        );
        assert!(ergebnis
            .ausruestung
            .unwrap()
            .professionspaket
            .iter()
            .any(|p| heldenreferenz_id(&p.katalog)
                .is_some_and(|id| id.as_str() == "neutrales-werkzeug")));
    }
}
