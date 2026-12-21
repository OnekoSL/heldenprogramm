use super::*;
#[path = "../../hero-document/tests/common/mod.rs"]
mod common;
use heldenprogramm_contracts::*;

fn dokument() -> HeldendokumentDto {
    let p = common::paket();
    let mut h = common::vollstaendiger_held(&p);
    h.id = serde_json::from_str("\"01900000-0000-7000-8000-000000000003\"").unwrap();
    heldenprogramm_hero_document::projiziere_heldendokument(
        &Heldendatei::neu(h, &p.manifest).unwrap(),
        &p,
        &DruckoptionenDto::default(),
    )
    .unwrap()
}

fn kampfzeile(id: &str, modus: Kampfmodus) -> DruckkampfzeileDto {
    let zahl = |id: &str, wert| DruckfeldDto {
        id: id.into(),
        beschriftung: id.into(),
        wert: DruckwertDto::Bekannt { wert },
        einheit: None,
        herkunft: Vec::new(),
        schreibfeld: false,
    };
    DruckkampfzeileDto {
        id: id.into(),
        name: DruckfeldDto {
            id: "kampf.name".into(),
            beschriftung: "Talent".into(),
            wert: DruckwertDto::Bekannt { wert: id.into() },
            einheit: None,
            herkunft: Vec::new(),
            schreibfeld: false,
        },
        modus,
        talentwert: zahl("kampf.taw", 3),
        at_anteil: zahl("kampf.at-anteil", 9999),
        pa_anteil: zahl("kampf.pa-anteil", 9999),
        attacke: zahl("kampf.at", 9999),
        parade: zahl("kampf.pa", 9999),
        fernkampf: zahl("kampf.fk", 9999),
    }
}

#[test]
fn talentkampfwerte_trennen_modi_ohne_fremde_spalten_oder_berechnungen() {
    let mut d = dokument();
    let mut nah = kampfzeile("Nahkampftalent", Kampfmodus::Nahkampf);
    nah.at_anteil.wert = DruckwertDto::Bekannt { wert: 2 };
    nah.pa_anteil.wert = DruckwertDto::Bekannt { wert: 1 };
    nah.attacke.wert = DruckwertDto::Bekannt { wert: 9 };
    nah.parade.wert = DruckwertDto::Bekannt { wert: 8 };
    let mut fern = kampfzeile("Fernkampftalent", Kampfmodus::Fernkampf);
    fern.fernkampf.wert = DruckwertDto::Bekannt { wert: 11 };
    let mut at = kampfzeile("Reines Attackentalent", Kampfmodus::ReineAttacke);
    at.attacke.wert = DruckwertDto::Bekannt { wert: 10 };
    d.kampf = vec![nah, fern, at];
    let vorher = serde_json::to_vec(&d).unwrap();
    let l = layout::aufbauen_auswahl(&d, &PdfoptionenDto::default(), &[Ausgabeabschnitt::Kampf])
        .unwrap();
    let tabellen = l.sections[0]
        .blocks
        .iter()
        .filter(|b| b.title.starts_with("Talentkampfwerte:"))
        .collect::<Vec<_>>();
    assert_eq!(tabellen.len(), 3);
    assert_eq!(
        tabellen[0].headers,
        ["Talent", "TaW", "AT-Anteil", "PA-Anteil", "AT", "PA"]
    );
    assert_eq!(
        tabellen[0].rows,
        [vec!["Nahkampftalent", "3", "2", "1", "9", "8"]]
    );
    assert_eq!(tabellen[1].headers, ["Talent", "TaW", "FK"]);
    assert_eq!(tabellen[1].rows, [vec!["Fernkampftalent", "3", "11"]]);
    assert_eq!(tabellen[2].headers, ["Talent", "TaW", "AT"]);
    assert_eq!(tabellen[2].rows, [vec!["Reines Attackentalent", "3", "10"]]);
    assert!(!l.felder.iter().any(|f| f.text.contains("9999")));
    assert_eq!(serde_json::to_vec(&d).unwrap(), vorher);
}

