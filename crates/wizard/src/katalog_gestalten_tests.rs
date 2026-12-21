use super::*;

fn schule() -> (Regelpaket, Heldenentwurf) {
    let (mut p, h, mut zeit) = schule_mit_lehrangebot();
    p.manifest.schema_version = Schemaversion::V38;
    p.referenzindex
        .professionsvariante
        .get_mut(&zeit.profil)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V38);
    let r = |katalogart, id: &str| RegeldatenKatalogreferenz::Aufgeloest {
        katalogart,
        id: katalog_id(id),
    };
    let formen = ["eins", "zwei", "drei"].map(|name| pruefzauber(&mut p, name));
    let nachteile = ["pflicht-a", "pflicht-b"].map(|name| {
        let id = katalog_id(name);
        let alt = katalog_id("neutrales-merkmal");
        let mut m = p.kataloge.merkmal[&alt].clone();
        m.id = id.clone();
        m.art = Merkmalsart::Nachteil;
        m.auspraegung = Merkmalsdefinitionauspraegung::Punkte;
        m.marker.schlechte_eigenschaft = true;
        m.punktebereich = Some(Punktebereich {
            minimum: 1,
            maximum: 10,
        });
        let mut index = p.referenzindex.merkmal[&alt].clone();
        index.ursprungs_schema_version = Some(Schemaversion::V38);
        p.referenzindex.merkmal.insert(id.clone(), index);
        p.kataloge.merkmal.insert(id, m);
        p.manifest.eintragsanzahlen.merkmal += 1;
        Schulnachteil {
            merkmal: r(Katalogart::Merkmal, name),
            wert: 5,
            bezug: "Prüfbereich".into(),
        }
    });
    let leiterrepraesentation = zweite_repraesentation(&mut p);
    let beruf = p
        .kataloge
        .professionsvariante
        .get_mut(&zeit.profil)
        .unwrap();
    let magie = beruf.magiepaket.as_mut().unwrap();
    magie.hauszauber = vec![ReferenzOderWahlgruppe::Referenz {
        referenz: formen[0].clone(),
    }];
    magie.zauber = formen
        .iter()
        .cloned()
        .zip([6, 3, 2])
        .map(|(referenz, wert)| WertOderWahlgruppe::Wert {
            vergabe: Wertvergabe {
                referenz,
                wert: Wertausdruck::Ganzzahl { wert },
            },
        })
        .collect();
    beruf.historische_ausbildung.as_mut().unwrap().wandelschule = Some(Wandelschule {
        ordnung: None,
        formen,
        nachteile,
        grundzauber: r(Katalogart::Zauber, "neutraler-zauber"),
        tierarten: vec!["Eule".into(), "Luchs".into(), "Otter".into()],
        verbotene_merkmale: vec![],
        erschwerte_merkmale: vec![],
        ausnahmen: vec![],
        ausgeschlossen: vec![],
        besondere_lehre: vec![],
        mu_minimum: 12,
        in_minimum: 12,
        leiterzauber: vec![],
        leiterrepraesentation,
    });
    zeit.wandelschule = Some(Box::new(Wandelschulwahl {
        tierarten: ["Eule".into(), "Luchs".into(), "Otter".into()],
        nachteil: Some(katalog_id("pflicht-a")),
        besatzung: Some(Besatzungshaltung::Abgelehnt),
        rastullahglaeubig: Some(false),
        rur_und_gror_feindlich: Some(false),
        unterricht_beim_leiter: false,
    }));
    let mut auswahl = aktueller_entwurf(&h, &p, WizardPaketbereich::Profession);
    auswahl.eintrag = Some(schluessel(
        Katalogart::Profession,
        &katalog_id("neutrale-profession"),
    ));
    auswahl.varianten = vec![schluessel(Katalogart::Professionsvariante, &zeit.profil)];
    let h = wende_wizardaenderung_an(
        &h,
        &p,
        WizardAenderungDto::Professionszeit {
            auswahl,
            zeit: Some(zeit),
        },
    )
    .unwrap()
    .heldenentwurf;
    let h = wende_wizardaenderung_an(
        &h,
        &p,
        WizardAenderungDto::EigenschaftenUndSozialstatus {
            basiswerte: alle_eigenschaften().map(|e| (e, 12)).into(),
            sozialstatus: 6,
        },
    )
    .unwrap()
    .heldenentwurf;
    (p, h)
}

