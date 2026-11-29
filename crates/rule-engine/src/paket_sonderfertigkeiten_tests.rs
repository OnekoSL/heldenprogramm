use super::*;

const KULTURSLOT: &str = "paket-sf:kultur:neutrale-kultur:kenntnis-a";
const PROFESSIONSSLOT: &str = "paket-sf:profession:neutrale-profession:kenntnis-a";
const ERSATZQUELLE: &str = "neutrale-sonderfertigkeit";
const ERSATZZIEL: &str = "neutrale-ersatzfertigkeit";

fn ersatzfall() -> (Regelpaket, Heldenentwurf) {
    let mut paket = parameterpaket();
    paket.manifest.schema_version = Schemaversion::V26;
    let quell_id = KatalogId::neu(ERSATZQUELLE).unwrap();
    let ziel_id = KatalogId::neu(ERSATZZIEL).unwrap();
    let definition = paket.kataloge.sonderfertigkeit.get_mut(&quell_id).unwrap();
    definition.varianten.clear();
    definition.kosten.erwerbsstaffel = None;
    definition.kosten.ap_berechnung = Wertausdruck::Ganzzahl { wert: 150 };
    let mut ziel = definition.clone();
    ziel.id = ziel_id.clone();
    ziel.anzeig_name = "Neutrale Ersatzfertigkeit".to_owned();
    definition.ersatzverbilligung_uebertragbar = true;
    definition.ersatzverbilligungsziele = vec![RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Sonderfertigkeit,
        id: ziel_id.clone(),
    }];
    let quellindex = paket
        .referenzindex
        .sonderfertigkeit
        .get_mut(&quell_id)
        .unwrap();
    quellindex.ursprungs_schema_version = Some(Schemaversion::V26);
    let mut zielindex = quellindex.clone();
    zielindex.anzeig_name = ziel.anzeig_name.clone();
    paket
        .kataloge
        .sonderfertigkeit
        .insert(ziel_id.clone(), ziel);
    paket
        .referenzindex
        .sonderfertigkeit
        .insert(ziel_id, zielindex);
    paket.manifest.eintragsanzahlen.sonderfertigkeit += 1;
    let quelle = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Sonderfertigkeit,
        id: quell_id,
    };
    paket
        .kataloge
        .kultur
        .values_mut()
        .next()
        .unwrap()
        .verbilligte_sonderfertigkeiten
        .push(quelle.clone());
    paket
        .kataloge
        .profession
        .values_mut()
        .next()
        .unwrap()
        .operationen
        .push(Paketoperation::ReferenzHinzufuegen {
            ziel: Sammlungsziel::Sonderfertigkeiten,
            referenz: quelle,
        });
    let entwurf = vollstaendiger_held(&paket);
    (paket, entwurf)
}

fn ersatzwahl(paket: &Regelpaket, held: &Heldenentwurf) -> Paketwahl {
    let [angebot] = ersatzverbilligungsangebote(held, paket)
        .unwrap()
        .try_into()
        .unwrap();
    Paketwahl {
        ursprung: angebot.ursprung,
        wahlgruppen_id: angebot.gruppe.id,
        gewaehlt: vec![referenz(paket, Katalogart::Sonderfertigkeit, ERSATZZIEL)],
        punkteverteilung: None,
    }
}

fn hat_ersatzfehler(held: &Heldenentwurf, code: &str) -> bool {
    held.pruefergebnisse.iter().any(|r| r.code.as_str() == code)
}