#[test]
fn fehlende_nahkampfverteilung_bleibt_sichtbar_und_fernkampf_bleibt_davon_getrennt() {
    let mut d = dokument();
    let mut nah = kampfzeile("Noch nicht verteilt", Kampfmodus::Nahkampf);
    for feld in [
        &mut nah.at_anteil,
        &mut nah.pa_anteil,
        &mut nah.attacke,
        &mut nah.parade,
    ] {
        feld.wert = DruckwertDto::Unbekannt {
            grund: "AT/PA-Verteilung fehlt".into(),
        };
    }
    let mut fern = kampfzeile("Fernkampftalent", Kampfmodus::Fernkampf);
    fern.fernkampf.wert = DruckwertDto::Bekannt { wert: 11 };
    d.kampf = vec![nah, fern];
    let l = layout::aufbauen_auswahl(&d, &PdfoptionenDto::default(), &[Ausgabeabschnitt::Kampf])
        .unwrap();
    let tabellen = l.sections[0]
        .blocks
        .iter()
        .filter(|b| b.title.starts_with("Talentkampfwerte:"))
        .collect::<Vec<_>>();
    assert_eq!(
        tabellen.len(),
        2,
        "Leere reine Attacketabelle wird nicht ausgegeben"
    );
    assert!(tabellen[0].rows[0][2..]
        .iter()
        .all(|text| text.starts_with('?')));
    assert_eq!(tabellen[1].rows, [vec!["Fernkampftalent", "3", "11"]]);
    assert!(!tabellen
        .iter()
        .flat_map(|b| &b.rows)
        .flatten()
        .any(|text| text == "entfällt"));
}

#[test]
fn auswahl_ordnert_abschnitte_und_behaelt_nur_zugehoerige_feldhinweise() {
    let d = dokument();
    let before = serde_json::to_vec(&d).unwrap();
    let options = PdfoptionenDto {
        seitenprofil: PdfSeitenprofil::Duplex,
        quellenanhang: true,
    };
    let l = layout::aufbauen_auswahl(
        &d,
        &options,
        &[Ausgabeabschnitt::Besitz, Ausgabeabschnitt::Kampf],
    )
    .unwrap();
    assert_eq!(l.sections[0].title, "Besitz");
    assert_eq!(l.sections[1].title, "Kampf");
    assert!(!l
        .felder
        .iter()
        .any(|f| f.abschnitt == "Stammdaten" || f.abschnitt == "Talente"));
    assert!(!l.felder.iter().any(|f| f.id == "identitaet.titel"));
    assert!(l.felder.iter().any(|f| f.id == "besitz.aktuell"));
    assert!(l.sections.iter().any(|s| s.title == "Hinweise"));
    assert_eq!(before, serde_json::to_vec(&d).unwrap());
    assert!(layout::aufbauen_auswahl(&d, &options, &[]).is_err());
    assert!(layout::aufbauen_auswahl(
        &d,
        &options,
        &[Ausgabeabschnitt::Kampf, Ausgabeabschnitt::Kampf]
    )
    .is_err());
}

#[test]
fn bildflaeche_erscheint_nur_bei_ausgewaehlten_stammdaten() {
    let d = dokument();
    let o = PdfoptionenDto::default();
    let l = layout::aufbauen(&d, &o).unwrap();
    let mut flaechen = l.sections[0].blocks.iter().filter(|b| b.drawing);
    assert_eq!(flaechen.next().unwrap().title, "Bild / Zeichen / Wappen");
    assert!(flaechen.next().is_none());
    assert!(l.felder.iter().any(|f| f.id == "identitaet.bild"));
    let nur_besitz = layout::aufbauen_auswahl(&d, &o, &[Ausgabeabschnitt::Besitz]).unwrap();
    assert!(!nur_besitz
        .sections
        .iter()
        .flat_map(|s| &s.blocks)
        .any(|b| b.drawing));
    assert!(!nur_besitz.felder.iter().any(|f| f.id == "identitaet.bild"));
}

#[test]
fn vollauswahl_erhaelt_bisheriges_layout() {
    let d = dokument();
    let o = PdfoptionenDto::default();
    assert_eq!(
        serde_json::to_value(layout::aufbauen(&d, &o).unwrap()).unwrap(),
        serde_json::to_value(layout::aufbauen_auswahl(&d, &o, &Ausgabeabschnitt::ALLE).unwrap())
            .unwrap()
    );
}
#[test]
fn fehlende_ressourcen_sind_typisiert() {
    let temp = tempfile::tempdir().unwrap();
    assert!(matches!(
        Rendererressourcen::laden(temp.path()),
        Err(Fehler::RessourceFehlt { .. })
    ));
}

