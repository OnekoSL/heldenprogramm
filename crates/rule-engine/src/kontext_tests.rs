use super::*;

fn talentbonus(wert: i32) -> Paketoperation {
    Paketoperation::WertAddieren {
        ziel: Wertziel {
            art: Wertzielart::Talentwert,
            id: Some(KatalogId::neu("neutrales-talent").unwrap()),
            eigenschaft: None,
        },
        wert: Wertausdruck::Ganzzahl { wert },
    }
}

fn kontextpaket(
    art: Katalogart,
    version: Option<Schemaversion>,
    bedingung: Bedingung,
) -> (Regelpaket, Heldenentwurf) {
    let mut paket = paket();
    paket.manifest.schema_version = Schemaversion::V11;
    let mut held = vollstaendiger_held(&paket);
    let regel = BedingteRegel {
        regel: Regelreferenz::Aufgeloest {
            id: RegelId::neu(PROFESSION_REGEL).unwrap(),
        },
        status: Katalogauswahlstatus::Standard,
        wenn: bedingung,
        dann: vec![talentbonus(7)],
        sonst: vec![talentbonus(2)],
        quelle: paket
            .referenzindex
            .profession
            .values()
            .next()
            .unwrap()
            .quelle
            .clone(),
    };
    match art {
        Katalogart::Kultur => {
            let id = KatalogId::neu("neutrale-kultur").unwrap();
            paket
                .referenzindex
                .kultur
                .get_mut(&id)
                .unwrap()
                .ursprungs_schema_version = version;
            paket.kataloge.kultur.get_mut(&id).unwrap().kontextregeln = vec![regel];
        }
        Katalogart::Profession => {
            let id = KatalogId::neu("neutrale-profession").unwrap();
            paket
                .referenzindex
                .profession
                .get_mut(&id)
                .unwrap()
                .ursprungs_schema_version = version;
            paket
                .kataloge
                .profession
                .get_mut(&id)
                .unwrap()
                .kontextregeln = vec![regel];
        }
        Katalogart::Professionsvariante => {
            let basis = KatalogId::neu("neutrale-profession").unwrap();
            let id = KatalogId::neu("neutrale-kontextvariante").unwrap();
            let mut profil = paket.kataloge.profession[&basis].clone();
            profil.id = id.clone();
            profil.anzeig_name = "Neutrale Kontextvariante".into();
            profil.basisreferenz = Some(RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Profession,
                id: basis.clone(),
            });
            profil.paketrolle = Paketrolle::Variante;
            profil.gp_angabe = GpAngabe::Fest { wert: 0 };
            profil.kostenart = Kostenart::Aufschlag;
            profil.operationen.clear();
            profil.wahlgruppen.clear();
            profil.variantenwahlgruppen.clear();
            profil.voraussetzungen.clear();
            profil.kontextregeln = vec![regel];
            let mut index = paket.referenzindex.profession[&basis].clone();
            index.ursprungs_schema_version = version;
            index.anzeig_name = profil.anzeig_name.clone();
            paket
                .referenzindex
                .professionsvariante
                .insert(id.clone(), index);
            paket
                .kataloge
                .professionsvariante
                .insert(id.clone(), profil);
            held.auswahlen.as_mut().unwrap().professionsvarianten = vec![referenz(
                &paket,
                Katalogart::Professionsvariante,
                id.as_str(),
            )];
            paket.manifest.eintragsanzahlen.professionsvariante += 1;
        }
        _ => unreachable!(),
    }
    (paket, held)
}

fn auswahlbedingung(gewaehlt: bool) -> Bedingung {
    Bedingung::Katalogauswahl {
        referenz: RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Profession,
            id: KatalogId::neu("neutrale-profession").unwrap(),
        },
        gewaehlt,
    }
}

fn startwert(held: &Heldenentwurf) -> i32 {
    held.talente
        .as_ref()
        .and_then(|talente| talente.get(&KatalogId::neu("neutrales-talent").unwrap()))
        .and_then(|t| t.startwert_aus_paketen)
        .unwrap_or(0)
}

