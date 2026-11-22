use super::*;

const KULTURSLOT: &str = "paket-sf:kultur:neutrale-kultur:kenntnis-a";
const PROFESSIONSSLOT: &str = "paket-sf:profession:neutrale-profession:kenntnis-a";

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
