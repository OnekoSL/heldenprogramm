mod common;
use common::*;
use heldenprogramm_contracts::*;
use heldenprogramm_hero_document::projiziere_heldendokument;

fn projiziere(h: Heldenentwurf, p: &Regelpaket) -> HeldendokumentDto {
    let datei = Heldendatei::neu(h, &p.manifest).unwrap();
    let vorher = serde_json::to_vec(&datei).unwrap();
    let a = projiziere_heldendokument(&datei, p, &DruckoptionenDto::default()).unwrap();
    let b = projiziere_heldendokument(&datei, p, &DruckoptionenDto::default()).unwrap();
    assert_eq!(
        serde_json::to_vec(&a).unwrap(),
        serde_json::to_vec(&b).unwrap()
    );
    assert_eq!(vorher, serde_json::to_vec(&datei).unwrap());
    assert_eq!(
        serde_json::from_slice::<HeldendokumentDto>(&serde_json::to_vec(&a).unwrap()).unwrap(),
        a
    );
    a
}
fn bekannt<T: std::fmt::Debug>(w: &DruckwertDto<T>) -> &T {
    match w {
        DruckwertDto::Bekannt { wert } => wert,
        _ => panic!("Erwartet bekannt: {w:?}"),
    }
}
fn grund<'a>(d: &'a HeldendokumentDto, id: &str) -> &'a DruckwertezeileDto {
    d.stammdaten.ressourcen.iter().find(|r| r.id == id).unwrap()
}

#[test]
fn neutrale_projektion_ist_rein_reproduzierbar_und_rechnet_altwerte_neu() {
    let p = paket();
    let h = vollstaendiger_held(&p);
    let d = projiziere(h, &p);
    assert_eq!(bekannt(&grund(&d, "basis.le").endwert.wert).wert(), 20.0);
    assert_eq!(
        bekannt(
            &d.stammdaten
                .zahlen
                .iter()
                .find(|f| f.id == "erstellungs-ap.start")
                .unwrap()
                .wert
        )
        .wert(),
        500.0
    );
    assert!(d.optionen.ausgabedatum.is_none());
    assert!(d.hintergrund.is_empty());
    assert!(d
        .luecken
        .iter()
        .any(|l| l.feld_id == "ap.gesamt" && l.folgeaufgabe == "DOC-005"));
}

#[test]
fn neuer_entwurf_und_vergiftete_zwischenwerte_erzeugen_keine_zahlen() {
    let p = paket();
    let d = projiziere(
        Heldenentwurf::neu(p.manifest.regelversion.clone(), profil()),
        &p,
    );
    assert!(d.entwurf);
    assert!(matches!(
        grund(&d, "basis.le").endwert.wert,
        DruckwertDto::Unbekannt { .. }
    ));
    let mut h = vollstaendiger_held(&p);
    h.eigenschaften = None;
    h.abgeleitete_werte.as_mut().unwrap().lebensenergie.endwert = Fachzahl::neu(98765.0).unwrap();
    let d = projiziere(h, &p);
    assert!(matches!(
        grund(&d, "basis.le").endwert.wert,
        DruckwertDto::Unbekannt { .. }
    ));
    assert!(!serde_json::to_string(&d).unwrap().contains("98765"));
    assert!(matches!(
        d.stammdaten
            .zahlen
            .iter()
            .find(|f| f.id == "erstellungs-ap.start")
            .unwrap()
            .wert,
        DruckwertDto::Unbekannt { .. }
    ));
}

#[test]
fn nicht_anwendbare_ressourcen_sind_keine_null_und_keine_unbekannten() {
    let p = paket();
    let mut h = vollstaendiger_held(&p);
    h.abgeleitete_werte.as_mut().unwrap().karmaenergie =
        Some(h.abgeleitete_werte.as_ref().unwrap().lebensenergie.clone());
    let d = projiziere(h, &p);
    assert!(matches!(
        grund(&d, "basis.ae").endwert.wert,
        DruckwertDto::NichtAnwendbar { .. }
    ));
    assert!(matches!(
        grund(&d, "basis.ke").endwert.wert,
        DruckwertDto::NichtAnwendbar { .. }
    ));
}

