use super::*;

const BASIS: &str = "paket-sf:kultur:neutrale-kultur:basis-gk";
const ERSATZ: &str = "paket-sf:kulturvariante:neutrale-kulturvariante:ersatz-gk";

fn id(wert: &str) -> KatalogId {
    KatalogId::neu(wert).unwrap()
}

fn ziel() -> Paketsonderfertigkeitsziel {
    Paketsonderfertigkeitsziel {
        katalogart: Katalogart::Kultur,
        ursprung_id: id("neutrale-kultur"),
        vergabe_id: id("basis-gk"),
    }
}

fn ersatz(paket: &Regelpaket, bindung: Sonderfertigkeitsparameterbindung) -> Paketoperation {
    let Paketoperation::SonderfertigkeitVergeben {
        id,
        sonderfertigkeit,
        vergabe,
        quelle,
        ..
    } = parametervergabe(
        paket,
        "ersatz-gk",
        Sonderfertigkeitsvergabeart::Automatisch,
        bindung.clone(),
    )
    else {
        unreachable!()
    };
    Paketoperation::SonderfertigkeitErsetzen {
        ziel: ziel(),
        id,
        sonderfertigkeit,
        vergabe,
        variante: bindung,
        quelle,
    }
}

fn entfernung(paket: &Regelpaket) -> Paketoperation {
    Paketoperation::SonderfertigkeitEntfernen {
        ziel: ziel(),
        quelle: paket
            .kataloge
            .kultur
            .values()
            .next()
            .unwrap()
            .quelle
            .clone(),
    }
}

fn ersetzungspaket(
    bindung: Sonderfertigkeitsparameterbindung,
    vergabe: Sonderfertigkeitsvergabeart,
) -> Regelpaket {
    let mut paket = parameterpaket();
    paket.manifest.schema_version = Schemaversion::V12;
    paket
        .referenzindex
        .kultur
        .values_mut()
        .next()
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V12);
    paket
        .referenzindex
        .kulturvariante
        .get_mut(&id("neutrale-kulturvariante"))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V12);
    let operation = parametervergabe(&paket, "basis-gk", vergabe, bindung);
    paket
        .kataloge
        .kultur
        .values_mut()
        .next()
        .unwrap()
        .modifikationen
        .push(operation);
    let operation = ersatz(&paket, feste_parameterbindung("parameter-b"));
    paket
        .kataloge
        .kulturvariante
        .values_mut()
        .next()
        .unwrap()
        .operationen
        .push(operation);
    paket
}

fn waehle_variante(held: &mut Heldenentwurf, paket: &Regelpaket, gewaehlt: bool) {
    held.auswahlen.as_mut().unwrap().kulturvarianten = if gewaehlt {
        vec![referenz(
            paket,
            Katalogart::Kulturvariante,
            "neutrale-kulturvariante",
        )]
    } else {
        Vec::new()
    };
}

fn parameter(sf: &Sonderfertigkeitszustand) -> Option<&str> {
    sf.variante
        .as_ref()
        .and_then(heldenreferenz_id)
        .map(KatalogId::as_str)
}

fn beleg() -> Sonderfertigkeitslernbeleg {
    Sonderfertigkeitslernbeleg {
        reisebeleg: false,
        monate: 12,
        laengere_unterbrechungen: false,
        anerkannt: false,
        begruendung: "Beleg für die alte Geländeart".into(),
    }
}