#[test]
fn ersatzverbilligung_wechselt_genau_eine_kulturquelle_ohne_erwerb() {
    let (paket, mut roh) = ersatzfall();
    let offen = werte_heldenentwurf_aus(&roh, &paket).unwrap();
    assert!(hat_ersatzfehler(&offen, "SF_ERSATZVERBILLIGUNG_AUSSTEHEND"));
    let wahl = ersatzwahl(&paket, &roh);
    assert!(ist_ersatzverbilligungswahl(&wahl));
    roh.auswahlen.as_mut().unwrap().paketwahlen.push(wahl);
    let gewaehlt = werte_heldenentwurf_aus(&roh, &paket).unwrap();
    assert!(!hat_ersatzfehler(
        &gewaehlt,
        "SF_ERSATZVERBILLIGUNG_AUSSTEHEND"
    ));
    assert_eq!(gewaehlt.sonderfertigkeiten.len(), 2);
    let ziel = gewaehlt
        .sonderfertigkeiten
        .iter()
        .find(|sf| heldenreferenz_id(&sf.katalog).is_some_and(|id| id.as_str() == ERSATZZIEL))
        .unwrap();
    assert_eq!(ziel.herkunft, Sonderfertigkeitsherkunft::Kultur);
    assert_eq!(ziel.listenpreis_ap, Some(ListenpreisAp::Fest(150)));
    assert_eq!(
        (ziel.effektive_ap_kosten, ziel.effektive_gp_kosten),
        (75, Some(2))
    );
    assert!(!ziel.erworben);
    assert!(ziel
        .rabattquellen
        .iter()
        .any(|r| { r.as_str() == "ersatzverbilligung:neutrale-kultur:neutrale-sonderfertigkeit" }));
    assert_eq!(gewaehlt.gp_konto, offen.gp_konto);
    assert_eq!(gewaehlt.ap_konto, offen.ap_konto);
    assert_eq!(
        werte_heldenentwurf_aus(&gewaehlt, &paket).unwrap(),
        gewaehlt
    );

    let mut kauf = parameterkauf(&paket, "parameter-a");
    kauf.katalog = referenz(&paket, Katalogart::Sonderfertigkeit, ERSATZZIEL);
    kauf.variante = None;
    let kauf_id = kauf.instanz_id.clone();
    let mut mit_kauf = gewaehlt;
    mit_kauf.sonderfertigkeiten.push(kauf);
    mit_kauf = werte_heldenentwurf_aus(&mit_kauf, &paket).unwrap();
    assert!(mit_kauf
        .sonderfertigkeiten
        .iter()
        .any(|sf| { sf.instanz_id == kauf_id && sf.effektive_ap_kosten == 75 && sf.erworben }));
    mit_kauf.auswahlen.as_mut().unwrap().profession = None;
    let wechsel =
        gleiche_heldenentwurf_nach_aenderung_ab(&mit_kauf, &paket, Erstellungsschritt::Profession)
            .unwrap();
    assert!(wechsel.verworfene_folgeentscheidungen.iter().any(|e| {
        e.schritt == Erstellungsschritt::VorNachteileUndSonderfertigkeiten
            && e.art == Folgeentscheidungsart::Paketwahl
    }));
    assert!(wechsel
        .heldenentwurf
        .auswahlen
        .as_ref()
        .unwrap()
        .paketwahlen
        .is_empty());
    assert!(wechsel
        .heldenentwurf
        .sonderfertigkeiten
        .iter()
        .any(|sf| { sf.instanz_id == kauf_id && sf.effektive_ap_kosten == 150 && sf.erworben }));
    assert!(wechsel.heldenentwurf.sonderfertigkeiten.iter().any(|sf| {
        heldenreferenz_id(&sf.katalog).is_some_and(|id| id.as_str() == ERSATZQUELLE)
            && !sf.erworben
            && sf.effektive_ap_kosten == 75
    }));
}