#[test]
fn alle_fuenf_paketabweichungen_blockieren_ohne_mutation() {
    let p = paket();
    let basis = Heldendatei::neu(vollstaendiger_held(&p), &p.manifest).unwrap();
    for (n, erwartet) in [
        Regelpaketfeld::FormatVersion,
        Regelpaketfeld::Regelversion,
        Regelpaketfeld::PaketVersion,
        Regelpaketfeld::SchemaVersion,
        Regelpaketfeld::Pruefsumme,
    ]
    .into_iter()
    .enumerate()
    {
        let mut d = basis.clone();
        if let Heldendateiinhalt::Heldenentwurf { regelpaket: r, .. } = &mut d.inhalt {
            match n {
                0 => r.format_version += 1,
                1 => r.regelversion = Regelversion::neu("anders").unwrap(),
                2 => r.paket_version = Regelpaketversion::neu("anders").unwrap(),
                3 => r.schema_version += 1,
                _ => r.pruefsumme.wert = Sha256Pruefsumme::neu("f".repeat(64)).unwrap(),
            }
        }
        let vorher = d.clone();
        assert_eq!(
            projiziere_heldendokument(&d, &p, &DruckoptionenDto::default()),
            Err(DruckprojektionsfehlerDto::Paketabweichung {
                felder: vec![erwartet]
            })
        );
        assert_eq!(d, vorher);
    }
}

#[test]
fn paketinkonsistenz_ist_fatal_regelverstoss_bleibt_entwurf() {
    let mut p = paket();
    let mut h = vollstaendiger_held(&p);
    h.alter.as_mut().unwrap().wahl = Alterswahl::Frei {
        alter: Fachzahl::neu(1.0).unwrap(),
    };
    let d = projiziere(h.clone(), &p);
    assert!(d.entwurf);
    assert!(!d.hinweise.is_empty());
    assert!(matches!(
        d.stammdaten
            .zahlen
            .iter()
            .find(|f| f.id == "identitaet.alter")
            .unwrap()
            .wert,
        DruckwertDto::Vorlaeufig { .. }
    ));
    p.manifest.eintragsanzahlen.rasse += 1;
    let datei = Heldendatei::neu(h, &p.manifest).unwrap();
    assert!(matches!(
        projiziere_heldendokument(&datei, &p, &DruckoptionenDto::default()),
        Err(DruckprojektionsfehlerDto::AuswertungFehlgeschlagen { .. })
    ));
}

#[test]
fn hintergrund_ist_explizit_und_freitext_bleibt_unveraendert() {
    let p = paket();
    let mut h = vollstaendiger_held(&p);
    let lang = "ÄÖÜ ß <>& # kein Typst-Code\n".repeat(2000);
    h.biografie.as_mut().unwrap().hintergrund = Some(lang.clone());
    let datei = Heldendatei::neu(h, &p.manifest).unwrap();
    assert!(
        projiziere_heldendokument(&datei, &p, &DruckoptionenDto::default())
            .unwrap()
            .hintergrund
            .is_empty()
    );
    let optionen = DruckoptionenDto {
        hintergrund: true,
        ausgabedatum: Some("2026-10-20".into()),
    };
    let d = projiziere_heldendokument(&datei, &p, &optionen).unwrap();
    assert_eq!(d.hintergrund.len(), 1);
    assert_eq!(bekannt(&d.hintergrund[0].wert), &lang);
    assert_eq!(d.optionen, optionen);
}