#[test]
fn quelllokaler_festersatz_ist_stabil_und_kehrt_ohne_erfundene_verluste_zur_basis_zurueck() {
    let paket = ersetzungspaket(
        feste_parameterbindung("parameter-a"),
        Sonderfertigkeitsvergabeart::Automatisch,
    );
    assert!(pruefe_regeldaten(&paket).is_empty());
    let mut held = vollstaendiger_held(&paket);
    waehle_variante(&mut held, &paket, false);
    let mut basis = werte_heldenentwurf_aus(&held, &paket).unwrap();
    assert_eq!(basis.sonderfertigkeiten.len(), 1);
    assert_eq!(basis.sonderfertigkeiten[0].instanz_id.as_str(), BASIS);
    waehle_variante(&mut basis, &paket, true);
    let ersetzt =
        gleiche_heldenentwurf_nach_aenderung_ab(&basis, &paket, Erstellungsschritt::Kultur)
            .unwrap();
    assert!(ersetzt.verworfene_folgeentscheidungen.is_empty());
    assert_eq!(ersetzt.heldenentwurf.sonderfertigkeiten.len(), 1);
    assert_eq!(
        ersetzt.heldenentwurf.sonderfertigkeiten[0]
            .instanz_id
            .as_str(),
        ERSATZ
    );
    assert_eq!(
        parameter(&ersetzt.heldenentwurf.sonderfertigkeiten[0]),
        Some("parameter-b")
    );
    assert!(!ersetzt
        .heldenentwurf
        .pruefergebnisse
        .iter()
        .any(|p| p.code.as_str() == "SF_VERGABE_VERWAIST"));
    let geladen: Heldenentwurf =
        serde_json::from_slice(&serde_json::to_vec(&ersetzt.heldenentwurf).unwrap()).unwrap();
    assert_eq!(geladen, werte_heldenentwurf_aus(&geladen, &paket).unwrap());
    let mut zurueck = geladen;
    waehle_variante(&mut zurueck, &paket, false);
    let basis =
        gleiche_heldenentwurf_nach_aenderung_ab(&zurueck, &paket, Erstellungsschritt::Kultur)
            .unwrap();
    assert!(basis.verworfene_folgeentscheidungen.is_empty());
    assert_eq!(basis.heldenentwurf.sonderfertigkeiten.len(), 1);
    assert_eq!(
        basis.heldenentwurf.sonderfertigkeiten[0]
            .instanz_id
            .as_str(),
        BASIS
    );
    assert_eq!(
        parameter(&basis.heldenentwurf.sonderfertigkeiten[0]),
        Some("parameter-a")
    );
}

#[test]
fn quelllokaler_ersatz_laesst_fremden_rabatt_und_eigenen_kauf_bestehen() {
    let mut paket = ersetzungspaket(
        feste_parameterbindung("parameter-a"),
        Sonderfertigkeitsvergabeart::Verbilligt,
    );
    let fremd = parametervergabe(
        &paket,
        "basis-gk",
        Sonderfertigkeitsvergabeart::Verbilligt,
        feste_parameterbindung("parameter-a"),
    );
    paket
        .kataloge
        .profession
        .values_mut()
        .next()
        .unwrap()
        .operationen
        .push(fremd);
    let mut held = vollstaendiger_held(&paket);
    waehle_variante(&mut held, &paket, true);
    held.sonderfertigkeiten
        .push(parameterkauf(&paket, "parameter-a"));
    let ergebnis = werte_heldenentwurf_aus(&held, &paket).unwrap();
    assert_eq!(ergebnis.sonderfertigkeiten.len(), 3);
    assert!(!ergebnis
        .sonderfertigkeiten
        .iter()
        .any(|s| s.instanz_id.as_str() == BASIS));
    let kauf = ergebnis
        .sonderfertigkeiten
        .iter()
        .find(|s| s.herkunft == Sonderfertigkeitsherkunft::Gekauft)
        .unwrap();
    assert!(kauf.erworben);
    assert_eq!(parameter(kauf), Some("parameter-a"));
    assert_eq!(kauf.zahlungswaehrung, Zahlungswaehrung::Ap);
    assert_eq!(kauf.effektive_ap_kosten, 40);
    assert_eq!(kauf.rabattquellen.len(), 1);
    assert!(kauf.rabattquellen[0]
        .as_str()
        .contains(":profession:neutrale-profession:basis-gk"));
    assert!(ergebnis
        .sonderfertigkeiten
        .iter()
        .any(|s| s.instanz_id.as_str() == "paket-sf:profession:neutrale-profession:basis-gk"));
}

#[test]
fn optionaler_gelaendeersatz_verlangt_explizite_auswahl_auch_fuer_bisherigen_typ() {
    let mut paket = ersetzungspaket(
        feste_parameterbindung("parameter-a"),
        Sonderfertigkeitsvergabeart::Automatisch,
    );
    let operation = ersatz(
        &paket,
        Sonderfertigkeitsparameterbindung::Auswahl {
            optionen: [id("parameter-a"), id("parameter-b")].into_iter().collect(),
            ausschluss_slots: Vec::new(),
        },
    );
    paket
        .kataloge
        .kulturvariante
        .values_mut()
        .next()
        .unwrap()
        .operationen = vec![operation];
    let mut held = vollstaendiger_held(&paket);
    waehle_variante(&mut held, &paket, true);
    let offen = werte_heldenentwurf_aus(&held, &paket).unwrap();
    assert_eq!(offen.sonderfertigkeiten.len(), 1);
    assert!(offen.sonderfertigkeiten[0].variante.is_none());
    assert!(!offen.sonderfertigkeiten[0].einsetzbar);
    assert!(offen
        .pruefergebnisse
        .iter()
        .any(|p| p.code.as_str() == "SF_VERGABEBINDUNG_UNGUELTIG"));
    for option in ["parameter-a", "parameter-b"] {
        let mut gewaehlt = offen.clone();
        gewaehlt.sonderfertigkeiten[0].variante = Some(parameterreferenz(&paket, option));
        let ergebnis = werte_heldenentwurf_aus(&gewaehlt, &paket).unwrap();
        assert_eq!(parameter(&ergebnis.sonderfertigkeiten[0]), Some(option));
        assert!(!ergebnis
            .pruefergebnisse
            .iter()
            .any(|p| p.code.as_str() == "SF_VERGABEBINDUNG_UNGUELTIG"));
    }
}