#[test]
fn kontext_schema11_wertet_auswahl_und_sonstzweig_in_allen_drei_paketarten_aus() {
    for art in [
        Katalogart::Kultur,
        Katalogart::Profession,
        Katalogart::Professionsvariante,
    ] {
        for (gewaehlt, bonus) in [(true, 7), (false, 2)] {
            let (paket, held) =
                kontextpaket(art, Some(Schemaversion::V11), auswahlbedingung(gewaehlt));
            let (alt, _) = kontextpaket(art, Some(Schemaversion::V10), auswahlbedingung(gewaehlt));
            let baseline = werte_heldenentwurf_aus(&held, &alt).unwrap();
            let neu = werte_heldenentwurf_aus(&held, &paket).unwrap();
            assert_eq!(
                startwert(&neu) - startwert(&baseline),
                bonus,
                "{art:?} {gewaehlt}"
            );
            assert!(!neu
                .pruefergebnisse
                .iter()
                .any(|e| e.code.as_str() == "REGEL_AUSSTEHEND"));
        }
    }
}

#[test]
fn kontext_alte_urspruenge_werden_durch_neuen_container_nicht_aktiviert() {
    for art in [
        Katalogart::Kultur,
        Katalogart::Profession,
        Katalogart::Professionsvariante,
    ] {
        let (basis, held) = kontextpaket(art, None, auswahlbedingung(true));
        let baseline = werte_heldenentwurf_aus(&held, &basis).unwrap();
        for version in [None, Some(Schemaversion::V7), Some(Schemaversion::V10)] {
            for gewaehlt in [true, false] {
                let (alt, _) = kontextpaket(art, version, auswahlbedingung(gewaehlt));
                let ergebnis = werte_heldenentwurf_aus(&held, &alt).unwrap();
                assert_eq!(
                    startwert(&ergebnis),
                    startwert(&baseline),
                    "{art:?} {version:?}"
                );
            }
        }
    }
}

#[test]
fn kontext_unbestimmte_bedingung_blockiert_ohne_einen_zweig_zu_erraten() {
    for art in [
        Katalogart::Kultur,
        Katalogart::Profession,
        Katalogart::Professionsvariante,
    ] {
        let quelle = paket()
            .referenzindex
            .profession
            .values()
            .next()
            .unwrap()
            .quelle
            .clone();
        let (neu, held) = kontextpaket(
            art,
            Some(Schemaversion::V11),
            Bedingung::Ausstehend {
                grund: OffenerGrund::NichtFormalisiert,
                detail: "Neutrale offene Kontextbedingung".into(),
                quelle,
            },
        );
        let (alt, _) = kontextpaket(art, None, auswahlbedingung(true));
        let baseline = werte_heldenentwurf_aus(&held, &alt).unwrap();
        let ergebnis = werte_heldenentwurf_aus(&held, &neu).unwrap();
        assert_eq!(startwert(&ergebnis), startwert(&baseline));
        assert!(ergebnis
            .pruefergebnisse
            .iter()
            .any(|e| e.code.as_str() == "REGEL_AUSSTEHEND"
                && e.schweregrad == Pruefschweregrad::Fehler));
        assert!(!matches!(
            ergebnis.status,
            Heldenstatus::Regelkonform | Heldenstatus::Freigegeben
        ));
    }
}

#[test]
fn kontext_nicht_freigegebene_regel_bleibt_blockiert() {
    for offene_referenz in [false, true] {
        let (mut paket, held) = kontextpaket(
            Katalogart::Kultur,
            Some(Schemaversion::V11),
            auswahlbedingung(true),
        );
        let regel = &mut paket
            .kataloge
            .kultur
            .get_mut(&KatalogId::neu("neutrale-kultur").unwrap())
            .unwrap()
            .kontextregeln[0];
        if offene_referenz {
            regel.regel = Regelreferenz::Ausstehend {
                erwartete_id: None,
                grund: AusstehenderRegelgrund::RegelNichtFormalisiert,
                detail: "Neutrale ungeprüfte Regel".into(),
                quelle: Some(regel.quelle.clone()),
            };
        } else {
            regel.status = Katalogauswahlstatus::Optional;
        }
        let ergebnis = werte_heldenentwurf_aus(&held, &paket).unwrap();
        assert!(ergebnis
            .pruefergebnisse
            .iter()
            .any(|e| e.code.as_str() == "KONTEXTREGEL_NICHT_FREIGEGEBEN"));
        let (baseline, _) = kontextpaket(Katalogart::Kultur, None, auswahlbedingung(true));
        assert_eq!(
            startwert(&ergebnis),
            startwert(&werte_heldenentwurf_aus(&held, &baseline).unwrap())
        );
    }
}

