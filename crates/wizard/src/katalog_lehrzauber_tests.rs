use super::*;

#[path = "katalog_konzil_tests.rs"]
mod konzil;

fn schule() -> (
    Regelpaket,
    Heldenentwurf,
    WizardPaketaenderungDto,
    Ausbildungszeit,
) {
    let (mut p, h, mut zeit) = schule_mit_lehrangebot();
    p.manifest.schema_version = Schemaversion::V41;
    p.referenzindex
        .professionsvariante
        .get_mut(&zeit.profil)
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V41);
    let id = katalog_id("neutrales-merkmal");
    let mut pflicht = p.kataloge.merkmal[&id].clone();
    pflicht.id = katalog_id("pflicht");
    pflicht.art = Merkmalsart::Nachteil;
    let verpflichtungen = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Merkmal,
        id: pflicht.id.clone(),
    };
    p.referenzindex
        .merkmal
        .insert(pflicht.id.clone(), p.referenzindex.merkmal[&id].clone());
    p.kataloge.merkmal.insert(pflicht.id.clone(), pflicht);
    p.manifest.eintragsanzahlen.merkmal += 1;
    p.kataloge
        .merkmal
        .get_mut(&id)
        .unwrap()
        .wirkungen
        .push(Merkmalswirkung::AktivierungslimitZauber { maximum: 3 });
    let normal = pruefzauber(&mut p, "unterricht");
    p.kataloge
        .zauber
        .get_mut(&katalog_id("unterricht"))
        .unwrap()
        .merkmale[0]
        .merkmal = Zaubermerkmalart::Form;
    let beruf = p
        .kataloge
        .professionsvariante
        .get_mut(&zeit.profil)
        .unwrap();
    beruf.operationen.push(Paketoperation::ReferenzHinzufuegen {
        ziel: Sammlungsziel::Nachteile,
        referenz: verpflichtungen.clone(),
    });
    let regel = beruf.historische_ausbildung.as_mut().unwrap();
    regel.ab_bf = regel.schliessung_bf;
    regel.elementarschule = Some(Elementarschule {
        verpflichtungen,
        gegenueber: "Prüfschule".into(),
        weitere_zauber: vec![
            normal,
            RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Zauber,
                id: katalog_id("neutraler-zauber"),
            },
        ],
        selbststudium: vec![Zaubermerkmalart::Hellsicht],
    });
    let mut auswahl = aktueller_entwurf(&h, &p, WizardPaketbereich::Profession);
    auswahl.eintrag = Some(schluessel(
        Katalogart::Profession,
        &katalog_id("neutrale-profession"),
    ));
    auswahl.varianten = vec![schluessel(Katalogart::Professionsvariante, &zeit.profil)];
    zeit.vor_schliessung = Some(false);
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
    (p, h, auswahl, zeit)
}

fn eingabe(auswahl: &WizardPaketaenderungDto, zeit: &Ausbildungszeit) -> WizardAenderungDto {
    WizardAenderungDto::Professionszeit {
        auswahl: auswahl.clone(),
        zeit: Some(zeit.clone()),
    }
}

fn ziel(id: &str, erwartet: i32, ziel: i32) -> WizardAenderungDto {
    WizardAenderungDto::LehrzauberSteigern {
        alterswahl: Alterswahl::Frei {
            alter: Fachzahl::neu(20.0).unwrap(),
        },
        ziele: BTreeMap::from([(katalog_id(id), WizardLehrzielDto { erwartet, ziel })]),
    }
}

fn ausgabe(h: &Heldenentwurf, p: &Regelpaket) -> WizardAusbildungszeitDto {
    formular(h, p, WizardPaketbereich::Profession)
        .historische_ausbildung
        .unwrap()
}

