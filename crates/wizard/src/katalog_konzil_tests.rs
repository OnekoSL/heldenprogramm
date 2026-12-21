use super::*;

fn fall() -> (
    Regelpaket,
    Heldenentwurf,
    WizardPaketaenderungDto,
    Ausbildungszeit,
) {
    let (mut p, h, a, mut zeit) = schule();
    p.manifest.schema_version = Schemaversion::V42;
    p.referenzindex
        .professionsvariante
        .get_mut(&zeit.profil)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V42);
    let druidisch = zweite_repraesentation(&mut p);
    let fremd = katalog_id("neutraler-zauber");
    let zauber = p.kataloge.zauber.get_mut(&fremd).unwrap();
    zauber.repraesentationen.push(druidisch.clone());
    zauber.verbreitung.push(Zauberverbreitung {
        repraesentation: druidisch.clone(),
        ..zauber.verbreitung[0].clone()
    });
    let regel = p
        .kataloge
        .professionsvariante
        .get_mut(&zeit.profil)
        .unwrap()
        .historische_ausbildung
        .as_mut()
        .unwrap();
    let mut alt = regel.elementarschule.take().unwrap();
    regel.schliessung_bf = None;
    regel.ab_bf = None;
    regel.uebliche_kulturen = vec![RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Kulturvariante,
        id: katalog_id("neutrale-kulturvariante"),
    }];
    regel.konzil = Some(Konzilslehre {
        ritualunterricht: None,
        mindestjahre: 3,
        uebliche_jahre: 5,
        prinzipientreue: alt.verpflichtungen,
        prinzipien: "Beispielpflicht".into(),
        hexalogien: vec![],
        druidisch,
        druidische_zauber: vec![alt.weitere_zauber.pop().unwrap()],
        weitere_zauber: alt.weitere_zauber,
        ausgeschlossen: vec![],
        verbotene_merkmale: vec![Zaubermerkmalart::Daemonisch],
        abgeratene_merkmale: vec![Zaubermerkmalart::Form],
    });
    zeit.abschluss_bf = None;
    zeit.spielbeginn_bf = None;
    zeit.vor_schliessung = None;
    (p, h, a, zeit)
}

#[test]
fn hexalogien_sind_freiwillig_und_brauchen_eine_belegte_gruppe() {
    let (mut p, h, a, mut zeit) = fall();
    zeit.hexalogien_anwenden = Some(true);
    assert!(wende_wizardaenderung_an(&h, &p, eingabe(&a, &zeit)).is_err());
    let gruppe =
        ["eins", "zwei", "drei", "vier", "fuenf", "sechs"].map(|name| pruefzauber(&mut p, name));
    p.kataloge
        .professionsvariante
        .get_mut(&zeit.profil)
        .unwrap()
        .historische_ausbildung
        .as_mut()
        .unwrap()
        .konzil
        .as_mut()
        .unwrap()
        .hexalogien
        .push(gruppe.into());
    let anwenden = |h: &Heldenentwurf, zeit: &Ausbildungszeit| {
        wende_wizardaenderung_an(h, &p, eingabe(&a, zeit))
            .unwrap()
            .heldenentwurf
    };
    let aktiv = anwenden(&h, &zeit);
    assert_eq!(ausgabe(&aktiv, &p).zeit.as_ref(), Some(&zeit));
    zeit.hexalogien_anwenden = None;
    zeit.zusaetzliche_lehrjahre = Some(3);
    let ohne = anwenden(&aktiv, &zeit);
    assert_eq!(ausgabe(&ohne, &p).zeit.as_ref(), Some(&zeit));
    let (p, h, a, mut zeit) = schule();
    zeit.hexalogien_anwenden = Some(true);
    assert!(wende_wizardaenderung_an(&h, &p, eingabe(&a, &zeit)).is_err());
}