#[test]
fn layout_trennt_null_unbekannt_vorlaeufig_und_schreibflaechen() {
    let mut d = dokument();
    let id = d.stammdaten.zahlen[0].id.clone();
    d.stammdaten.zahlen[0].wert = DruckwertDto::Bekannt {
        wert: Fachzahl::neu(0.0).unwrap(),
    };
    let l = layout::aufbauen(&d, &PdfoptionenDto::default()).unwrap();
    assert!(l
        .felder
        .iter()
        .any(|f| f.id == id && f.status == "bekannt" && f.text.starts_with('0')));
    d.stammdaten.zahlen[0].wert = DruckwertDto::Unbekannt {
        grund: "Grundlage fehlt".into(),
    };
    let l = layout::aufbauen(&d, &PdfoptionenDto::default()).unwrap();
    assert!(l
        .felder
        .iter()
        .any(|f| f.id == id && f.text.starts_with('?')));
    assert!(l.texte().contains(&"Grundlage fehlt"));
    d.stammdaten.zahlen[0].wert = DruckwertDto::Vorlaeufig {
        wert: Fachzahl::neu(13.5).unwrap(),
        hinweise: vec!["Prüfgrund".into(), "Prüfgrund".into()],
    };
    let l = layout::aufbauen(&d, &PdfoptionenDto::default()).unwrap();
    assert!(l
        .felder
        .iter()
        .any(|f| f.id == id && f.text.starts_with("13,5*")));
    assert!(l.texte().contains(&"Prüfgrund"));
    let field = l.felder.iter().find(|f| f.id == id).unwrap();
    assert_eq!(field.text.matches('[').count(), 1);
    assert!(l
        .sections
        .iter()
        .flat_map(|s| &s.blocks)
        .any(|b| b.writing > 0));
    assert!(l
        .felder
        .iter()
        .any(|f| f.status == "nicht-anwendbar" && f.text == "entfällt"));
}

#[test]
fn freitext_wird_nicht_als_enum_oder_code_umgedeutet() {
    let mut d = dokument();
    d.stammdaten.texte[0].wert = DruckwertDto::Bekannt { wert: "a".into() };
    let l = layout::aufbauen(&d, &PdfoptionenDto::default()).unwrap();
    assert_eq!(l.felder[0].text, "a");
    d.stammdaten.texte[0].wert = DruckwertDto::Bekannt {
        wert: "#include(\"fremd.typ\") [a]".into(),
    };
    let l = layout::aufbauen(&d, &PdfoptionenDto::default()).unwrap();
    assert_eq!(l.felder[0].text, "#include(\"fremd.typ\") [a]");
}

#[test]
fn optionen_lassen_druckdatensatz_unveraendert() {
    let d = dokument();
    let before = serde_json::to_vec(&d).unwrap();
    let a = layout::aufbauen(&d, &PdfoptionenDto::default()).unwrap();
    let b = layout::aufbauen(
        &d,
        &PdfoptionenDto {
            seitenprofil: PdfSeitenprofil::Duplex,
            quellenanhang: true,
        },
    )
    .unwrap();
    assert!(!a.duplex);
    assert!(b.duplex);
    assert!(!a.sections.iter().any(|s| s.title == "Quellennachweise"));
    assert!(b.sections.iter().any(|s| s.title == "Quellennachweise"));
    assert_eq!(before, serde_json::to_vec(&d).unwrap());
}

#[test]
fn neue_vertraege_sind_strikt() {
    assert!(serde_json::from_str::<PdfoptionenDto>(
        r#"{"seitenprofil":"poster","quellenanhang":false}"#
    )
    .is_err());
    assert!(serde_json::from_str::<PdfoptionenDto>(
        r#"{"seitenprofil":"einseitig","quellenanhang":false,"schrift":4}"#
    )
    .is_err());
}