#[test]
fn lehrzauber_rundlauf_mit_selbststudium_und_unabhaengiger_ruecknahme() {
    let (p, h, a, mut zeit) = schule();
    let id = katalog_id("neutraler-zauber");
    let unterricht = katalog_id("unterricht");
    let berufe = |zeit: &Ausbildungszeit| {
        wende_wizardaenderung_an(&h, &p, eingabe(&a, zeit))
            .unwrap()
            .heldenentwurf
    };
    for vor in [Some(true), None] {
        let vorher = berufe(&Ausbildungszeit {
            vor_schliessung: vor,
            ..zeit.clone()
        });
        assert!(ausgabe(&vorher, &p).lehrzauber.is_empty());
    }
    let nachher = berufe(&zeit);
    let f = ausgabe(&nachher, &p);
    assert_eq!(f.lehrzauber.len(), 2);
    let spalte = |id: &KatalogId| {
        let angebot = f.lehrzauber.iter().find(|z| &z.id == id).unwrap();
        (angebot.selbststudium, angebot.spalte, angebot.ap)
    };
    assert_eq!(spalte(&id), (true, Steigerungsspalte::D, 4));
    assert_eq!(spalte(&unterricht), (false, Steigerungsspalte::C, 3));
    zeit.zusatzzauber = vec![id.clone(), unterricht.clone()];
    let aktiv = berufe(&zeit);
    let aendere = |h: &Heldenentwurf, wechsel| {
        wende_wizardaenderung_an(h, &p, wechsel)
            .unwrap()
            .heldenentwurf
    };
    let kosten = |h: &Heldenentwurf| {
        let k = h.ap_konto.as_ref().unwrap();
        k.startwert - k.saldo
    };
    assert_eq!(kosten(&aktiv), 7);
    let mut beide = ziel(id.as_str(), 0, 2);
    let WizardAenderungDto::LehrzauberSteigern { ziele, .. } = &mut beide else {
        unreachable!()
    };
    ziele.insert(
        unterricht.clone(),
        WizardLehrzielDto {
            erwartet: 0,
            ziel: 2,
        },
    );
    let mit = aendere(&aktiv, beide);
    assert_eq!(kosten(&mit), 7 + 10 + 8);
    let form = ausgabe(&mit, &p);
    let stufe = form
        .lehrsteigerungen
        .iter()
        .find(|z| z.zauber == id)
        .unwrap();
    assert_eq!(
        (
            stufe.aktivierung_ap,
            stufe.steigerung_ap,
            stufe.wert,
            stufe.maximum
        ),
        (4, 10, 2, Some(15))
    );
    let datei: Heldenentwurf = serde_json::from_slice(&serde_json::to_vec(&mit).unwrap()).unwrap();
    let erneut = aendere(&datei, eingabe(&a, &zeit));
    assert_eq!(erneut.zauber, mit.zauber);
    assert_eq!(kosten(&erneut), 25);
    let zurueck = aendere(&erneut, ziel(id.as_str(), 2, 0));
    assert_eq!(kosten(&zurueck), 15);
    assert_eq!(zurueck.zauber.as_ref().unwrap()[&id].steigerungen.len(), 1);
    assert_eq!(zurueck.zauber.as_ref().unwrap()[&unterricht].endwert, 2);
    zeit.zusatzzauber.clear();
    let ohne = aendere(&mit, eingabe(&a, &zeit));
    assert_eq!(kosten(&ohne), 0);
    assert!(ohne.zauber.is_none());
    let mut wechsel = a;
    wechsel.varianten.clear();
    let weg = wende_wizardaenderung_an(
        &mit,
        &p,
        WizardAenderungDto::Paketauswahl { auswahl: wechsel },
    )
    .unwrap();
    assert_eq!(kosten(&weg.heldenentwurf), 0);
    assert!(weg.heldenentwurf.zauber.is_none());
    assert_eq!(
        weg.verworfene_folgeentscheidungen
            .iter()
            .filter(|v| v.urspruenglicher_pfad.as_str().starts_with("/zauber/"))
            .count(),
        2
    );
}