#[test]
fn basistalent_null_wird_ergaenzt_ohne_inaktive_spezialtalente_zu_erwerben() {
    let mut p = paket();
    let template = p
        .kataloge
        .fertigkeit
        .values()
        .find(|f| matches!(f, Fertigkeitseintrag::Talent { .. }))
        .unwrap()
        .clone();
    for (id, basis) in [("basis-null", true), ("spezial-inaktiv", false)] {
        let mut d = template.clone();
        if let Fertigkeitseintrag::Talent {
            id: i,
            anzeig_name,
            aktivierung,
            ..
        } = &mut d
        {
            *i = KatalogId::neu(id).unwrap();
            *anzeig_name = id.into();
            *aktivierung = if basis {
                Talentaktivierung::Basis
            } else {
                Talentaktivierung::Spezial
            };
        }
        p.referenzindex.fertigkeit.insert(
            d.id().clone(),
            Katalogindexeintrag {
                ursprungs_schema_version: None,
                anzeig_name: id.into(),
                katalogversion: p
                    .referenzindex
                    .fertigkeit
                    .values()
                    .next()
                    .unwrap()
                    .katalogversion
                    .clone(),
                quelle: d.quelle().clone(),
            },
        );
        p.kataloge.fertigkeit.insert(d.id().clone(), d);
        p.manifest.eintragsanzahlen.fertigkeit += 1;
    }
    let h = vollstaendiger_held(&p);
    let d = projiziere(h, &p);
    assert_eq!(
        *bekannt(
            &d.talente
                .iter()
                .find(|t| t.id == "fertigkeit:basis-null")
                .unwrap()
                .wert
                .wert
        ),
        0
    );
    assert!(!d.talente.iter().any(|t| t.id.contains("spezial-inaktiv")));
    let d = projiziere(
        Heldenentwurf::neu(p.manifest.regelversion.clone(), profil()),
        &p,
    );
    assert!(matches!(
        d.talente
            .iter()
            .find(|t| t.id == "fertigkeit:basis-null")
            .unwrap()
            .wert
            .wert,
        DruckwertDto::Unbekannt { .. }
    ));
}

#[test]
fn kampfmodi_und_fehlende_verteilung_bleiben_unterscheidbar() {
    for modus in [
        Kampfmodus::Nahkampf,
        Kampfmodus::Fernkampf,
        Kampfmodus::ReineAttacke,
    ] {
        let mut p = paket();
        let id = KatalogId::neu("neutrales-talent").unwrap();
        let Fertigkeitseintrag::Talent {
            gruppe,
            probe,
            aktivierung,
            ..
        } = p.kataloge.fertigkeit.get_mut(&id).unwrap()
        else {
            panic!("Talentfixture")
        };
        *gruppe = Talentgruppe::Kampf;
        *aktivierung = Talentaktivierung::Basis;
        *probe = Talentprobe::Kampftechnik {
            kampfart: match modus {
                Kampfmodus::Nahkampf => Kampftalentart::BewaffneterNahkampf,
                Kampfmodus::Fernkampf => Kampftalentart::Fernkampf,
                Kampfmodus::ReineAttacke => Kampftalentart::ReineAttacketechnik,
            },
        };
        p.kataloge
            .profession
            .get_mut(&KatalogId::neu("neutrale-profession").unwrap())
            .unwrap()
            .operationen
            .push(Paketoperation::WertAddieren {
                ziel: Wertziel {
                    art: Wertzielart::Talentwert,
                    id: Some(id),
                    eigenschaft: None,
                },
                wert: Wertausdruck::Ganzzahl { wert: 3 },
            });
        let mut h = vollstaendiger_held(&p);
        h.kampfwerte = Some(vec![Kampfwert {
            talent: referenz(&p, Katalogart::Fertigkeit, "neutrales-talent"),
            modus,
            talentwert: 999,
            at_anteil: None,
            pa_anteil: None,
            attacke: Some(999),
            parade: Some(999),
            fernkampf: Some(999),
        }]);
        let d = projiziere(h, &p);
        let k = &d.kampf[0];
        assert_eq!(k.modus, modus);
        if modus == Kampfmodus::Nahkampf {
            assert!(matches!(
                k.talentwert.wert,
                DruckwertDto::Vorlaeufig { wert: 3, .. }
            ));
        } else {
            assert_eq!(*bekannt(&k.talentwert.wert), 3);
        }
        match modus {
            Kampfmodus::Nahkampf => {
                assert!(matches!(k.attacke.wert, DruckwertDto::Unbekannt { .. }))
            }
            Kampfmodus::Fernkampf => {
                assert!(matches!(k.parade.wert, DruckwertDto::NichtAnwendbar { .. }))
            }
            Kampfmodus::ReineAttacke => assert!(matches!(
                k.fernkampf.wert,
                DruckwertDto::NichtAnwendbar { .. }
            )),
        }
        assert!(!serde_json::to_string(k).unwrap().contains("999"));
    }
}