#[test]
fn ersatzverbilligung_verlangt_eine_zulaessige_einzelentscheidung_und_gleichen_listenpreis() {
    let (mut paket, roh) = ersatzfall();
    let gueltig = ersatzwahl(&paket, &roh);
    let mut falsch = gueltig.clone();
    falsch.gewaehlt = vec![referenz(&paket, Katalogart::Sonderfertigkeit, ERSATZQUELLE)];
    let mut punkte = gueltig.clone();
    punkte.punkteverteilung = Some(Default::default());
    for wahlen in [
        vec![falsch],
        vec![punkte],
        vec![gueltig.clone(), gueltig.clone()],
    ] {
        let mut held = roh.clone();
        held.auswahlen.as_mut().unwrap().paketwahlen = wahlen;
        let ausgewertet = werte_heldenentwurf_aus(&held, &paket).unwrap();
        assert!(hat_ersatzfehler(
            &ausgewertet,
            "SF_ERSATZVERBILLIGUNG_AUSSTEHEND"
        ));
        assert!(hat_ersatzfehler(
            &ausgewertet,
            "SF_ERSATZVERBILLIGUNG_WAHL_UNGUELTIG"
        ));
    }
    let id = KatalogId::neu(ERSATZZIEL).unwrap();
    let mut mit_enthaltenem_ziel = paket.clone();
    mit_enthaltenem_ziel
        .kataloge
        .profession
        .values_mut()
        .next()
        .unwrap()
        .operationen
        .push(Paketoperation::ReferenzHinzufuegen {
            ziel: Sammlungsziel::Sonderfertigkeiten,
            referenz: RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Sonderfertigkeit,
                id: id.clone(),
            },
        });
    assert!(ersatzverbilligungsangebote(&roh, &mit_enthaltenem_ziel)
        .unwrap()
        .is_empty());
    paket
        .kataloge
        .sonderfertigkeit
        .get_mut(&id)
        .unwrap()
        .kosten
        .ap_berechnung = Wertausdruck::Ganzzahl { wert: 100 };
    let mut held = roh.clone();
    held.auswahlen.as_mut().unwrap().paketwahlen.push(gueltig);
    assert!(ersatzverbilligungsangebote(&held, &paket)
        .unwrap()
        .is_empty());
    let ausgewertet = werte_heldenentwurf_aus(&held, &paket).unwrap();
    assert!(hat_ersatzfehler(
        &ausgewertet,
        "SF_ERSATZVERBILLIGUNG_AUSSTEHEND"
    ));
}

#[test]
fn ersatzverbilligungsziele_sind_an_quellversion_und_grundfertigkeit_gebunden() {
    let (mut paket, _) = ersatzfall();
    assert!(pruefe_regeldaten(&paket).is_empty());
    let quell_id = KatalogId::neu(ERSATZQUELLE).unwrap();
    paket
        .referenzindex
        .sonderfertigkeit
        .get_mut(&quell_id)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V25);
    let ungueltig = |paket: &Regelpaket| {
        pruefe_regeldaten(paket)
            .iter()
            .any(|m| m.code.as_str() == "SF_ERSATZVERBILLIGUNGSZIELE_UNGUELTIG")
    };
    assert!(ungueltig(&paket));
    paket
        .referenzindex
        .sonderfertigkeit
        .get_mut(&quell_id)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V26);
    paket
        .kataloge
        .sonderfertigkeit
        .get_mut(&KatalogId::neu(ERSATZZIEL).unwrap())
        .unwrap()
        .freie_auspraegung = Some("Benannter Kontext".to_owned());
    assert!(ungueltig(&paket));
}

#[test]
fn unparametrisierte_automatik_hat_vorrang_vor_rabatt_und_eigenem_kauf() {
    let mut paket = parameterpaket();
    let id = KatalogId::neu("neutrale-sonderfertigkeit").unwrap();
    paket.manifest.schema_version = Schemaversion::V24;
    paket
        .referenzindex
        .sonderfertigkeit
        .get_mut(&id)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V24);
    let definition = paket.kataloge.sonderfertigkeit.get_mut(&id).unwrap();
    definition.varianten.clear();
    definition.voraussetzungen.clear();
    definition.ersatzverbilligung_uebertragbar = true;
    let referenz = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Sonderfertigkeit,
        id: id.clone(),
    };
    let mut held = vollstaendiger_held(&paket);
    let mut kauf = parameterkauf(&parameterpaket(), "parameter-b");
    kauf.variante = None;
    let kauf_id = kauf.instanz_id.clone();
    held.sonderfertigkeiten = vec![kauf];
    let mut auswertung = Auswertung::neu(held);
    auswertung.fuege_verbilligte_sf_hinzu(
        &referenz,
        Sonderfertigkeitsherkunft::Kultur,
        None,
        &paket,
    );
    for _ in 0..2 {
        auswertung.fuege_automatische_sf_hinzu(
            &referenz,
            Sonderfertigkeitsherkunft::Profession,
            &paket,
        );
    }
    auswertung.werte_sonderfertigkeiten_aus(&paket);
    let [kauf, rabatt, automatisch] = &auswertung.held.sonderfertigkeiten[..] else {
        panic!("Kauf, Kulturverbilligung und genau eine automatische Vergabe erwartet");
    };
    assert_eq!(kauf.instanz_id, kauf_id);
    assert!(!kauf.einsetzbar);
    assert_eq!(rabatt.herkunft, Sonderfertigkeitsherkunft::Kultur);
    assert!(!rabatt.erworben);
    assert_eq!(rabatt.listenpreis_ap, None);
    assert!(automatisch.erworben && automatisch.einsetzbar);
    assert_eq!(automatisch.zahlungswaehrung, Zahlungswaehrung::Enthalten);
    assert_eq!(automatisch.effektive_gp_kosten, Some(0));
    assert_eq!(automatisch.effektive_ap_kosten, 0);
    assert!(auswertung
        .held
        .pruefergebnisse
        .iter()
        .any(|r| r.code.as_str() == "SF_DOPPELT" && r.pfad.as_str() == "/sonderfertigkeiten/0"));
    let ersatz = auswertung
        .held
        .pruefergebnisse
        .iter()
        .find(|r| r.code.as_str() == "SF_ERSATZVERBILLIGUNG_AUSSTEHEND")
        .unwrap();
    assert_eq!(ersatz.pfad.as_str(), "/sonderfertigkeiten/1");
    assert_eq!(ersatz.quelle.buchseiten[0].von, 15);
    assert!(auswertung.gp_buchungen.is_empty());
    assert!(auswertung.ap_buchungen.is_empty());
}