#[cfg(windows)]
mod windows {
    use super::*;
    fn ressourcen() -> Rendererressourcen {
        Rendererressourcen::laden(
            &PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../apps/desktop/src-tauri/pdf-resources"),
        )
        .expect("Zuerst pnpm docs:pdf:prepare ausführen")
    }
    #[test]
    fn echte_pdf_ist_bytegleich_und_eingabe_bleibt_unveraendert() {
        let r = ressourcen();
        let d = dokument();
        let before = serde_json::to_vec(&d).unwrap();
        let o = PdfoptionenDto::default();
        let a = PdfAbbruchsignal::default();
        let first = rendere_heldendokument_pdf(&d, &o, &r, &a).unwrap();
        let second = rendere_heldendokument_pdf(&d, &o, &r, &a).unwrap();
        assert_eq!(first.bytes, second.bytes);
        assert_eq!(before, serde_json::to_vec(&d).unwrap());
    }
    #[test]
    fn abbruch_zeitlimit_und_startfehler_sind_typisiert() {
        let a = PdfAbbruchsignal::default();
        a.abbrechen();
        assert!(matches!(
            rendere_heldendokument_pdf(&dokument(), &PdfoptionenDto::default(), &ressourcen(), &a),
            Err(Fehler::Abgebrochen)
        ));
        let mut c = Command::new("powershell.exe");
        c.args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "Start-Sleep -Seconds 30",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null());
        assert!(matches!(
            run(
                &mut c,
                &PdfAbbruchsignal::default(),
                Duration::from_millis(20)
            ),
            Err(Fehler::Zeitlimit)
        ));
        assert!(matches!(
            run(
                &mut Command::new("fehlender-pdf-renderer-423.exe"),
                &PdfAbbruchsignal::default(),
                Duration::from_secs(1)
            ),
            Err(Fehler::StartFehlgeschlagen)
        ));
    }
    #[test]
    fn schriftluecke_und_sprachvertrag_brechen_vor_typst_ab() {
        let r = ressourcen();
        let mut d = dokument();
        let o = PdfoptionenDto::default();
        let a = PdfAbbruchsignal::default();
        d.stammdaten.texte[0].wert = DruckwertDto::Bekannt {
            wert: "\u{1f600}".into(),
        };
        assert!(matches!(
            rendere_heldendokument_pdf(&d, &o, &r, &a),
            Err(Fehler::ZeichenNichtDarstellbar { .. })
        ));
        d.sprache = "fr".into();
        assert!(matches!(
            rendere_heldendokument_pdf(&d, &o, &r, &a),
            Err(Fehler::Vertragsabweichung { .. })
        ));
    }
    #[test]
    fn manipuliertes_manifest_wird_nicht_gestartet() {
        let t = tempfile::tempdir().unwrap();
        fs::write(t.path().join("manifest.json"), b"{}").unwrap();
        assert!(matches!(
            Rendererressourcen::laden(t.path()),
            Err(Fehler::RessourceAbweichend { .. })
        ));
    }

    #[test]
    fn aktive_abbrueche_und_kompilierungsfehler_entfernen_auftragsdaten() {
        let parent = tempfile::tempdir().unwrap();
        let mut r = ressourcen();
        r.temp_parent = Some(parent.path().to_owned());
        let d = dokument();
        let o = PdfoptionenDto::default();
        assert!(matches!(
            render(&d, &o, &r, &PdfAbbruchsignal::default(), Duration::ZERO),
            Err(Fehler::Zeitlimit)
        ));
        assert_eq!(fs::read_dir(parent.path()).unwrap().count(), 0);
        let l = layout::aufbauen(&d, &o).unwrap();
        let manifest = r.pruefe().unwrap();
        let broken = tempfile::tempdir().unwrap();
        for file in &manifest.files {
            let target = broken.path().join(&file.path);
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::copy(r.root.join(&file.path), target).unwrap();
        }
        fs::write(
            broken.path().join("template.typ"),
            "#panic(\"Absichtlicher QA-Compilerfehler\")",
        )
        .unwrap();
        r.root = broken.path().to_owned();
        assert!(matches!(
            render_layout(
                &d,
                &o,
                &r,
                &PdfAbbruchsignal::default(),
                Duration::from_secs(60),
                manifest,
                l
            ),
            Err(Fehler::KompilierungFehlgeschlagen { .. })
        ));
        assert_eq!(fs::read_dir(parent.path()).unwrap().count(), 0);
        let a = PdfAbbruchsignal::default();
        let other = a.clone();
        let signal = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(80));
            other.abbrechen();
        });
        let mut c = Command::new("powershell.exe");
        c.args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "Start-Sleep -Seconds 30",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null());
        assert!(matches!(
            run(&mut c, &a, Duration::from_secs(10)),
            Err(Fehler::Abgebrochen)
        ));
        signal.join().unwrap();
    }
    #[test]
    fn qa_gemischte_ausrichtungen() {
        let r = ressourcen();
        let d = dokument();
        let o = PdfoptionenDto {
            seitenprofil: PdfSeitenprofil::Duplex,
            quellenanhang: false,
        };
        let mut l = layout::aufbauen(&d, &o).unwrap();
        l.sections[2].landscape = true;
        let pdf = render_layout(
            &d,
            &o,
            &r,
            &PdfAbbruchsignal::default(),
            Duration::from_secs(60),
            r.pruefe().unwrap(),
            l,
        )
        .unwrap();
        if let Some(path) = std::env::var_os("HELDENPROGRAMM_PDF_QA_OUTPUT") {
            let p = PathBuf::from(path);
            fs::create_dir_all(&p).unwrap();
            fs::write(p.join("heldendokument.pdf"), &pdf.bytes).unwrap();
            fs::write(
                p.join("rendernachweis.json"),
                serde_json::to_vec_pretty(&pdf.nachweis).unwrap(),
            )
            .unwrap();
        }
    }
}