#[test]
fn lehrzauber_hauszauber_im_selbststudium_hat_keine_zweite_aktivierung() {
    let (mut p, h, mut a, zeit) = schule();
    let id = katalog_id("hausformel");
    let referenz = pruefzauber(&mut p, id.as_str());
    let magie = p
        .kataloge
        .professionsvariante
        .get_mut(&zeit.profil)
        .unwrap()
        .magiepaket
        .as_mut()
        .unwrap();
    magie.hauszauber = vec![ReferenzOderWahlgruppe::Referenz {
        referenz: referenz.clone(),
    }];
    magie.zauber = vec![WertOderWahlgruppe::Wert {
        vergabe: Wertvergabe {
            referenz,
            wert: Wertausdruck::Ganzzahl { wert: 6 },
        },
    }];
    let start = wende_wizardaenderung_an(&h, &p, eingabe(&a, &zeit))
        .unwrap()
        .heldenentwurf;
    let f = ausgabe(&start, &p);
    assert!(!f.lehrzauber.iter().any(|z| z.id == id));
    let [form] = f.lehrsteigerungen.as_slice() else {
        panic!("Hauszauber fehlt")
    };
    assert!(form.selbststudium && form.hauszauber);
    assert_eq!(
        (form.start, form.wert, form.aktivierung_ap, form.spalte),
        (6, 6, 0, Steigerungsspalte::C)
    );
    assert!(wende_wizardaenderung_an(&start, &p, ziel(id.as_str(), 6, 5)).is_err());
    let mit = wende_wizardaenderung_an(&start, &p, ziel(id.as_str(), 6, 7))
        .unwrap()
        .heldenentwurf;
    let z = &mit.zauber.as_ref().unwrap()[&id];
    assert_eq!(
        (z.endwert, z.steigerungen.len(), z.steigerungen[0].ap_kosten),
        (7, 1, 25)
    );
    let ohne = wende_wizardaenderung_an(&mit, &p, ziel(id.as_str(), 7, 6))
        .unwrap()
        .heldenentwurf;
    assert_eq!(ohne.zauber, start.zauber);
    a.varianten.clear();
    let weg = wende_wizardaenderung_an(&mit, &p, WizardAenderungDto::Paketauswahl { auswahl: a })
        .unwrap();
    assert!(weg.heldenentwurf.zauber.is_none());
    assert!(weg
        .verworfene_folgeentscheidungen
        .iter()
        .any(|v| v.urspruenglicher_pfad.as_str() == "/zauber/hausformel/steigerungen"));
}

#[test]
fn lehrzauber_ueberschreibt_keine_altwerte_begabungen_oder_fremden_stufen() {
    let (p, h, a, mut zeit) = schule();
    let id = katalog_id("neutraler-zauber");
    zeit.zusatzzauber = vec![id.clone()];
    let aktiv = wende_wizardaenderung_an(&h, &p, eingabe(&a, &zeit))
        .unwrap()
        .heldenentwurf;
    for ungueltig in [
        ziel("unterricht", 0, 1),
        ziel(id.as_str(), 1, 2),
        ziel(id.as_str(), 0, -1),
        ziel(id.as_str(), 0, 16),
    ] {
        assert!(wende_wizardaenderung_an(&aktiv, &p, ungueltig).is_err());
    }
    let mit = wende_wizardaenderung_an(&aktiv, &p, ziel(id.as_str(), 0, 1))
        .unwrap()
        .heldenentwurf;
    zeit.zusatzzauber.clear();
    for fall in 0..3 {
        let mut alt = mit.clone();
        let z = alt.zauber.as_mut().unwrap().get_mut(&id).unwrap();
        match fall {
            0 => z.steigerungen[1].quelle.hinweis = None,
            1 => z.begabung_zauber = true,
            _ => alt.ausbildungszeit.as_mut().unwrap().zusatzzauber.clear(),
        };
        let geladen: Heldenentwurf =
            serde_json::from_slice(&serde_json::to_vec(&alt).unwrap()).unwrap();
        assert!(wende_wizardaenderung_an(&geladen, &p, ziel(id.as_str(), 1, 0)).is_err());
        let behalten = wende_wizardaenderung_an(&geladen, &p, eingabe(&a, &zeit))
            .unwrap()
            .heldenentwurf;
        assert_eq!(behalten.zauber.as_ref().unwrap()[&id].endwert, 1);
    }
}
