use std::{
    collections::BTreeSet,
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
};

use heldenprogramm_hld_import::{
    analysiere_hld_archiv, importiere_hld_eintrag, HldAltbestand, HldArchivanalyse,
    HldEintragsauswahl, HldImportfehler, XmlKnoten, XmlKnoteninhalt, MAX_ARCHIV_BYTES,
    MAX_ATTRIBUTE, MAX_EINTRAEGE, MAX_TEXT_BYTES, MAX_XML_BYTES, MAX_XML_KNOTEN, MAX_XML_TIEFE,
};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};

const FIXTURE_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

#[derive(Deserialize)]
struct Manifest {
    version: u32,
    synthetic: bool,
    fixtures: Vec<Fixture>,
}

#[derive(Deserialize)]
struct Fixture {
    id: String,
    datei: String,
    klasse: String,
    archiv_sha256: String,
    eintraege: Vec<Eintrag>,
    erwartung: Erwartung,
}

#[derive(Deserialize)]
struct Eintrag {
    name: String,
    sha256: String,
}

#[derive(Default, Deserialize)]
struct Erwartung {
    #[serde(default)]
    archivfehler: Option<String>,
    #[serde(default)]
    importierbar: Option<usize>,
    #[serde(default)]
    abgelehnt: Vec<String>,
    #[serde(default)]
    xml_version: Option<String>,
    #[serde(default)]
    regelsystem: Option<String>,
    #[serde(default)]
    semantische_bereiche: Option<usize>,
    #[serde(default)]
    berichtcodes: Vec<String>,
}

fn manifest() -> Manifest {
    serde_json::from_slice(&fs::read(pfad("manifest.json")).unwrap()).unwrap()
}

fn pfad(name: &str) -> PathBuf {
    Path::new(FIXTURE_ROOT).join(name)
}

fn bytes(name: &str) -> Vec<u8> {
    fs::read(pfad(name)).unwrap()
}