#[test]
fn benannte_ausstehende_vergabe_wirkt_nicht_und_kann_quelllokal_entfernt_werden() {
    let mut paket = ersetzungspaket(
        Sonderfertigkeitsparameterbindung::Ausstehend {
            grund: OffenerGrund::NichtFormalisiert,
            detail: "Passende Geländeart ist noch nicht formalisiert.".into(),
        },
        Sonderfertigkeitsvergabeart::Verbilligt,
    );
    let entfernen = entfernung(&paket);
    paket
        .kataloge
        .kulturvariante
        .values_mut()
        .next()
        .unwrap()
        .operationen = vec![entfernen];
    assert!(pruefe_regeldaten(&paket).is_empty());
    let mut held = vollstaendiger_held(&paket);
    for variante in [false, true, false] {
        waehle_variante(&mut held, &paket, variante);
        let ergebnis = werte_heldenentwurf_aus(&held, &paket).unwrap();
        assert!(ergebnis.sonderfertigkeiten.is_empty());
        assert_eq!(
            ergebnis
                .pruefergebnisse
                .iter()
                .any(|p| p.code.as_str() == "SF_VERGABE_AUSPRAEGUNG_UNGEKLAERT"),
            !variante
        );
        assert!(paketsonderfertigkeitswahlen(&held, &paket)
            .unwrap()
            .is_empty());
    }
}

#[test]
fn ersetzte_wahl_und_lernbeleg_bleiben_beim_laden_konflikt_und_im_abgleich_verlustbericht() {
    let mut paket = ersetzungspaket(
        Sonderfertigkeitsparameterbindung::Auswahl {
            optionen: [id("parameter-a"), id("parameter-b")].into_iter().collect(),
            ausschluss_slots: Vec::new(),
        },
        Sonderfertigkeitsvergabeart::Automatisch,
    );
    paket
        .kataloge
        .sonderfertigkeit
        .values_mut()
        .next()
        .unwrap()
        .aufenthalt_monate = Some(12);
    let mut held = vollstaendiger_held(&paket);
    waehle_variante(&mut held, &paket, false);
    let mut basis = werte_heldenentwurf_aus(&held, &paket).unwrap();
    basis.sonderfertigkeiten[0].variante = Some(parameterreferenz(&paket, "parameter-a"));
    basis.sonderfertigkeiten[0].lernbeleg = Some(beleg());
    waehle_variante(&mut basis, &paket, true);
    let geladen = werte_heldenentwurf_aus(&basis, &paket).unwrap();
    assert_eq!(geladen.sonderfertigkeiten.len(), 2);
    assert!(geladen
        .pruefergebnisse
        .iter()
        .any(|p| p.code.as_str() == "SF_VERGABE_VERWAIST"));
    let alt = geladen
        .sonderfertigkeiten
        .iter()
        .find(|s| s.instanz_id.as_str() == BASIS)
        .unwrap();
    assert_eq!(alt.lernbeleg, Some(beleg()));
    assert!(!alt.einsetzbar);
    let abgeglichen =
        gleiche_heldenentwurf_nach_aenderung_ab(&basis, &paket, Erstellungsschritt::Kultur)
            .unwrap();
    assert_eq!(abgeglichen.verworfene_folgeentscheidungen.len(), 2);
    for (art, pfad) in [
        (
            Folgeentscheidungsart::Sonderfertigkeitsvariante,
            "/sonderfertigkeiten/0/variante",
        ),
        (
            Folgeentscheidungsart::Sonderfertigkeitslernbeleg,
            "/sonderfertigkeiten/0/lernbeleg",
        ),
    ] {
        assert!(abgeglichen
            .verworfene_folgeentscheidungen
            .iter()
            .any(|v| v.art == art && v.urspruenglicher_pfad.as_str() == pfad));
    }
    assert_eq!(abgeglichen.heldenentwurf.sonderfertigkeiten.len(), 1);
    assert!(abgeglichen.heldenentwurf.sonderfertigkeiten[0]
        .lernbeleg
        .is_none());
    assert_eq!(
        parameter(&abgeglichen.heldenentwurf.sonderfertigkeiten[0]),
        Some("parameter-b")
    );
}

