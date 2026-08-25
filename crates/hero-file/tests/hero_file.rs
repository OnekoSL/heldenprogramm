use heldenprogramm_domain::{Heldenentwurf, Regelprofil, RegelprofilId, Regelversion};
use heldenprogramm_hero_file::{
    lade_heldendatei, serialisiere_heldendatei, Heldendatei, Heldendateifehler, Migrationsschritt,
    Regelpaketfeld, Regelpaketreferenz,
};
use heldenprogramm_rule_data::{
    Pruefsummenalgorithmus, Regelpaketeintragsanzahlen, Regelpaketformatversion,
    Regelpaketmanifest, Regelpaketpruefsumme, Regelpaketversion, Schemaversion, Sha256Pruefsumme,
};

const AKTUELL: &[u8] = include_bytes!("fixtures/aktuell-v1.held.json");
const ALT: &[u8] = include_bytes!("fixtures/alt-v0.held.json");
const ZUKUENFTIG: &[u8] = include_bytes!("fixtures/zukuenftig-v2.held.json");
const BESCHAEDIGT: &[u8] = include_bytes!("fixtures/beschaedigt.held.json");

fn manifest() -> Regelpaketmanifest {
    Regelpaketmanifest {
        format_version: Regelpaketformatversion::V1,
        regelversion: Regelversion::neu("dsa-4.1-wdh3").unwrap(),
        paket_version: Regelpaketversion::neu("0.1.0-alpha.0").unwrap(),
        schema_version: Schemaversion::V1,
        eintragsanzahlen: Regelpaketeintragsanzahlen {
            rasse: 0,
            rassenvariante: 0,
            kultur: 0,
            kulturvariante: 0,
            profession: 0,
            professionsvariante: 0,
            merkmal: 0,
            sonderfertigkeit: 0,
        },
        pruefsumme: Regelpaketpruefsumme {
            algorithmus: Pruefsummenalgorithmus::Sha256,
            wert: Sha256Pruefsumme::neu("0".repeat(64)).unwrap(),
        },
    }
}

fn neuer_held(regelversion: &str) -> Heldenentwurf {
    Heldenentwurf::neu(
        Regelversion::neu(regelversion).unwrap(),
        Regelprofil {
            id: RegelprofilId::neu("standard").unwrap(),
            standardregeln_aktiv: true,
            optionale_regeln: Default::default(),
            spielleiterentscheidungen: Default::default(),
        },
    )
}

#[test]
fn laedt_und_serialisiert_v1_bytegleich() {
    let original = AKTUELL.to_vec();
    let geladen = lade_heldendatei(&original).unwrap();

    assert!(geladen.migrationen.is_empty());
    assert_eq!(geladen.dokument.format_version.wert(), 1);
    assert_eq!(geladen.dokument.heldenentwurf.konzept, None);
    assert!(geladen.dokument.heldenentwurf.sonderfertigkeiten.is_empty());
    assert_eq!(
        serialisiere_heldendatei(&geladen.dokument).unwrap(),
        AKTUELL
    );
    assert_eq!(
        serialisiere_heldendatei(&geladen.dokument).unwrap(),
        AKTUELL
    );
    assert_eq!(original, AKTUELL);
}

#[test]
fn migriert_v0_verlustfrei_auf_v1() {
    let original = ALT.to_vec();
    let alt = lade_heldendatei(&original).unwrap();
    let aktuell = lade_heldendatei(AKTUELL).unwrap();

    assert_eq!(alt.migrationen, vec![Migrationsschritt { von: 0, nach: 1 }]);
    assert_eq!(alt.dokument, aktuell.dokument);
    assert_eq!(serialisiere_heldendatei(&alt.dokument).unwrap(), AKTUELL);
    assert_eq!(original, ALT);
}

#[test]
fn unterscheidet_versionsfehler() {
    assert_eq!(
        lade_heldendatei(b"{}"),
        Err(Heldendateifehler::FehlendeFormatversion)
    );
    for input in [
        br#"{"format_version":"1"}"#.as_slice(),
        br#"{"format_version":-1}"#.as_slice(),
        br#"{"format_version":1.5}"#.as_slice(),
    ] {
        assert!(matches!(
            lade_heldendatei(input),
            Err(Heldendateifehler::UngueltigeFormatversion(_))
        ));
    }
    assert!(matches!(
        lade_heldendatei(ZUKUENFTIG),
        Err(Heldendateifehler::NichtUnterstuetzteFormatversion {
            gefunden: 2,
            aktuell: 1
        })
    ));
}