fn hex(bytes: impl AsRef<[u8]>) -> String {
    Sha256::digest(bytes.as_ref())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn auswahl(analyse: &HldArchivanalyse, name: &str) -> HldEintragsauswahl {
    let eintrag = analyse
        .eintraege
        .iter()
        .find(|eintrag| eintrag.eintragsname == name)
        .unwrap();
    HldEintragsauswahl {
        archivdateiname: "synthetischer-testbestand.hld".to_owned(),
        archiv_pruefsumme: analyse.archiv_pruefsumme.clone(),
        eintragsname: name.to_owned(),
        eintrag_pruefsumme: eintrag.eintrag_pruefsumme.clone(),
    }
}

fn importiere(archive: &[u8], name: &str) -> HldAltbestand {
    let analyse = analysiere_hld_archiv(archive).unwrap();
    importiere_hld_eintrag(archive, &auswahl(&analyse, name)).unwrap()
}

fn knotenarten(knoten: &XmlKnoten, arten: &mut BTreeSet<&'static str>) {
    match &knoten.inhalt {
        XmlKnoteninhalt::Element { kinder, name, .. } => {
            arten.insert("element");
            if name.namensraum.is_some() {
                arten.insert("namensraum");
            }
            for kind in kinder {
                knotenarten(kind, arten);
            }
        }
        XmlKnoteninhalt::Text { .. } => {
            arten.insert("text");
        }
        XmlKnoteninhalt::Cdata { .. } => {
            arten.insert("cdata");
        }
        XmlKnoteninhalt::Kommentar { .. } => {
            arten.insert("kommentar");
        }
        XmlKnoteninhalt::Verarbeitungsanweisung { .. } => {
            arten.insert("verarbeitungsanweisung");
        }
    }
}

#[test]
fn hld_fixture_manifest_und_pruefsummen_sind_vollstaendig() {
    let manifest = manifest();
    assert_eq!(manifest.version, 1);
    assert!(manifest.synthetic);
    assert_eq!(manifest.fixtures.len(), 6);
    for fixture in manifest.fixtures {
        let archive = bytes(&fixture.datei);
        assert_eq!(hex(&archive), fixture.archiv_sha256, "{}", fixture.id);
        if let Some(erwarteter_fehler) = fixture.erwartung.archivfehler {
            assert_eq!(
                analysiere_hld_archiv(&archive).unwrap_err().code(),
                erwarteter_fehler
            );
            assert_eq!(fixture.klasse, "beschaedigt");
            continue;
        }
        let analyse = analysiere_hld_archiv(&archive).unwrap();
        for eintrag in &fixture.eintraege {
            let vorschau = analyse
                .eintraege
                .iter()
                .find(|wert| wert.eintragsname == eintrag.name);
            if eintrag.name == "held.xml.tree" {
                assert!(vorschau.is_none());
            } else {
                assert_eq!(
                    vorschau.unwrap().eintrag_pruefsumme.as_str(),
                    eintrag.sha256
                );
            }
        }
        if let Some(anzahl) = fixture.erwartung.importierbar {
            assert_eq!(
                analyse
                    .eintraege
                    .iter()
                    .filter(|eintrag| eintrag.importierbar)
                    .count(),
                anzahl
            );
        }
        let abgelehnt = analyse
            .eintraege
            .iter()
            .filter_map(|eintrag| eintrag.fehlercode.clone())
            .collect::<BTreeSet<_>>();
        assert_eq!(abgelehnt, fixture.erwartung.abgelehnt.into_iter().collect());
        if fixture.erwartung.xml_version.is_some()
            || fixture.erwartung.regelsystem.is_some()
            || fixture.erwartung.semantische_bereiche.is_some()
            || !fixture.erwartung.berichtcodes.is_empty()
        {
            let eintrag = analyse
                .eintraege
                .iter()
                .find(|eintrag| eintrag.importierbar)
                .unwrap();
            let altbestand =
                importiere_hld_eintrag(&archive, &auswahl(&analyse, &eintrag.eintragsname))
                    .unwrap();
            if let Some(version) = fixture.erwartung.xml_version {
                assert_eq!(
                    altbestand.herkunft.xml_version.as_deref(),
                    Some(version.as_str())
                );
            }
            if let Some(regelsystem) = fixture.erwartung.regelsystem {
                assert_eq!(altbestand.herkunft.regelsysteme, [regelsystem]);
            }
            if let Some(anzahl) = fixture.erwartung.semantische_bereiche {
                assert_eq!(altbestand.bereiche.len(), anzahl);
            }
            if !fixture.erwartung.berichtcodes.is_empty() {
                let codes = altbestand
                    .importbericht
                    .iter()
                    .map(|bericht| bericht.code.clone())
                    .collect::<BTreeSet<_>>();
                assert_eq!(codes, fixture.erwartung.berichtcodes.into_iter().collect());
            }
        }
    }
}

#[test]
fn hld_fixture_bekannte_formate_importieren_deterministisch() {
    for (datei, version, regelsystem) in [
        ("gueltig-dsa47.hld", "4.7.5", "DSA 4.1"),
        ("gueltig-myranor50.hld", "5.0.8", "Myranor"),
        ("gueltig-dsa553.hld", "5.5.3", "DSA 4.1"),
    ] {
        let archive = bytes(datei);
        let vorher = archive.clone();
        let analyse = analysiere_hld_archiv(&archive).unwrap();
        assert_eq!(analyse.eintraege.len(), 1);
        assert!(analyse.eintraege[0].importierbar);
        let erster = importiere_hld_eintrag(&archive, &auswahl(&analyse, "held.xml")).unwrap();
        let zweiter = importiere_hld_eintrag(&archive, &auswahl(&analyse, "held.xml")).unwrap();
        assert_eq!(erster, zweiter);
        assert_eq!(erster.herkunft.xml_version.as_deref(), Some(version));
        assert_eq!(erster.herkunft.regelsysteme, [regelsystem]);
        assert_eq!(archive, vorher);
        assert!(!erster
            .importbericht
            .iter()
            .any(|bericht| bericht.code.starts_with("UNBEKANNT")));
    }
}

#[test]
fn hld_fixture_dsa553_projiziert_alle_bereiche_und_knotenarten() {
    let altbestand = importiere(&bytes("gueltig-dsa553.hld"), "held.xml");
    assert_eq!(altbestand.bereiche.len(), 11);
    assert!(altbestand
        .bereiche
        .iter()
        .all(|bereich| !bereich.knoten_ids.is_empty()));
    let mut arten = BTreeSet::new();
    knotenarten(&altbestand.xml_baum, &mut arten);
    assert_eq!(
        arten,
        BTreeSet::from([
            "cdata",
            "element",
            "kommentar",
            "namensraum",
            "text",
            "verarbeitungsanweisung",
        ])
    );
}

#[test]
fn hld_fixture_unbekannte_inhalte_bleiben_erhalten_und_berichtet() {
    let archive = bytes("unbekannt-generisch.hld");
    let altbestand = importiere(&archive, "held.xml");
    let codes = altbestand
        .importbericht
        .iter()
        .map(|bericht| bericht.code.as_str())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        codes,
        BTreeSet::from([
            "GENERISCH_ERHALTEN",
            "SIGNATUR_NICHT_GEPRUEFT",
            "UNBEKANNTE_XML_VERSION",
            "UNBEKANNTES_REGELSYSTEM",
        ])
    );
    assert_eq!(altbestand.herkunft.xml_version.as_deref(), Some("9.9.0"));
    assert_eq!(altbestand.herkunft.regelsysteme, ["Neutrales Testsystem"]);
    let serialisiert = serde_json::to_vec(&altbestand).unwrap();
    assert!(String::from_utf8(serialisiert)
        .unwrap()
        .contains("Neutraler Fremdwert"));
}