#[test]
fn aufgehobener_bezahlter_paketslot_bleibt_als_kaufkonflikt_erhalten() {
    let mut paket = ersetzungspaket(
        feste_parameterbindung("parameter-a"),
        Sonderfertigkeitsvergabeart::Verbilligt,
    );
    let entfernen = entfernung(&paket);
    paket
        .kataloge
        .kulturvariante
        .values_mut()
        .next()
        .unwrap()
        .operationen = vec![entfernen];
    let mut held = vollstaendiger_held(&paket);
    waehle_variante(&mut held, &paket, false);
    let mut basis = werte_heldenentwurf_aus(&held, &paket).unwrap();
    basis.sonderfertigkeiten[0].erworben = true;
    basis.sonderfertigkeiten[0].zahlungswaehrung = Zahlungswaehrung::Ap;
    basis.sonderfertigkeiten[0].lernbeleg = Some(beleg());
    waehle_variante(&mut basis, &paket, true);
    let ergebnis =
        gleiche_heldenentwurf_nach_aenderung_ab(&basis, &paket, Erstellungsschritt::Kultur)
            .unwrap();
    assert!(ergebnis.verworfene_folgeentscheidungen.is_empty());
    assert_eq!(ergebnis.heldenentwurf.sonderfertigkeiten.len(), 1);
    let alt = &ergebnis.heldenentwurf.sonderfertigkeiten[0];
    assert_eq!(alt.instanz_id.as_str(), BASIS);
    assert!(alt.erworben);
    assert_eq!(alt.zahlungswaehrung, Zahlungswaehrung::Ap);
    assert_eq!(alt.lernbeleg, Some(beleg()));
    assert!(!alt.einsetzbar);
    assert!(ergebnis
        .heldenentwurf
        .pruefergebnisse
        .iter()
        .any(|p| p.code.as_str() == "SF_VERGABE_AUFGEHOBENER_KAUF"));
    assert_eq!(
        ergebnis.heldenentwurf,
        werte_heldenentwurf_aus(&ergebnis.heldenentwurf, &paket).unwrap()
    );
}

#[test]
fn gleichzeitige_ersetzungen_blockieren_ohne_extra_vergabe_und_ohne_reihenfolgenprioritaet() {
    let mut paket = ersetzungspaket(
        feste_parameterbindung("parameter-a"),
        Sonderfertigkeitsvergabeart::Automatisch,
    );
    let mut zweite = paket
        .kataloge
        .kulturvariante
        .values()
        .next()
        .unwrap()
        .clone();
    zweite.id = id("zweite-variante");
    let index = paket
        .referenzindex
        .kulturvariante
        .values()
        .next()
        .unwrap()
        .clone();
    paket
        .referenzindex
        .kulturvariante
        .insert(zweite.id.clone(), index);
    paket
        .kataloge
        .kulturvariante
        .insert(zweite.id.clone(), zweite);
    paket.manifest.eintragsanzahlen.kulturvariante = 2;
    assert!(pruefe_regeldaten(&paket).is_empty());
    let mut held = vollstaendiger_held(&paket);
    held.auswahlen.as_mut().unwrap().kulturvarianten = vec![
        referenz(
            &paket,
            Katalogart::Kulturvariante,
            "neutrale-kulturvariante",
        ),
        referenz(&paket, Katalogart::Kulturvariante, "zweite-variante"),
    ];
    let erste = werte_heldenentwurf_aus(&held, &paket).unwrap();
    held.auswahlen.as_mut().unwrap().kulturvarianten.reverse();
    let zweite = werte_heldenentwurf_aus(&held, &paket).unwrap();
    assert_eq!(erste.sonderfertigkeiten, zweite.sonderfertigkeiten);
    assert_eq!(erste.sonderfertigkeiten.len(), 1);
    assert_eq!(erste.sonderfertigkeiten[0].instanz_id.as_str(), BASIS);
    assert!(erste
        .pruefergebnisse
        .iter()
        .any(|p| p.code.as_str() == "SF_ERSETZUNG_KONFLIKT"));
}