#[test]
fn typisierte_zustaende_verhindern_verdeckte_nullwerte() {
    assert!(serde_json::from_value::<DruckwertDto<i32>>(
        serde_json::json!({"status":"unbekannt","grund":"fehlt","wert":0})
    )
    .is_err());
    assert!(
        serde_json::from_value::<DruckwertDto<i32>>(serde_json::json!({"status":"bekannt"}))
            .is_err()
    );
}

#[test]
fn kampftalent_aus_weiteren_fertigkeiten_erhaelt_echten_fernkampfwert() {
    let mut p = paket();
    let id = KatalogId::neu("neutrales-talent").unwrap();
    let definition = p.kataloge.fertigkeit.get_mut(&id).unwrap();
    let Fertigkeitseintrag::Talent {
        gruppe,
        probe,
        aktivierung,
        ..
    } = definition
    else {
        panic!("Talentfixture")
    };
    *gruppe = Talentgruppe::Kampf;
    *aktivierung = Talentaktivierung::Basis;
    *probe = Talentprobe::Kampftechnik {
        kampfart: Kampftalentart::Fernkampf,
    };
    let mut h = vollstaendiger_held(&p);
    h.talente.as_mut().unwrap().remove(&id);
    h.weitere_fertigkeiten.push(Fertigkeitszustand {
        katalog: referenz(&p, Katalogart::Fertigkeit, "neutrales-talent"),
        art: Fertigkeitsart::Talent,
        basis_talent: true,
        aktiviert: true,
        startwert_aus_paketen: None,
        steigerungen: vec![],
        endwert: 999,
        steigerungsspalte: Steigerungsspalte::B,
        eigenschaftsprobe: vec![],
        begabung: false,
    });
    h.kampfwerte = Some(vec![]);
    let dokument = projiziere(h, &p);
    let kampf = &dokument.kampf[0];
    assert_eq!(*bekannt(&kampf.talentwert.wert), 0);
    assert_eq!(*bekannt(&kampf.fernkampf.wert), 8);
    assert!(matches!(
        kampf.attacke.wert,
        DruckwertDto::NichtAnwendbar { .. }
    ));
}