#[test]
fn hld_fixture_beschaedigte_eintraege_verdecken_gueltigen_nicht() {
    let archive = bytes("gemischt-teilbeschaedigt.hld");
    let analyse = analysiere_hld_archiv(&archive).unwrap();
    assert_eq!(analyse.eintraege.len(), 3);
    assert_eq!(
        analyse
            .eintraege
            .iter()
            .filter(|eintrag| eintrag.importierbar)
            .count(),
        1
    );
    let codes = analyse
        .eintraege
        .iter()
        .filter_map(|eintrag| eintrag.fehlercode.as_deref())
        .collect::<BTreeSet<_>>();
    assert_eq!(codes, BTreeSet::from(["held-fehlt", "xml-ungueltig"]));
    let altbestand =
        importiere_hld_eintrag(&archive, &auswahl(&analyse, "00-gueltig.xml")).unwrap();
    assert_eq!(altbestand.herkunft.legacy_key, "neutral-gemischt");
}

#[test]
fn hld_fixture_beschaedigtes_archiv_wird_stabil_abgelehnt() {
    let fehler = analysiere_hld_archiv(&bytes("beschaedigt-archiv.hld")).unwrap_err();
    assert!(matches!(fehler, HldImportfehler::ArchivUngueltig(_)));
    assert_eq!(fehler.code(), "archiv-ungueltig");
}