#[test]
fn zielvertrag_blockiert_fremde_urspruenge_unbekannte_slots_und_alte_quellversionen() {
    for fehler in ["fremd", "slot", "schema", "doppelt"] {
        let mut paket = ersetzungspaket(
            feste_parameterbindung("parameter-a"),
            Sonderfertigkeitsvergabeart::Automatisch,
        );
        match fehler {
            "fremd" | "slot" => {
                let Paketoperation::SonderfertigkeitErsetzen { ziel, .. } = &mut paket
                    .kataloge
                    .kulturvariante
                    .values_mut()
                    .next()
                    .unwrap()
                    .operationen[0]
                else {
                    unreachable!()
                };
                if fehler == "fremd" {
                    ziel.katalogart = Katalogart::Profession;
                    ziel.ursprung_id = id("neutrale-profession");
                } else {
                    ziel.vergabe_id = id("unbekannt");
                }
            }
            "schema" => {
                paket
                    .referenzindex
                    .kulturvariante
                    .values_mut()
                    .next()
                    .unwrap()
                    .ursprungs_schema_version = Some(Schemaversion::V11)
            }
            "doppelt" => {
                let entfernen = entfernung(&paket);
                paket
                    .kataloge
                    .kulturvariante
                    .values_mut()
                    .next()
                    .unwrap()
                    .operationen
                    .push(entfernen);
            }
            _ => unreachable!(),
        }
        assert!(
            pruefe_regeldaten(&paket)
                .iter()
                .any(|p| p.code.as_str().starts_with("SF_ERSETZ")),
            "{fehler}"
        );
    }
}

#[test]
fn verschachtelte_professionsvariante_entfernt_genau_den_geerbten_ersatzslot() {
    let mut paket = parameterpaket();
    paket.manifest.schema_version = Schemaversion::V12;
    let grundvergabe = parametervergabe(
        &paket,
        "berufs-gk",
        Sonderfertigkeitsvergabeart::Automatisch,
        feste_parameterbindung("parameter-a"),
    );
    paket
        .kataloge
        .profession
        .values_mut()
        .next()
        .unwrap()
        .operationen
        .push(grundvergabe);
    let mut erste = paket
        .kataloge
        .professionsvariante
        .values()
        .next()
        .unwrap()
        .clone();
    erste.auswahlstatus = Katalogauswahlstatus::Standard;
    erste.voraussetzungen.clear();
    let mut ersetzung = ersatz(&paket, feste_parameterbindung("parameter-b"));
    let Paketoperation::SonderfertigkeitErsetzen { ziel, .. } = &mut ersetzung else {
        unreachable!()
    };
    *ziel = Paketsonderfertigkeitsziel {
        katalogart: Katalogart::Profession,
        ursprung_id: id("neutrale-profession"),
        vergabe_id: id("berufs-gk"),
    };
    erste.operationen = vec![ersetzung];
    let mut zweite = erste.clone();
    zweite.id = id("vertiefte-professionsvariante");
    zweite.basisreferenz = Some(RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Professionsvariante,
        id: erste.id.clone(),
    });
    zweite.operationen = vec![Paketoperation::SonderfertigkeitEntfernen {
        ziel: Paketsonderfertigkeitsziel {
            katalogart: Katalogart::Professionsvariante,
            ursprung_id: erste.id.clone(),
            vergabe_id: id("ersatz-gk"),
        },
        quelle: zweite.quelle.clone(),
    }];
    let mut index = paket
        .referenzindex
        .professionsvariante
        .values()
        .next()
        .unwrap()
        .clone();
    index.ursprungs_schema_version = Some(Schemaversion::V12);
    for variante in [erste.clone(), zweite.clone()] {
        paket
            .referenzindex
            .professionsvariante
            .insert(variante.id.clone(), index.clone());
        paket
            .kataloge
            .professionsvariante
            .insert(variante.id.clone(), variante);
    }
    paket.manifest.eintragsanzahlen.professionsvariante = 2;
    assert!(pruefe_regeldaten(&paket).is_empty());
    let mut held = vollstaendiger_held(&paket);
    held.auswahlen.as_mut().unwrap().professionsvarianten = vec![
        referenz(&paket, Katalogart::Professionsvariante, zweite.id.as_str()),
        referenz(&paket, Katalogart::Professionsvariante, erste.id.as_str()),
    ];
    let entfernt = werte_heldenentwurf_aus(&held, &paket).unwrap();
    assert!(entfernt.sonderfertigkeiten.is_empty());
    assert!(!entfernt
        .pruefergebnisse
        .iter()
        .any(|p| p.code.as_str().starts_with("SF_ERSETZ")));
    held.auswahlen
        .as_mut()
        .unwrap()
        .professionsvarianten
        .remove(0);
    let zurueck = werte_heldenentwurf_aus(&held, &paket).unwrap();
    assert_eq!(zurueck.sonderfertigkeiten.len(), 1);
    assert_eq!(
        parameter(&zurueck.sonderfertigkeiten[0]),
        Some("parameter-b")
    );
}