#[test]
fn unterscheidet_utf8_json_und_versionsstrukturfehler() {
    assert_eq!(
        lade_heldendatei(&[0xff, 0xfe]),
        Err(Heldendateifehler::UngueltigesUtf8)
    );
    let beschaedigt = BESCHAEDIGT.to_vec();
    assert!(matches!(
        lade_heldendatei(&beschaedigt),
        Err(Heldendateifehler::UngueltigesJson(_))
    ));
    assert_eq!(beschaedigt, BESCHAEDIGT);

    let ohne_biografie = String::from_utf8(AKTUELL.to_vec())
        .unwrap()
        .replace("    \"biografie\": null,\n", "");
    assert!(matches!(
        lade_heldendatei(ohne_biografie.as_bytes()),
        Err(Heldendateifehler::UngueltigeVersionsstruktur {
            format_version: 1,
            ..
        })
    ));
}

#[test]
fn lehnt_unbekannte_felder_auf_mehreren_ebenen_ab() {
    let source = String::from_utf8(AKTUELL.to_vec()).unwrap();
    for changed in [
        source.replacen(
            "  \"format_version\": 1,",
            "  \"format_version\": 1,\n  \"zusatz\": true,",
            1,
        ),
        source.replacen(
            "    \"id\": \"standard\",",
            "    \"id\": \"standard\",\n    \"zusatz\": true,",
            1,
        ),
        source.replacen(
            "    \"waehrung\": \"gp\",",
            "    \"waehrung\": \"gp\",\n    \"zusatz\": true,",
            1,
        ),
    ] {
        assert!(matches!(
            lade_heldendatei(changed.as_bytes()),
            Err(Heldendateifehler::UngueltigeVersionsstruktur {
                format_version: 1,
                ..
            })
        ));
    }
}

#[test]
fn lehnt_widerspruechliche_regelversionen_ab() {
    let source = String::from_utf8(AKTUELL.to_vec()).unwrap().replacen(
        "\"regelversion\": \"dsa-4.1-wdh3\"",
        "\"regelversion\": \"dsa-4.1-anders\"",
        1,
    );
    assert!(matches!(
        lade_heldendatei(source.as_bytes()),
        Err(Heldendateifehler::WiderspruechlicheRegelversion { .. })
    ));

    assert!(matches!(
        Heldendatei::neu(neuer_held("dsa-4.1-anders"), &manifest()),
        Err(Heldendateifehler::WiderspruechlicheRegelversion { .. })
    ));
}

#[test]
fn vergleicht_den_vollstaendigen_regelpaketfingerabdruck() {
    type Referenzmutation = (Regelpaketfeld, fn(&mut Regelpaketreferenz));

    let manifest = manifest();
    let reference = Regelpaketreferenz::aus_manifest(&manifest);
    assert_eq!(reference.pruefe_manifest(&manifest), Ok(()));

    let mutations: [Referenzmutation; 5] = [
        (Regelpaketfeld::FormatVersion, |value| {
            value.format_version = 2
        }),
        (Regelpaketfeld::Regelversion, |value| {
            value.regelversion = Regelversion::neu("dsa-4.1-anders").unwrap();
        }),
        (Regelpaketfeld::PaketVersion, |value| {
            value.paket_version = Regelpaketversion::neu("0.2.0").unwrap();
        }),
        (Regelpaketfeld::SchemaVersion, |value| {
            value.schema_version = 2
        }),
        (Regelpaketfeld::Pruefsumme, |value| {
            value.pruefsumme.wert = Sha256Pruefsumme::neu("f".repeat(64)).unwrap();
        }),
    ];
    for (expected, mutate) in mutations {
        let mut changed = reference.clone();
        mutate(&mut changed);
        let error = changed.pruefe_manifest(&manifest).unwrap_err();
        assert_eq!(error.felder, vec![expected]);
    }
}