fn zip(eintraege: &[(&str, Vec<u8>)], compression: CompressionMethod) -> Vec<u8> {
    let cursor = Cursor::new(Vec::new());
    let mut writer = ZipWriter::new(cursor);
    for (name, inhalt) in eintraege {
        writer
            .start_file(
                *name,
                SimpleFileOptions::default().compression_method(compression),
            )
            .unwrap();
        writer.write_all(inhalt).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

fn einzelarchiv(xml: impl Into<Vec<u8>>) -> Vec<u8> {
    zip(&[("held.xml", xml.into())], CompressionMethod::Stored)
}

fn importfehler(archive: &[u8]) -> HldImportfehler {
    let analyse = analysiere_hld_archiv(archive).unwrap();
    importiere_hld_eintrag(archive, &auswahl(&analyse, "held.xml")).unwrap_err()
}

fn setze_zip_u16(bytes: &mut [u8], signatur: u32, offset: usize, wert: u16) {
    let mut index = 0;
    while index + offset + 2 <= bytes.len() {
        if u32::from_le_bytes(bytes[index..index + 4].try_into().unwrap()) == signatur {
            bytes[index + offset..index + offset + 2].copy_from_slice(&wert.to_le_bytes());
        }
        index += 1;
    }
}

#[test]
fn hld_fehlermatrix_archivstruktur() {
    let zu_gross = vec![0; MAX_ARCHIV_BYTES + 1];
    assert_eq!(
        analysiere_hld_archiv(&zu_gross).unwrap_err().code(),
        "archiv-zu-gross"
    );
    assert_eq!(
        analysiere_hld_archiv(b"kein zip").unwrap_err().code(),
        "archiv-ungueltig"
    );

    let viele = (0..=MAX_EINTRAEGE)
        .map(|index| (format!("held-{index:03}.xml"), b"<held/>".to_vec()))
        .collect::<Vec<_>>();
    let viele_ref = viele
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.clone()))
        .collect::<Vec<_>>();
    assert_eq!(
        analysiere_hld_archiv(&zip(&viele_ref, CompressionMethod::Stored))
            .unwrap_err()
            .code(),
        "zu-viele-eintraege"
    );

    for name in ["../held.xml", "/held.xml", "held\\held.xml", "held.txt"] {
        assert_eq!(
            analysiere_hld_archiv(&zip(
                &[(name, b"<held/>".to_vec())],
                CompressionMethod::Stored,
            ))
            .unwrap_err()
            .code(),
            "unsicherer-eintragsname"
        );
    }
    let doppelt = zip(
        &[
            ("Held.xml", b"<held/>".to_vec()),
            ("held.xml", b"<held/>".to_vec()),
        ],
        CompressionMethod::Stored,
    );
    assert_eq!(
        analysiere_hld_archiv(&doppelt).unwrap_err().code(),
        "doppelter-eintragsname"
    );

    let cursor = Cursor::new(Vec::new());
    let mut writer = ZipWriter::new(cursor);
    writer
        .add_directory("ordner/", SimpleFileOptions::default())
        .unwrap();
    let verzeichnis = writer.finish().unwrap().into_inner();
    assert_eq!(
        analysiere_hld_archiv(&verzeichnis).unwrap_err().code(),
        "verzeichnis-nicht-erlaubt"
    );

    let mut kompression = einzelarchiv(b"<held/>".to_vec());
    setze_zip_u16(&mut kompression, 0x04034b50, 8, 12);
    setze_zip_u16(&mut kompression, 0x02014b50, 10, 12);
    assert_eq!(
        analysiere_hld_archiv(&kompression).unwrap_err().code(),
        "kompression-nicht-unterstuetzt"
    );

    let mut verschluesselt = einzelarchiv(b"<held/>".to_vec());
    setze_zip_u16(&mut verschluesselt, 0x04034b50, 6, 0x0001);
    setze_zip_u16(&mut verschluesselt, 0x02014b50, 8, 0x0001);
    assert_eq!(
        analysiere_hld_archiv(&verschluesselt).unwrap_err().code(),
        "verschluesselung-nicht-erlaubt"
    );
}