#[test]
fn konzil_braucht_keinen_stichtag_und_erlaubt_abweichende_lehrjahre() {
    let (p, h, a, mut zeit) = fall();
    let anwenden =
        |h: &Heldenentwurf, wahl| wende_wizardaenderung_an(h, &p, wahl).unwrap().heldenentwurf;
    let h = anwenden(&h, WizardAenderungDto::Paketauswahl { auswahl: a.clone() });
    let schule = ausgabe(&h, &p);
    assert!(schule.zeit.is_none());
    assert_eq!(schule.lehrzauber.len(), 2);
    assert!(schule
        .lehrzauber
        .iter()
        .any(|z| z.id.as_str() == "unterricht" && z.abgeraten));
    assert!(!h
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str().starts_with("AUSBILDUNGSZEIT_")));
    let alter = |h: &Heldenentwurf| h.alter.as_ref().unwrap().endalter.wert();
    let h = anwenden(
        &h,
        WizardAenderungDto::StartApFertigkeitenZauberUndAlter {
            alterswahl: Alterswahl::Frei {
                alter: Fachzahl::neu(20.0).unwrap(),
            },
        },
    );
    assert_eq!(alter(&h), 25.);
    zeit.zusaetzliche_lehrjahre = Some(3);
    let kurz = anwenden(&h, eingabe(&a, &zeit));
    assert_eq!(alter(&kurz), 23.);
    assert_eq!(ausgabe(&kurz, &p).zeit.as_ref(), Some(&zeit));
    let erneut = anwenden(&kurz, eingabe(&a, &zeit));
    assert_eq!(alter(&erneut), 23.);
    zeit.abschluss_bf = Some(1100);
    assert!(wende_wizardaenderung_an(&h, &p, eingabe(&a, &zeit)).is_err());
    zeit.abschluss_bf = None;
    zeit.zusaetzliche_lehrjahre = Some(2);
    let zu_kurz = anwenden(&h, eingabe(&a, &zeit));
    assert!(zu_kurz.pruefergebnisse.iter().any(|e| e
        .pfad
        .as_str()
        .starts_with("/auswahlen/profession/ausbildungszeit")
        && e.schweregrad == Pruefschweregrad::Fehler));
    let weg = anwenden(
        &kurz,
        WizardAenderungDto::Paketauswahl {
            auswahl: WizardPaketaenderungDto {
                varianten: vec![],
                ..a
            },
        },
    );
    assert!(weg.ausbildungszeit.is_none());
    assert_eq!(alter(&weg), 20.);
}

#[test]
fn konzil_aktiviert_druidisch_mit_vorschau_und_fremdgrenze() {
    let (p, h, a, zeit) = fall();
    pruefe_fremdunterricht(p, h, a, zeit);
}

#[test]
fn regulaere_schule_erlaubt_fremde_lehrform_mit_steigerung_und_ruecknahme() {
    use heldenprogramm_rule_data::{Fremdunterricht, RegulaereLehre};
    let (mut p, h, a, zeit) = fall();
    p.manifest.schema_version = Schemaversion::V58;
    p.kataloge
        .profession
        .get_mut(&katalog_id("neutrale-profession"))
        .unwrap()
        .magiepaket = p.kataloge.professionsvariante[&zeit.profil]
        .magiepaket
        .clone();
    p.referenzindex
        .professionsvariante
        .get_mut(&zeit.profil)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V58);
    let regel = p
        .kataloge
        .professionsvariante
        .get_mut(&zeit.profil)
        .unwrap()
        .historische_ausbildung
        .as_mut()
        .unwrap();
    let alt = regel.konzil.take().unwrap();
    regel.uebliche_kulturen = vec![RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Kultur,
        id: katalog_id("neutrale-kultur"),
    }];
    regel.regulaere_lehre = Some(RegulaereLehre {
        kreiswahl: None,
        namenslehre: None,
        lehrlistenbedingung: None,
        gildenwechsel: None,
        erschwerte_zauber: None,
        gastunterricht: None,
        merkmalszusatz: None,
        ausnahmepruefung: None,
        lehrplanerweiterung: None,
        frueherer_unterricht: None,
        fremdsprachenwahl: None,
        vorurteilsgruppen: None,
        verpflichtungswahl: None,
        weltfremd_bereiche: None,
        meisterhandwerk: None,
        fremdunterricht: Some(vec![Fremdunterricht {
            repraesentation: alt.druidisch,
            zauber: alt.druidische_zauber,
            bedingung: None,
        }]),
        selbststudium: Some(alt.weitere_zauber),
        tiergestalt: None,
        lehrfreigabe: None,
        lehrliste: None,
        kodex: None,
        bordunterricht: None,
        aufnahme: None,
        schulkleidung: None,
        tiergestalt_wahlgruppe: None,
        fremdzauber_einzelwahl: None,
        talentwahl: None,
        weitere_zauber: vec![],
        ausgeschlossen: vec![],
        bester_ruf: vec![],
        lernerschwernis: Some(heldenprogramm_rule_data::Lernerschwernis {
            merkmale: vec![Zaubermerkmalart::Form],
            ausnahmen: vec![],
        }),
        verpflichtungen: Some(alt.prinzipientreue),
        gegenueber: Some(alt.prinzipien),
        ritualunterricht: None,
    });
    let start = wende_wizardaenderung_an(
        &h,
        &p,
        WizardAenderungDto::Paketauswahl { auswahl: a.clone() },
    )
    .unwrap()
    .heldenentwurf;
    let angebot = ausgabe(&start, &p)
        .lehrzauber
        .into_iter()
        .find(|z| z.id == katalog_id("unterricht"))
        .unwrap();
    assert!(angebot.selbststudium);
    assert_eq!(angebot.spalte, Steigerungsspalte::D);
    pruefe_fremdunterricht(p, h, a, zeit);
}