fn belegpaket() -> Regelpaket {
    let mut paket = parameterpaket();
    let sf = paket
        .kataloge
        .sonderfertigkeit
        .get_mut(&KatalogId::neu("neutrale-sonderfertigkeit").unwrap())
        .unwrap();
    sf.aufenthalt_monate = Some(12);
    sf.varianten[0].quelle.buchseiten = vec![Seitenbereich::neu(3, 3).unwrap()];
    let auto = parametervergabe(
        &paket,
        "kenntnis-a",
        Sonderfertigkeitsvergabeart::Automatisch,
        feste_parameterbindung("parameter-a"),
    );
    paket
        .kataloge
        .kultur
        .values_mut()
        .next()
        .unwrap()
        .modifikationen
        .push(auto);
    paket
}

fn beleg(monate: u16) -> Sonderfertigkeitslernbeleg {
    Sonderfertigkeitslernbeleg {
        reisebeleg: false,
        monate,
        laengere_unterbrechungen: false,
        anerkannt: false,
        begruendung: String::new(),
    }
}

#[test]
fn berufsprofilwechsel_entfernt_nur_ableitbare_feste_sonderfertigkeiten() {
    let mut paket = parameterpaket();
    let profil_id = "neutrale-professionsvariante";
    let vergabe = parametervergabe(
        &paket,
        "profilkenntnis",
        Sonderfertigkeitsvergabeart::Automatisch,
        feste_parameterbindung("parameter-a"),
    );
    paket
        .kataloge
        .professionsvariante
        .get_mut(&KatalogId::neu(profil_id).unwrap())
        .unwrap()
        .operationen
        .push(vergabe);
    let mut entwurf = vollstaendiger_held(&paket);
    entwurf.auswahlen.as_mut().unwrap().professionsvarianten =
        vec![referenz(&paket, Katalogart::Professionsvariante, profil_id)];
    let kauf = parameterkauf(&paket, "parameter-b");
    let kauf_id = kauf.instanz_id.clone();
    entwurf.sonderfertigkeiten.push(kauf);
    let mut held = werte_heldenentwurf_aus(&entwurf, &paket).unwrap();
    let slot = "paket-sf:professionsvariante:neutrale-professionsvariante:profilkenntnis";
    assert!(held
        .sonderfertigkeiten
        .iter()
        .any(|sf| sf.instanz_id.as_str() == slot && sf.erworben));

    held.auswahlen
        .as_mut()
        .unwrap()
        .professionsvarianten
        .clear();
    let abgeglichen =
        gleiche_heldenentwurf_nach_aenderung_ab(&held, &paket, Erstellungsschritt::Profession)
            .unwrap()
            .heldenentwurf;
    assert!(!abgeglichen
        .sonderfertigkeiten
        .iter()
        .any(|sf| sf.instanz_id.as_str() == slot));
    assert!(abgeglichen
        .sonderfertigkeiten
        .iter()
        .any(|sf| sf.instanz_id == kauf_id && sf.erworben));
    assert!(!abgeglichen
        .pruefergebnisse
        .iter()
        .any(|p| p.code.as_str() == "SF_VERGABE_VERWAIST"));

    let lernbeleg = beleg(12);
    held.sonderfertigkeiten
        .iter_mut()
        .find(|sf| sf.instanz_id.as_str() == slot)
        .unwrap()
        .lernbeleg = Some(lernbeleg.clone());
    let abgeglichen = werte_heldenentwurf_aus(&held, &paket).unwrap();
    let alte_eingabe = abgeglichen
        .sonderfertigkeiten
        .iter()
        .find(|sf| sf.instanz_id.as_str() == slot)
        .unwrap();
    assert_eq!(alte_eingabe.lernbeleg, Some(lernbeleg));
    assert!(!alte_eingabe.einsetzbar);
    assert!(abgeglichen
        .pruefergebnisse
        .iter()
        .any(|p| p.code.as_str() == "SF_VERGABE_VERWAIST"));
}