#[test]
fn hld_streaming_zip_mit_datendeskriptor_bleibt_importierbar() {
    for kompression in [CompressionMethod::Stored, CompressionMethod::Deflated] {
        let mut writer = ZipWriter::new_stream(Vec::new());
        writer
            .start_file(
                "held.xml",
                SimpleFileOptions::default().compression_method(kompression),
            )
            .unwrap();
        writer
            .write_all(b"<held key=\"neutral-streaming\"/>")
            .unwrap();
        let archiv = writer.finish().unwrap().into_inner();

        // Streaming-Schreiber (etwa Java ZipOutputStream) setzen Bit 3 und
        // liefern CRC und Größen erst hinter den Nutzdaten statt im lokalen Header.
        assert_ne!(u16::from_le_bytes([archiv[6], archiv[7]]) & 0x0008, 0);
        assert_eq!(&archiv[14..26], &[0; 12]);
        let zentral = archiv
            .windows(4)
            .position(|bytes| bytes == 0x02014b50_u32.to_le_bytes())
            .unwrap();
        assert_eq!(
            &archiv[zentral - 16..zentral - 12],
            &0x08074b50_u32.to_le_bytes()
        );
        assert_eq!(
            &archiv[zentral - 12..zentral],
            &archiv[zentral + 16..zentral + 28]
        );

        let altbestand = importiere(&archiv, "held.xml");
        assert_eq!(altbestand.herkunft.legacy_key, "neutral-streaming");
    }
}

#[test]
fn hld_widerspruechliche_zip_metadaten_werden_abgelehnt() {
    let unveraendert = einzelarchiv(b"<held/>".to_vec());
    analysiere_hld_archiv(&unveraendert).unwrap();

    let mut anderer_name = unveraendert.clone();
    anderer_name[30..38].copy_from_slice(b"pfad.xml");
    let mut andere_kompression = unveraendert.clone();
    setze_zip_u16(&mut andere_kompression, 0x04034b50, 8, 8);
    let mut andere_pruefsumme = unveraendert;
    andere_pruefsumme[14] ^= 1;

    for archiv in [anderer_name, andere_kompression, andere_pruefsumme] {
        assert_eq!(
            analysiere_hld_archiv(&archiv).unwrap_err().code(),
            "archiv-ungueltig"
        );
    }
}

#[test]
fn hld_fehlermatrix_groessen_und_kompression() {
    let eintrag_zu_gross = einzelarchiv(vec![b'x'; MAX_XML_BYTES as usize + 1]);
    assert_eq!(
        analysiere_hld_archiv(&eintrag_zu_gross).unwrap_err().code(),
        "eintrag-zu-gross"
    );

    let kompressionsbombe = zip(
        &[("held.xml", vec![b'x'; 1024 * 1024])],
        CompressionMethod::Deflated,
    );
    assert_eq!(
        analysiere_hld_archiv(&kompressionsbombe)
            .unwrap_err()
            .code(),
        "kompressionsverhaeltnis-ueberschritten"
    );

    let mut zustand = 0x1234_5678_u32;
    let mut block = Vec::with_capacity(MAX_XML_BYTES as usize);
    while block.len() < MAX_XML_BYTES as usize {
        zustand = zustand.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        block.extend(std::iter::repeat_n((zustand >> 24) as u8, 16));
    }
    block.truncate(MAX_XML_BYTES as usize);
    let eintraege = (0..33)
        .map(|index| (format!("held-{index:02}.xml"), block.clone()))
        .collect::<Vec<_>>();
    let refs = eintraege
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.clone()))
        .collect::<Vec<_>>();
    let gesamt = zip(&refs, CompressionMethod::Deflated);
    assert!(gesamt.len() <= MAX_ARCHIV_BYTES);
    assert_eq!(
        analysiere_hld_archiv(&gesamt).unwrap_err().code(),
        "entpacktes-limit-ueberschritten"
    );
}