fn pruefe_fremdunterricht(
    p: Regelpaket,
    h: Heldenentwurf,
    a: WizardPaketaenderungDto,
    mut zeit: Ausbildungszeit,
) {
    let anwenden =
        |h: &Heldenentwurf, wahl| wende_wizardaenderung_an(h, &p, wahl).unwrap().heldenentwurf;
    let id = katalog_id("neutraler-zauber");
    let start = anwenden(&h, WizardAenderungDto::Paketauswahl { auswahl: a.clone() });
    let angebot = ausgabe(&start, &p)
        .lehrzauber
        .into_iter()
        .find(|z| z.id == id)
        .unwrap();
    zeit.zusatzzauber.push(id.clone());
    let aktiv = anwenden(&start, eingabe(&a, &zeit));
    let kosten = |h: &Heldenentwurf| {
        let k = h.ap_konto.as_ref().unwrap();
        k.startwert - k.saldo
    };
    let form = ausgabe(&aktiv, &p);
    let [z] = form.lehrsteigerungen.as_slice() else {
        panic!("Fremde Formel nicht steigerbar")
    };
    assert!(!z.eigene_repraesentation);
    assert_eq!(z.maximum, Some(12));
    assert_eq!(
        (&z.repraesentation, z.spalte, kosten(&aktiv)),
        (&angebot.repraesentation, angebot.spalte, angebot.ap)
    );
    assert!(wende_wizardaenderung_an(&aktiv, &p, ziel(id.as_str(), 0, 13)).is_err());
    let mit = anwenden(&aktiv, ziel(id.as_str(), 0, 2));
    assert_eq!(mit.zauber.as_ref().unwrap()[&id].endwert, 2);
    assert!(kosten(&mit) > kosten(&aktiv));
    let zurueck = anwenden(&mit, ziel(id.as_str(), 2, 0));
    assert_eq!(kosten(&zurueck), kosten(&aktiv));
    zeit.zusatzzauber.clear();
    let ohne = anwenden(&mit, eingabe(&a, &zeit));
    assert_eq!(kosten(&ohne), 0);
    assert!(ohne.zauber.is_none());
}

#[test]
fn konzil_verrechnet_neuen_paketzauber_statt_doppelter_aktivierung() {
    let (mut p, h, mut a, mut zeit) = fall();
    let id = katalog_id("unterricht");
    let mut kind = p.kataloge.professionsvariante[&zeit.profil].clone();
    kind.id = katalog_id("schwerpunkt");
    kind.basisreferenz = Some(RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Professionsvariante,
        id: zeit.profil.clone(),
    });
    kind.historische_ausbildung = None;
    kind.operationen.clear();
    kind.paketrolle = Paketrolle::Variante;
    kind.magiepaket.as_mut().unwrap().zauber = vec![WertOderWahlgruppe::Wert {
        vergabe: Wertvergabe {
            referenz: RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Zauber,
                id: id.clone(),
            },
            wert: Wertausdruck::Ganzzahl { wert: 4 },
        },
    }];
    let profil = schluessel(Katalogart::Professionsvariante, &kind.id);
    p.referenzindex.professionsvariante.insert(
        kind.id.clone(),
        p.referenzindex.professionsvariante[&zeit.profil].clone(),
    );
    p.kataloge.professionsvariante.insert(kind.id.clone(), kind);
    p.manifest.eintragsanzahlen.professionsvariante += 1;
    zeit.zusatzzauber = vec![id.clone()];
    zeit.zusaetzliche_lehrjahre = Some(4);
    let aktiv = wende_wizardaenderung_an(&h, &p, eingabe(&a, &zeit))
        .unwrap()
        .heldenentwurf;
    let mit = wende_wizardaenderung_an(&aktiv, &p, ziel(id.as_str(), 0, 1))
        .unwrap()
        .heldenentwurf;
    a.varianten.push(profil);
    let wechsel = wende_wizardaenderung_an(&mit, &p, eingabe(&a, &zeit)).unwrap();
    assert!(wechsel
        .verworfene_folgeentscheidungen
        .iter()
        .any(|e| e.urspruenglicher_pfad.as_str() == "/zauber/unterricht"));
    let neu = wechsel.heldenentwurf;
    let stufe = &neu.zauber.as_ref().unwrap()[&id];
    assert_eq!(stufe.endwert, 4);
    assert!(stufe.steigerungen.is_empty());
    assert_eq!(
        neu.ap_konto.as_ref().unwrap().saldo,
        neu.ap_konto.as_ref().unwrap().startwert
    );
    zeit.zusatzzauber.clear();
    assert_eq!(neu.ausbildungszeit.as_ref(), Some(&zeit));
}
