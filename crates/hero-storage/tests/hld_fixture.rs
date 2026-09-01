use std::fs;

use heldenprogramm_hero_file::Heldendatei;
use heldenprogramm_hero_storage::{
    lade_heldendatei_von_pfad, sicherungspfad, speichere_heldendatei_atomar,
};
use heldenprogramm_hld_import::{
    analysiere_hld_archiv, importiere_hld_eintrag, wende_hld_aenderung_an, HldAenderung,
    HldEintragsauswahl, XmlName,
};

const ARCHIV: &[u8] = include_bytes!("../../hld-import/tests/fixtures/gueltig-dsa553.hld");

#[test]
fn hld_fixture_durchlaeuft_v4_bearbeitung_und_atomare_speicherung() {
    let analyse = analysiere_hld_archiv(ARCHIV).unwrap();
    let eintrag = &analyse.eintraege[0];
    let auswahl = HldEintragsauswahl {
        archivdateiname: "gueltig-dsa553.hld".to_owned(),
        archiv_pruefsumme: analyse.archiv_pruefsumme,
        eintragsname: eintrag.eintragsname.clone(),
        eintrag_pruefsumme: eintrag.eintrag_pruefsumme.clone(),
    };
    let altbestand = importiere_hld_eintrag(ARCHIV, &auswahl).unwrap();
    let herkunft = altbestand.herkunft.clone();
    let dokument = Heldendatei::aus_hld_altbestand(altbestand.clone());
    let verzeichnis = tempfile::tempdir().unwrap();
    let pfad = verzeichnis.path().join("Neutraler Altbestand.held.json");

    let erste_speicherung = speichere_heldendatei_atomar(&pfad, &dokument, None).unwrap();
    assert!(!erste_speicherung.sicherung_angelegt);
    let erste_bytes = fs::read(&pfad).unwrap();
    let geladen = lade_heldendatei_von_pfad(&pfad).unwrap();
    assert_eq!(geladen.geladen.dokument.hld_altbestand(), Some(&altbestand));

    let geaendert = wende_hld_aenderung_an(
        &altbestand,
        HldAenderung::AttributAendern {
            knoten_id: altbestand.xml_baum.id.clone(),
            name: XmlName {
                lokal: "name".to_owned(),
                namensraum: None,
            },
            wert: "Neutraler Testheld Geändert".to_owned(),
        },
    )
    .unwrap();
    assert_eq!(geaendert.herkunft, herkunft);
    assert_eq!(geaendert.importbericht, altbestand.importbericht);
    let geaendertes_dokument = Heldendatei::aus_hld_altbestand(geaendert.clone());
    let zweite_speicherung =
        speichere_heldendatei_atomar(&pfad, &geaendertes_dokument, Some(&geladen.fingerabdruck))
            .unwrap();
    assert!(zweite_speicherung.sicherung_angelegt);
    assert_eq!(fs::read(sicherungspfad(&pfad)).unwrap(), erste_bytes);
    let erneut = lade_heldendatei_von_pfad(&pfad).unwrap();
    assert_eq!(erneut.geladen.dokument.hld_altbestand(), Some(&geaendert));
}