#[test]
fn paketformular_bietet_feste_belegpflichtige_vergabe_mit_kanonischer_option_und_scope_an() {
    let mut paket = belegpaket();
    let rabattangebot = parametervergabe(
        &paket,
        "kenntnis-a",
        Sonderfertigkeitsvergabeart::Verbilligt,
        feste_parameterbindung("parameter-a"),
    );
    let auswahl = parametervergabe(
        &paket,
        "freie-kenntnis",
        Sonderfertigkeitsvergabeart::Automatisch,
        Sonderfertigkeitsparameterbindung::Auswahl {
            optionen: ["parameter-a", "parameter-b"]
                .into_iter()
                .map(|id| KatalogId::neu(id).unwrap())
                .collect(),
            ausschluss_slots: Vec::new(),
        },
    );
    paket
        .kataloge
        .profession
        .values_mut()
        .next()
        .unwrap()
        .operationen
        .extend([rabattangebot, auswahl]);
    let mut held = vollstaendiger_held(&paket);
    held.sonderfertigkeiten
        .push(parameterkauf(&paket, "parameter-b"));
    let vorher = held.clone();
    let angebote = paketsonderfertigkeitswahlen(&held, &paket).unwrap();
    assert_eq!(
        held, vorher,
        "Die Formularprojektion verändert keine Eingaben."
    );
    assert_eq!(angebote.len(), 3);
    for (slot, herkunft, vergabe, erworben) in [
        (
            KULTURSLOT,
            Sonderfertigkeitsherkunft::Kultur,
            Sonderfertigkeitsvergabeart::Automatisch,
            true,
        ),
        (
            PROFESSIONSSLOT,
            Sonderfertigkeitsherkunft::Profession,
            Sonderfertigkeitsvergabeart::Verbilligt,
            false,
        ),
    ] {
        let angebot = angebote
            .iter()
            .find(|a| a.zustand.instanz_id.as_str() == slot)
            .unwrap();
        assert!(angebot.bindung_fest);
        assert_eq!(angebot.zustand.herkunft, herkunft);
        assert_eq!(angebot.vergabe, vergabe);
        assert_eq!(angebot.zustand.erworben, erworben);
        assert_eq!(
            angebot.optionen,
            vec![KatalogId::neu("parameter-a").unwrap()]
        );
        let Some(Katalogreferenz::Aufgeloest { id, quelle, .. }) = &angebot.zustand.variante else {
            panic!("Feste Variante und Quellenbeleg müssen vorhanden sein.");
        };
        assert_eq!(id.as_str(), "parameter-a");
        assert_eq!(quelle.buchseiten, vec![Seitenbereich::neu(3, 3).unwrap()]);
        assert!(angebot.zustand.lernbeleg.is_none());
    }
    let auswahl = angebote.iter().find(|a| !a.bindung_fest).unwrap();
    assert_eq!(auswahl.vergabe, Sonderfertigkeitsvergabeart::Automatisch);
    assert_eq!(auswahl.optionen.len(), 2);
    assert!(auswahl.zustand.variante.is_none());
    assert!(angebote
        .iter()
        .all(|a| a.zustand.herkunft != Sonderfertigkeitsherkunft::Gekauft));

    paket
        .kataloge
        .sonderfertigkeit
        .values_mut()
        .next()
        .unwrap()
        .aufenthalt_monate = None;
    let ohne_belegpflicht = paketsonderfertigkeitswahlen(&held, &paket).unwrap();
    assert_eq!(ohne_belegpflicht.len(), 1);
    assert!(!ohne_belegpflicht[0].bindung_fest);
    assert_eq!(ohne_belegpflicht[0].optionen, auswahl.optionen);
}