#[test]
fn zauberliste_zeigt_hausstatus_probe_repraesentation_spalte_und_endwert() {
    let mut p = common::paket();
    let id = KatalogId::neu("neutraler-zauber").unwrap();
    let h = common::vollstaendiger_held(&p);
    p.manifest.schema_version = Schemaversion::V37;
    let r = |katalogart, id| RegeldatenKatalogreferenz::Aufgeloest { katalogart, id };
    let spruch = r(Katalogart::Zauber, id);
    let rep = KatalogId::neu("neutrale-repraesentation").unwrap();
    let prof = KatalogId::neu("neutrale-profession").unwrap();
    let titel = &p.kataloge.repraesentation[&rep].anzeig_name;
    for haus in [true, false] {
        let liste = if haus {
            vec![ReferenzOderWahlgruppe::Referenz {
                referenz: spruch.clone(),
            }]
        } else {
            vec![]
        };
        p.kataloge.profession.get_mut(&prof).unwrap().magiepaket = Some(ProfessionsMagiepaket {
            akademielehre: None,
            fremdzauber: vec![],
            magiestatus: Some(Magiestatus::Vollzauberer),
            asp_modifikation: None,
            repraesentation: Some(r(Katalogart::Repraesentation, rep.clone())),
            ritualkenntnis: None,
            merkmale: vec![],
            hauszauber: liste,
            zauber: vec![WertOderWahlgruppe::Wert {
                vergabe: Wertvergabe {
                    referenz: spruch.clone(),
                    wert: Wertausdruck::Ganzzahl { wert: 5 },
                },
            }],
            verbilligte_zauber: vec![],
            sonderfertigkeiten: vec![],
        });
        let d = heldenprogramm_hero_document::projiziere_heldendokument(
            &Heldendatei::neu(h.clone(), &p.manifest).unwrap(),
            &p,
            &DruckoptionenDto::default(),
        )
        .unwrap();
        assert_eq!(d.zauber.as_ref().unwrap().len(), 1);
        let l =
            layout::aufbauen_auswahl(&d, &PdfoptionenDto::default(), &[Ausgabeabschnitt::Talente])
                .unwrap();
        let gruppe = if haus { "Hauszauber" } else { "Weitere Zauber" };
        let block = l.sections[0]
            .blocks
            .iter()
            .find(|b| b.title == gruppe)
            .unwrap();
        assert_eq!(
            block.rows,
            [vec![
                "Neutraler Zauber",
                titel.as_str(),
                "MU/KL/IN",
                if haus { "B" } else { "C" },
                "5"
            ]]
        );
    }
}

#[test]
fn sonderfertigkeit_druckt_nur_die_bereits_genannte_variante_einmal() {
    fn feld<T>(id: &str, wert: T) -> DruckfeldDto<T> {
        DruckfeldDto {
            id: id.into(),
            beschriftung: id.into(),
            wert: DruckwertDto::Bekannt { wert },
            einheit: None,
            herkunft: vec![],
            schreibfeld: false,
        }
    }
    let mut d = dokument();
    d.stammdaten.sonderfertigkeiten = ["Nord", "Süd", "Nor"]
        .map(|ort| DrucksonderfertigkeitDto {
            id: format!("sf-{ort}"),
            name: feld("name", "Region (Nord)".into()),
            variante: Some(feld("variante", ort.into())),
            kategorie: None,
            einsetzbar: feld("einsetzbar", true),
        })
        .into();
    let l = layout::aufbauen_auswahl(&d, &PdfoptionenDto::default(), &[Ausgabeabschnitt::Talente])
        .unwrap();
    let sf = l.sections[0]
        .blocks
        .iter()
        .find(|b| b.title == "Erworbene Sonderfertigkeiten")
        .unwrap();
    assert_eq!(
        sf.rows.iter().map(|z| z[0].as_str()).collect::<Vec<_>>(),
        ["Region (Nord)", "Region (Nord)\nSüd", "Region (Nord)\nNor"]
    );
}