#[test]
fn freigegebener_teilpfad_hebt_nur_passenden_metadatenblocker_auf() {
    let (mut paket, mut held) = kontextpaket(
        Katalogart::Professionsvariante,
        Some(Schemaversion::V11),
        auswahlbedingung(true),
    );
    let basis = KatalogId::neu("neutrale-profession").unwrap();
    let erlaubt = KatalogId::neu("neutrale-kontextvariante").unwrap();
    let profil = paket.kataloge.profession.get_mut(&basis).unwrap();
    profil.auswahlstatus = Katalogauswahlstatus::Optional;
    profil.auswahlmetadaten = Some(RkpAuswahlmetadaten {
        kategorie: "Neutrale Basis".into(),
        suchbegriffe: vec![],
        vollstaendig: false,
        waehlbare_teilpfade: BTreeSet::from([erlaubt]),
    });
    let passender_pfad = held
        .auswahlen
        .as_ref()
        .unwrap()
        .professionsvarianten
        .clone();
    let mut fremder_pfad = passender_pfad.clone();
    if let Katalogreferenz::Aufgeloest { id, .. } = &mut fremder_pfad[0] {
        *id = KatalogId::neu("fremder-teilpfad").unwrap();
    }
    for (varianten, ist_erlaubt) in [
        (vec![], false),
        (fremder_pfad, false),
        (passender_pfad, true),
    ] {
        held.auswahlen.as_mut().unwrap().professionsvarianten = varianten;
        let hinweise = rkp_zugangshinweise(&held, &paket, Katalogart::Profession, &basis);
        assert_eq!(
            !hinweise
                .iter()
                .any(|h| h.code == "RKP_DATEN_UNVOLLSTAENDIG"),
            ist_erlaubt
        );
        assert!(hinweise
            .iter()
            .any(|h| h.code == "RKP_NICHT_FREIGESCHALTET"));
    }
}

#[test]
fn paketoperation_addiert_zu_kulturwahlwert_und_bleibt_bei_neuauswertung_stabil() {
    let mut paket = paket();
    let talent = KatalogId::neu("neutrales-talent").unwrap();
    paket
        .kataloge
        .rasse
        .get_mut(&KatalogId::neu("neutrale-rasse").unwrap())
        .unwrap()
        .talentmodifikatoren
        .clear();
    paket
        .kataloge
        .kultur
        .get_mut(&KatalogId::neu("neutrale-kultur").unwrap())
        .unwrap()
        .talentwerte = vec![WertOderWahlgruppe::Wert {
        vergabe: Wertvergabe {
            referenz: RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Fertigkeit,
                id: talent.clone(),
            },
            wert: Wertausdruck::Ganzzahl { wert: 3 },
        },
    }];
    paket
        .kataloge
        .profession
        .get_mut(&KatalogId::neu("neutrale-profession").unwrap())
        .unwrap()
        .operationen = vec![talentbonus(4)];
    let held = vollstaendiger_held(&paket);
    let einmal = werte_heldenentwurf_aus(&held, &paket).unwrap();
    assert_eq!(startwert(&einmal), 7);
    assert_eq!(einmal.talente.as_ref().unwrap()[&talent].endwert, 7);
    let zweimal = werte_heldenentwurf_aus(&einmal, &paket).unwrap();
    assert_eq!(zweimal, einmal);
}