fn ziel(erwartet: i32, ziel: i32) -> WizardAenderungDto {
    WizardAenderungDto::TiergestaltenSteigern {
        alterswahl: Alterswahl::Frei {
            alter: Fachzahl::neu(20.0).unwrap(),
        },
        ziele: BTreeMap::from([(
            katalog_id("zwei"),
            WizardGestaltzielDto {
                tierart: "Luchs".into(),
                erwartet,
                ziel,
            },
        )]),
    }
}

#[test]
fn tierart_und_bezahlte_stufen_bleiben_zusammen() {
    let (p, h) = schule();
    let angebote = tiergestalten::formular(&h, &p);
    assert_eq!(
        angebote.iter().map(|a| a.start).collect::<Vec<_>>(),
        [6, 3, 2]
    );
    assert_eq!(angebote[1].maximum, Some(15));
    let aendere = |h: &Heldenentwurf, a| wende_wizardaenderung_an(h, &p, a);
    let mit = aendere(&h, ziel(3, 5)).unwrap().heldenentwurf;
    let id = katalog_id("zwei");
    let z = &mit.zauber.as_ref().unwrap()[&id];
    assert_eq!((z.endwert, z.steigerungen.len()), (5, 2));
    let kosten = tiergestalten::formular(&mit, &p)[1].ap;
    let konto = mit.ap_konto.as_ref().unwrap();
    assert!(kosten > 0);
    assert_eq!(konto.startwert - konto.saldo, kosten);
    let f = formular(&mit, &p, WizardPaketbereich::Profession);
    let schule = f.historische_ausbildung.unwrap();
    assert_eq!(schule.gebundene_tierformen, [id]);
    assert!(schule.bezeichnungen.contains_key(&katalog_id("pflicht-a")));
    let mut zeit = schule.zeit.unwrap();
    zeit.wandelschule.as_mut().unwrap().tierarten[1] = "Falke".into();
    let umbenennung = WizardAenderungDto::Professionszeit {
        auswahl: f.aktuelle_auswahl.clone(),
        zeit: Some(zeit),
    };
    assert!(aendere(&mit, umbenennung.clone()).is_err());
    let mut wechsel = f.aktuelle_auswahl;
    wechsel.varianten.clear();
    assert!(aendere(&mit, WizardAenderungDto::Paketauswahl { auswahl: wechsel }).is_err());
    let ohne = aendere(&mit, ziel(5, 3)).unwrap().heldenentwurf;
    assert_eq!(tiergestalten::formular(&ohne, &p)[1].ap, 0);
    let h = aendere(&ohne, umbenennung).unwrap().heldenentwurf;
    assert!(formular(&h, &p, WizardPaketbereich::Profession)
        .freigaben
        .iter()
        .any(|a| a.kontext.pfad.as_str() == "/auswahlen/profession/wandelschule/tierarten/1"));
}

#[test]
fn fremde_stufen_veraltete_und_unzulaessige_ziele_werden_abgewiesen() {
    let (p, h) = schule();
    for a in [ziel(4, 5), ziel(3, 2), ziel(3, 16)] {
        assert!(wende_wizardaenderung_an(&h, &p, a).is_err());
    }
    let mut mit = wende_wizardaenderung_an(&h, &p, ziel(3, 4))
        .unwrap()
        .heldenentwurf;
    mit.zauber
        .as_mut()
        .unwrap()
        .get_mut(&katalog_id("zwei"))
        .unwrap()
        .steigerungen[0]
        .quelle
        .hinweis = None;
    assert!(tiergestalten::formular(&mit, &p)[1].sperrgrund.is_some());
    assert!(wende_wizardaenderung_an(&mit, &p, ziel(4, 3)).is_err());
}