#[test]
fn doc002_gaben_und_aktivierte_spezialtalente() {
    let mut p = paket();
    let q = p
        .kataloge
        .fertigkeit
        .values()
        .next()
        .unwrap()
        .quelle()
        .clone();
    let id = KatalogId::neu("neutrale-gabe").unwrap();
    p.kataloge.fertigkeit.insert(
        id.clone(),
        Fertigkeitseintrag::Gabe {
            id: id.clone(),
            anzeig_name: "Neutrale Gabe".into(),
            steigerungsspalte: Steigerungsspalte::F,
            eigenschaftsprobe: vec![
                RegelEigenschaft::Mu,
                RegelEigenschaft::In,
                RegelEigenschaft::Ch,
            ],
            basis_talent: false,
            quelle: q.clone(),
        },
    );
    p.referenzindex.fertigkeit.insert(
        id.clone(),
        Katalogindexeintrag {
            ursprungs_schema_version: None,
            anzeig_name: "Neutrale Gabe".into(),
            katalogversion: p
                .referenzindex
                .fertigkeit
                .values()
                .next()
                .unwrap()
                .katalogversion
                .clone(),
            quelle: q,
        },
    );
    p.manifest.eintragsanzahlen.fertigkeit += 1;
    let mut h = vollstaendiger_held(&p);
    h.talente.as_mut().unwrap().insert(
        id,
        Fertigkeitszustand {
            katalog: referenz(&p, Katalogart::Fertigkeit, "neutrale-gabe"),
            art: Fertigkeitsart::Gabe,
            basis_talent: false,
            aktiviert: true,
            startwert_aus_paketen: None,
            steigerungen: vec![],
            endwert: 8765,
            steigerungsspalte: Steigerungsspalte::F,
            eigenschaftsprobe: vec![],
            begabung: false,
        },
    );
    let d = projiziere(h, &p);
    let gabe = d
        .talente
        .iter()
        .find(|t| t.id == "fertigkeit:neutrale-gabe")
        .unwrap();
    assert_eq!(gabe.gruppe, Druckfertigkeitsgruppe::Gaben);
    assert_eq!(gabe.name.id, "gaben.name");
    assert_eq!(gabe.wert.id, "gaben.wert");
    assert_eq!(*bekannt(&gabe.wert.wert), 0);
    assert!(!gabe.probe.herkunft[0].quellen.is_empty());
}

#[test]
fn nicht_erworbene_sonderfertigkeit_wird_nicht_gedruckt() {
    let p = paket();
    let mut h = vollstaendiger_held(&p);
    let (id, d) = p.kataloge.sonderfertigkeit.iter().next().unwrap();
    let i = &p.referenzindex.sonderfertigkeit[id];
    h.sonderfertigkeiten.push(Sonderfertigkeitszustand {
        freie_auspraegung: None,
        katalog: Katalogreferenz::Aufgeloest {
            katalogart: Katalogart::Sonderfertigkeit,
            id: id.clone(),
            anzeig_name: d.anzeig_name.clone(),
            katalogversion: i.katalogversion.clone(),
            quelle: i.quelle.clone(),
        },
        instanz_id: InstanzId::neu("nicht-erworben").unwrap(),
        variante: None,
        lernbeleg: None,
        herkunft: Sonderfertigkeitsherkunft::Gekauft,
        zahlungswaehrung: Zahlungswaehrung::Ap,
        listenpreis_ap: None,
        rabattquellen: vec![],
        effektive_ap_kosten: 0,
        effektive_gp_kosten: None,
        verbreitung: Verbreitung::Fest(1),
        voraussetzungen_erfuellt: true,
        erworben: false,
        einsetzbar: true,
    });
    assert!(!projiziere(h.clone(), &p)
        .stammdaten
        .sonderfertigkeiten
        .iter()
        .any(|s| s.id == "nicht-erworben"));
    h.sonderfertigkeiten.last_mut().unwrap().erworben = true;
    h.sonderfertigkeiten.last_mut().unwrap().freie_auspraegung = Some("Nordbezirk".into());
    let druck = projiziere(h, &p);
    let sf = druck
        .stammdaten
        .sonderfertigkeiten
        .iter()
        .find(|s| s.id == "nicht-erworben")
        .unwrap();
    assert_eq!(bekannt(&sf.variante.as_ref().unwrap().wert), "Nordbezirk");
}