#[test]
fn hld_fehlermatrix_auswahl_und_xml() {
    let erste = einzelarchiv(b"<held key=\"neutral-eins\"/>".to_vec());
    let analyse = analysiere_hld_archiv(&erste).unwrap();
    let mut waehlen = auswahl(&analyse, "held.xml");
    let zweite = einzelarchiv(b"<held key=\"neutral-zwei\"/>".to_vec());
    assert_eq!(
        importiere_hld_eintrag(&zweite, &waehlen)
            .unwrap_err()
            .code(),
        "archiv-geaendert"
    );
    waehlen.archiv_pruefsumme = analysiere_hld_archiv(&zweite).unwrap().archiv_pruefsumme;
    assert_eq!(
        importiere_hld_eintrag(&zweite, &waehlen)
            .unwrap_err()
            .code(),
        "eintrag-geaendert"
    );
    let mut fehlt = auswahl(&analyse, "held.xml");
    fehlt.eintragsname = "fehlt.xml".to_owned();
    assert_eq!(
        importiere_hld_eintrag(&erste, &fehlt).unwrap_err().code(),
        "eintrag-fehlt"
    );

    assert_eq!(
        importfehler(&einzelarchiv(b"<held></daten>".to_vec())).code(),
        "xml-ungueltig"
    );
    assert_eq!(
        importfehler(&einzelarchiv(b"<!DOCTYPE held><held/>".to_vec())).code(),
        "doctype-nicht-erlaubt"
    );
    assert_eq!(
        importfehler(&einzelarchiv(b"<daten/>".to_vec())).code(),
        "held-fehlt"
    );

    let tief = format!(
        "<held>{}{}</held>",
        "<x>".repeat(MAX_XML_TIEFE + 1),
        "</x>".repeat(MAX_XML_TIEFE + 1)
    );
    assert_eq!(
        importfehler(&einzelarchiv(tief.into_bytes())).code(),
        "xml-grenze-ueberschritten"
    );
    let attribute = (0..=MAX_ATTRIBUTE)
        .map(|index| format!(" a{index}=\"1\""))
        .collect::<String>();
    assert_eq!(
        importfehler(&einzelarchiv(format!("<held{attribute}/>").into_bytes())).code(),
        "xml-grenze-ueberschritten"
    );
    let text = format!("<held>{}</held>", "1".repeat(MAX_TEXT_BYTES + 1));
    assert_eq!(
        importfehler(&einzelarchiv(text.into_bytes())).code(),
        "xml-grenze-ueberschritten"
    );
    let knoten = format!("<held>{}</held>", "<x/>".repeat(MAX_XML_KNOTEN));
    assert_eq!(
        importfehler(&einzelarchiv(knoten.into_bytes())).code(),
        "xml-grenze-ueberschritten"
    );
}

#[test]
fn hld_fehlermatrix_hat_fuer_jede_variante_einen_stabilen_code() {
    let fehler = [
        HldImportfehler::ArchivZuGross,
        HldImportfehler::ArchivUngueltig(String::new()),
        HldImportfehler::ZuVieleEintraege,
        HldImportfehler::UnsichererEintragsname(String::new()),
        HldImportfehler::DoppelterEintragsname(String::new()),
        HldImportfehler::VerzeichnisNichtErlaubt(String::new()),
        HldImportfehler::KompressionNichtUnterstuetzt(String::new()),
        HldImportfehler::VerschluesselungNichtErlaubt(String::new()),
        HldImportfehler::EintragZuGross(String::new()),
        HldImportfehler::EntpacktesLimitUeberschritten,
        HldImportfehler::KompressionsverhaeltnisUeberschritten(String::new()),
        HldImportfehler::ArchivGeaendert,
        HldImportfehler::EintragGeaendert,
        HldImportfehler::EintragFehlt,
        HldImportfehler::XmlUngueltig(String::new()),
        HldImportfehler::XmlGrenzeUeberschritten(String::new()),
        HldImportfehler::DoctypeNichtErlaubt,
        HldImportfehler::HeldFehlt,
    ];
    let codes = fehler
        .iter()
        .map(HldImportfehler::code)
        .collect::<BTreeSet<_>>();
    assert_eq!(fehler.len(), 18);
    assert_eq!(codes.len(), fehler.len());
}