#[test]
fn feste_automatische_vergabe_prueft_aufenthalt_und_behaelt_belege_im_roundtrip() {
    let paket = belegpaket();
    let basis = werte_heldenentwurf_aus(&vollstaendiger_held(&paket), &paket).unwrap();
    let mut unterbrochen = beleg(12);
    unterbrochen.laengere_unterbrechungen = true;
    let mut anerkannt = unterbrochen.clone();
    anerkannt.anerkannt = true;
    let mut begruendet = anerkannt.clone();
    begruendet.begruendung = "Ausdrücklich anerkannter Aufenthalt".into();
    for (beleg, gueltig) in [
        (None, false),
        (Some(beleg(11)), false),
        (Some(beleg(12)), true),
        (Some(unterbrochen), false),
        (Some(anerkannt), false),
        (Some(begruendet), true),
    ] {
        let mut held = basis.clone();
        held.sonderfertigkeiten
            .iter_mut()
            .find(|sf| sf.instanz_id.as_str() == KULTURSLOT)
            .unwrap()
            .lernbeleg = beleg.clone();
        let ergebnis = werte_heldenentwurf_aus(&held, &paket).unwrap();
        let sf = ergebnis
            .sonderfertigkeiten
            .iter()
            .find(|sf| sf.instanz_id.as_str() == KULTURSLOT)
            .unwrap();
        assert_eq!(sf.einsetzbar, gueltig, "{beleg:?}");
        assert_eq!(sf.lernbeleg, beleg);
        assert_eq!(
            ergebnis
                .pruefergebnisse
                .iter()
                .any(|p| p.code.as_str() == "SF_AUFENTHALT_NICHT_BELEGT"),
            !gueltig,
            "{beleg:?}"
        );
        let geladen: Heldenentwurf =
            serde_json::from_slice(&serde_json::to_vec(&ergebnis).unwrap()).unwrap();
        assert_eq!(ergebnis, werte_heldenentwurf_aus(&geladen, &paket).unwrap());
        let angebote = paketsonderfertigkeitswahlen(&geladen, &paket).unwrap();
        assert!(angebote[0].bindung_fest);
        assert_eq!(angebote[0].zustand.lernbeleg, beleg);
    }
}

#[test]
fn feste_formularbindung_bewahrt_widerspruechliche_altvariante_und_ihren_beleg() {
    let paket = belegpaket();
    let mut held = werte_heldenentwurf_aus(&vollstaendiger_held(&paket), &paket).unwrap();
    let mut altvariante = parameterreferenz(&paket, "parameter-b");
    if let Katalogreferenz::Aufgeloest { anzeig_name, .. } = &mut altvariante {
        *anzeig_name = "parameter-b".into();
    }
    held.sonderfertigkeiten[0].variante = Some(altvariante.clone());
    held.sonderfertigkeiten[0].lernbeleg = Some(beleg(12));
    let angebot = paketsonderfertigkeitswahlen(&held, &paket)
        .unwrap()
        .pop()
        .unwrap();
    assert!(angebot.bindung_fest);
    assert_eq!(
        angebot.optionen,
        vec![KatalogId::neu("parameter-a").unwrap()]
    );
    assert_eq!(angebot.zustand.variante, Some(altvariante.clone()));
    assert_eq!(angebot.zustand.lernbeleg, Some(beleg(12)));
    assert!(!angebot.zustand.einsetzbar);
    let ergebnis = werte_heldenentwurf_aus(&held, &paket).unwrap();
    assert_eq!(ergebnis.sonderfertigkeiten[0].variante, Some(altvariante));
    assert!(ergebnis
        .pruefergebnisse
        .iter()
        .any(|p| p.code.as_str() == "SF_VERGABEBINDUNG_UNGUELTIG"));
    assert_eq!(
        ergebnis,
        werte_heldenentwurf_aus(&ergebnis, &paket).unwrap()
    );
}