#[test]
fn altbestand_bleibt_unveraendert_und_wird_nicht_umgedeutet() {
    let p = paket();
    let altbestand = HldAltbestand {
        id: serde_json::from_str("\"hld-neutral\"").unwrap(),
        herkunft: HldHerkunft {
            archivdateiname: "neutral.hld".into(),
            archiv_pruefsumme: serde_json::from_str(&format!("\"{}\"", "0".repeat(64))).unwrap(),
            eintragsname: "held.xml".into(),
            eintrag_pruefsumme: serde_json::from_str(&format!("\"{}\"", "1".repeat(64))).unwrap(),
            xml_version: Some("5.5.3".into()),
            legacy_key: "neutral".into(),
            regelsysteme: vec!["DSA 4.1".into()],
        },
        xml_baum: XmlKnoten {
            id: "xml-root".into(),
            inhalt: XmlKnoteninhalt::Element {
                name: XmlName {
                    lokal: "held".into(),
                    namensraum: None,
                },
                attribute: vec![],
                kinder: vec![],
            },
        },
        bereiche: vec![],
        importbericht: vec![],
    };
    let datei = Heldendatei::aus_hld_altbestand(altbestand);
    let vorher = datei.clone();
    assert_eq!(
        projiziere_heldendokument(&datei, &p, &DruckoptionenDto::default()),
        Err(DruckprojektionsfehlerDto::AltbestandNichtUnterstuetzt)
    );
    assert_eq!(vorher, datei);
}

#[test]
fn ungeordnete_eigenschaftseingaben_aendern_keine_feldfolge() {
    let p = paket();
    let h = vollstaendiger_held(&p);
    let mut umgeordnet = h.clone();
    umgeordnet.eigenschaften = Some(h.eigenschaften.clone().unwrap().into_iter().rev().collect());
    assert_eq!(projiziere(h, &p), projiziere(umgeordnet, &p));
}

#[test]
fn fehlende_altersreferenz_liefert_keinen_ersatzwert() {
    let p = paket();
    let mut h = vollstaendiger_held(&p);
    h.alter.as_mut().unwrap().grundgruppe = Katalogreferenz::Ausstehend {
        katalogart: Katalogart::Altersgrundgruppe,
        erwartete_id: None,
        anzeig_name: "Fehlend".into(),
        grund: AusstehenderReferenzgrund::KatalogeintragFehlt,
        detail: None,
        quelle: None,
    };
    let d = projiziere(h, &p);
    assert!(matches!(
        d.stammdaten
            .zahlen
            .iter()
            .find(|f| f.id == "identitaet.alter")
            .unwrap()
            .wert,
        DruckwertDto::Unbekannt { .. }
    ));
}

#[test]
fn beanstandeter_talentwert_kennzeichnet_auch_den_fernkampfwert() {
    let mut p = paket();
    let id = KatalogId::neu("neutrales-talent").unwrap();
    if let Fertigkeitseintrag::Talent { gruppe, probe, .. } =
        p.kataloge.fertigkeit.get_mut(&id).unwrap()
    {
        *gruppe = Talentgruppe::Kampf;
        *probe = Talentprobe::Kampftechnik {
            kampfart: Kampftalentart::Fernkampf,
        };
    }
    let mut h = vollstaendiger_held(&p);
    let q = p.kataloge.fertigkeit[&id].quelle().clone();
    h.talente.as_mut().unwrap().insert(
        id,
        Fertigkeitszustand {
            katalog: referenz(&p, Katalogart::Fertigkeit, "neutrales-talent"),
            art: Fertigkeitsart::Talent,
            basis_talent: true,
            aktiviert: true,
            startwert_aus_paketen: None,
            steigerungen: vec![Steigerung {
                von: None,
                auf: 21,
                ap_kosten: 0,
                grund: Steigerungsgrund::Wertsteigerung,
                quelle: q,
            }],
            endwert: 0,
            steigerungsspalte: Steigerungsspalte::B,
            eigenschaftsprobe: vec![],
            begabung: false,
        },
    );
    let d = projiziere(h, &p);
    assert!(matches!(
        d.talente
            .iter()
            .find(|t| t.id == "fertigkeit:neutrales-talent")
            .unwrap()
            .wert
            .wert,
        DruckwertDto::Vorlaeufig { .. }
    ));
    assert!(matches!(
        d.kampf[0].fernkampf.wert,
        DruckwertDto::Vorlaeufig { .. }
    ));
}