#[test]
fn sf_aufloesung_ist_unabhaengig_der_operationenreihenfolge_und_verlangt_aktives_ziel() {
    let paket = ersetzungspaket(
        feste_parameterbindung("parameter-a"),
        Sonderfertigkeitsvergabeart::Automatisch,
    );
    let basis = paket.kataloge.kultur.values().next().unwrap();
    let variante = paket.kataloge.kulturvariante.values().next().unwrap();
    let mut operationen = vec![
        (
            basis.modifikationen[0].clone(),
            basis.id.as_str().to_owned(),
            basis.quelle.clone(),
            Katalogart::Kultur,
        ),
        (
            variante.operationen[0].clone(),
            variante.id.as_str().to_owned(),
            variante.quelle.clone(),
            Katalogart::Kulturvariante,
        ),
    ];
    let held = vollstaendiger_held(&paket);
    let mut erste = Auswertung::neu(held.clone());
    erste.loese_paket_sf_operationen_auf(&operationen, &paket);
    operationen.reverse();
    let mut zweite = Auswertung::neu(held.clone());
    zweite.loese_paket_sf_operationen_auf(&operationen, &paket);
    assert_eq!(
        erste.held.sonderfertigkeiten,
        zweite.held.sonderfertigkeiten
    );
    assert_eq!(erste.held.sonderfertigkeiten.len(), 1);
    assert_eq!(erste.held.sonderfertigkeiten[0].instanz_id.as_str(), ERSATZ);
    let mut inaktiv = Auswertung::neu(held);
    inaktiv.loese_paket_sf_operationen_auf(&operationen[..1], &paket);
    assert!(inaktiv.held.sonderfertigkeiten.is_empty());
    assert!(inaktiv
        .held
        .pruefergebnisse
        .iter()
        .any(|p| p.code.as_str() == "SF_ERSETZUNGSZIEL_NICHT_WIRKSAM"));
}

#[test]
fn quelllokale_entfernung_verwirft_keinen_historisch_widerspruechlichen_festzustand() {
    let paket = ersetzungspaket(
        feste_parameterbindung("parameter-a"),
        Sonderfertigkeitsvergabeart::Automatisch,
    );
    let mut held = vollstaendiger_held(&paket);
    waehle_variante(&mut held, &paket, false);
    let basis = werte_heldenentwurf_aus(&held, &paket).unwrap();
    for art in [Katalogart::Sonderfertigkeit, Katalogart::Ausruestung] {
        let mut alt = basis.clone();
        let mut variante = parameterreferenz(
            &paket,
            if art == Katalogart::Sonderfertigkeit {
                "parameter-b"
            } else {
                "parameter-a"
            },
        );
        if let Katalogreferenz::Aufgeloest { katalogart, .. } = &mut variante {
            *katalogart = art;
        }
        alt.sonderfertigkeiten[0].variante = Some(variante.clone());
        waehle_variante(&mut alt, &paket, true);
        let ergebnis =
            gleiche_heldenentwurf_nach_aenderung_ab(&alt, &paket, Erstellungsschritt::Kultur)
                .unwrap();
        assert!(ergebnis.verworfene_folgeentscheidungen.is_empty());
        let behalten = ergebnis
            .heldenentwurf
            .sonderfertigkeiten
            .iter()
            .find(|s| s.instanz_id.as_str() == BASIS)
            .unwrap();
        assert_eq!(behalten.variante, Some(variante));
        assert!(!behalten.einsetzbar);
        assert!(ergebnis
            .heldenentwurf
            .pruefergebnisse
            .iter()
            .any(|p| p.code.as_str() == "SF_VERGABE_VERWAIST"));
    }
}
