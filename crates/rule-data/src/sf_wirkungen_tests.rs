use super::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

fn paketwert() -> Value {
    let mut paket: Value = serde_json::from_str(include_str!(
        "../../rule-engine/tests/fixtures/neutral.rulepack.json"
    ))
    .unwrap();
    paket["manifest"]["schema_version"] = json!(28);
    paket["referenzindex"]["sonderfertigkeit"]["neutrale-sonderfertigkeit"]
        ["ursprungs_schema_version"] = json!(28);
    paket["kataloge"]["fertigkeit"]["neutrales-talent"]["gruppe"] = json!("kampf");
    paket["kataloge"]["fertigkeit"]["neutrales-talent"]["probe"] =
        json!({"art":"kampftechnik","kampfart":"waffenloser-kampf"});
    let sf = &mut paket["kataloge"]["sonderfertigkeit"]["neutrale-sonderfertigkeit"];
    sf["wirkungen"] = json!([wirkung()]);
    sf["varianten"] = json!([{
        "id":"neutrale-auspraegung", "anzeig_name":"Neutrale Ausprägung",
        "voraussetzungen":[], "verbreitung":null,"kosten":null,
        "wirkungen":[wirkung()],"quelle":sf["quelle"].clone(),
    }]);
    paket
}

fn wirkung() -> Value {
    json!({"art":"waffenloser-stilbonus","talent":{"status":"aufgeloest","katalogart":"fertigkeit","id":"neutrales-talent"},"attacke":1,"parade":1})
}

fn signiert(mut wert: Value) -> Vec<u8> {
    wert["manifest"]
        .as_object_mut()
        .unwrap()
        .remove("pruefsumme");
    let hash = format!(
        "{:x}",
        Sha256::digest(serde_json_canonicalizer::to_vec(&wert).unwrap())
    );
    wert["manifest"]["pruefsumme"] = json!({"algorithmus":"sha256","wert":hash});
    serde_json::to_vec(&wert).unwrap()
}

fn akzeptiert(wert: Value) {
    let paket: Regelpaket = serde_json::from_value(wert.clone()).unwrap();
    assert!(
        pruefe_regeldaten(&paket).is_empty(),
        "{:?}",
        pruefe_regeldaten(&paket)
    );
    pruefe_regelpaket_bytes(&signiert(wert)).unwrap();
}

fn verworfen(wert: Value, code: &str) {
    let paket: Regelpaket = serde_json::from_value(wert.clone()).unwrap();
    assert!(pruefe_regeldaten(&paket)
        .iter()
        .any(|p| p.code.as_str() == code));
    assert!(matches!(
        pruefe_regelpaket_bytes(&signiert(wert)),
        Err(Regelpaketprueffehler::Regeldaten(_))
    ));
}

#[test]
fn stilbonus_und_variantenwirkungen_verlangen_paket_und_quelle_ab_schema_28() {
    akzeptiert(paketwert());
    for pfad in [
        "/manifest/schema_version",
        "/referenzindex/sonderfertigkeit/neutrale-sonderfertigkeit/ursprungs_schema_version",
    ] {
        let mut wert = paketwert();
        *wert.pointer_mut(pfad).unwrap() = json!(27);
        verworfen(wert, "SF_WAFFENLOSER_STILBONUS_UNGUELTIG");
    }
    let mut wert = paketwert();
    wert["referenzindex"]["sonderfertigkeit"]["neutrale-sonderfertigkeit"]
        .as_object_mut()
        .unwrap()
        .remove("ursprungs_schema_version");
    verworfen(wert, "SF_VARIANTENWIRKUNGEN_SCHEMA_UNGUELTIG");
    let mut wert = paketwert();
    wert["manifest"]["schema_version"] = json!(27);
    let sf = &mut wert["kataloge"]["sonderfertigkeit"]["neutrale-sonderfertigkeit"];
    sf["wirkungen"] = json!([]);
    sf["varianten"][0]["wirkungen"] = json!([{"art":"ausweichbonus","wert":1}]);
    verworfen(wert.clone(), "SF_VARIANTENWIRKUNGEN_SCHEMA_UNGUELTIG");
    wert["kataloge"]["sonderfertigkeit"]["neutrale-sonderfertigkeit"]["varianten"][0]
        ["wirkungen"] = json!([]);
    akzeptiert(wert.clone());
    let paket: Regelpaket = serde_json::from_value(wert).unwrap();
    assert!(
        serde_json::to_value(paket).unwrap()["kataloge"]["sonderfertigkeit"]
            ["neutrale-sonderfertigkeit"]["varianten"][0]
            .get("wirkungen")
            .is_none()
    );
}

#[test]
fn stilbonus_verlangt_aufgeloestes_waffenloses_talent_und_begrenzte_positive_werte() {
    for pfad in [
        "/kataloge/sonderfertigkeit/neutrale-sonderfertigkeit/wirkungen/0",
        "/kataloge/sonderfertigkeit/neutrale-sonderfertigkeit/varianten/0/wirkungen/0",
    ] {
        for (at, pa) in [(-1, 1), (1, -1), (3, 1), (1, 3), (0, 0)] {
            let mut wert = paketwert();
            wert.pointer_mut(pfad).unwrap()["attacke"] = json!(at);
            wert.pointer_mut(pfad).unwrap()["parade"] = json!(pa);
            verworfen(wert, "SF_WAFFENLOSER_STILBONUS_UNGUELTIG");
        }
        for ziel in [
            json!({"status":"aufgeloest","katalogart":"sonderfertigkeit","id":"neutrale-sonderfertigkeit"}),
            json!({"status":"aufgeloest","katalogart":"fertigkeit","id":"fehlt"}),
            json!({"status":"ausstehend","katalogart":"fertigkeit","erwartete_id":"neutrales-talent","anzeig_name":"Offen","grund":"katalogeintrag-fehlt"}),
        ] {
            let mut wert = paketwert();
            wert.pointer_mut(pfad).unwrap()["talent"] = ziel;
            verworfen(wert, "SF_WAFFENLOSER_STILBONUS_UNGUELTIG");
        }
    }
    for art in ["bewaffneter-nahkampf", "fernkampf", "reine-attacketechnik"] {
        let mut wert = paketwert();
        wert["kataloge"]["fertigkeit"]["neutrales-talent"]["probe"]["kampfart"] = json!(art);
        verworfen(wert, "SF_WAFFENLOSER_STILBONUS_UNGUELTIG");
    }
    let mut wert = paketwert();
    wert["kataloge"]["fertigkeit"]["neutrales-talent"]["gruppe"] = json!("koerperlich");
    verworfen(wert, "SF_WAFFENLOSER_STILBONUS_UNGUELTIG");
    for (at, pa) in [(0, 2), (2, 0), (2, 2)] {
        let mut wert = paketwert();
        wert["kataloge"]["sonderfertigkeit"]["neutrale-sonderfertigkeit"]["wirkungen"][0]
            ["attacke"] = json!(at);
        wert["kataloge"]["sonderfertigkeit"]["neutrale-sonderfertigkeit"]["wirkungen"][0]
            ["parade"] = json!(pa);
        akzeptiert(wert);
    }
}
