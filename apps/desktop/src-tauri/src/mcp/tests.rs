use super::*;
use crate::wizard::tests::initialisierte_sitzung;

fn lesen(v: &Verbindung, s: &WizardSitzung) -> Value {
    v.aufrufen(s, "held_lesen", json!({}))["structuredContent"].clone()
}

fn pruefen(v: &Verbindung, s: &WizardSitzung, rolle: &str) -> Value {
    v.aufrufen(s, "aenderung_pruefen", json!({
        "basisrevision": lesen(v, s)["snapshot"]["sitzungsrevision"],
        "aenderung": { "schritt": "konzept", "rolle": rolle, "notizen": null, "geschlecht": "divers" }
    }))
}

fn uebernehmen(v: &Verbindung, s: &WizardSitzung, pruefung: &Value) -> Value {
    v.aufrufen(
        s,
        "aenderung_uebernehmen",
        json!({ "pruefung_id": pruefung["structuredContent"]["pruefung_id"] }),
    )
}

#[test]
fn mcp_vorschau_ist_rein_und_uebernahme_entspricht_der_pruefung() {
    let (v, s) = (Verbindung::default(), initialisierte_sitzung());
    let vorher = lesen(&v, &s);
    let pruefung = pruefen(&v, &s, "MCP-Prüfheld");
    assert_eq!(pruefung["isError"], false);
    assert_eq!(lesen(&v, &s), vorher);
    let uebernahme = uebernehmen(&v, &s, &pruefung);
    assert_eq!(uebernahme["isError"], false);
    let nachher = lesen(&v, &s);
    assert_eq!(
        nachher["snapshot"]["heldenentwurf"],
        pruefung["structuredContent"]["snapshot"]["heldenentwurf"]
    );
    assert_ne!(
        nachher["snapshot"]["sitzungsrevision"],
        vorher["snapshot"]["sitzungsrevision"]
    );
    assert_eq!(nachher["datei"]["ungespeichert"], true);
    assert_eq!(nachher["datei"]["gebunden"], false);
    assert_eq!(uebernehmen(&v, &s, &pruefung)["isError"], true);
    assert_eq!(lesen(&v, &s), nachher);
}

#[test]
fn mcp_uebernahme_verwirft_keine_zwischenzeitliche_ui_aenderung() {
    let (v, s) = (Verbindung::default(), initialisierte_sitzung());
    let alte_pruefung = pruefen(&v, &s, "Alter Vorschlag");
    let andere_pruefung = pruefen(&v, &s, "Aktueller Held");
    assert_eq!(uebernehmen(&v, &s, &andere_pruefung)["isError"], false);
    let vorher = lesen(&v, &s);
    let fehler = uebernehmen(&v, &s, &alte_pruefung);
    assert_eq!(
        fehler["structuredContent"]["fehler"]["code"],
        "veraltete-revision"
    );
    assert_eq!(lesen(&v, &s), vorher);
    let veraltet = v.aufrufen(
        &s,
        "aenderung_pruefen",
        json!({
            "basisrevision": alte_pruefung["structuredContent"]["basisrevision"],
            "aenderung": { "schritt": "ausruestung" }
        }),
    );
    assert_eq!(veraltet["isError"], true);
    assert_eq!(lesen(&v, &s), vorher);
}

#[test]
fn mcp_strikte_eingaben_und_fehlende_sitzung_veraendern_nichts() {
    let (v, s) = (Verbindung::default(), initialisierte_sitzung());
    let vorher = lesen(&v, &s);
    for (name, argumente) in [
        ("held_speichern", json!({})),
        ("held_lesen", json!({ "pfad": "fremd.held.json" })),
        (
            "aenderung_uebernehmen",
            json!({ "pruefung_id": "erfunden" }),
        ),
        (
            "aenderung_pruefen",
            json!({ "basisrevision": "1", "aenderung": {"schritt":"frei", "wert":42} }),
        ),
        (
            "aenderung_pruefen",
            json!({ "basisrevision": vorher["snapshot"]["sitzungsrevision"], "aenderung": {"schritt":"konzept", "rolle":"", "geschlecht":"divers", "unerwartet":true} }),
        ),
    ] {
        assert_eq!(v.aufrufen(&s, name, argumente)["isError"], true);
        assert_eq!(lesen(&v, &s), vorher);
    }
    assert_eq!(
        v.aufrufen(&WizardSitzung::default(), "held_lesen", json!({}))["isError"],
        true
    );
}

#[test]
fn mcp_pruefungsspeicher_ist_begrenzt() {
    let (v, s) = (Verbindung::default(), initialisierte_sitzung());
    let erste = pruefen(&v, &s, "Erste");
    for _ in 0..MAX_PRUEFUNGEN {
        pruefen(&v, &s, "Weitere");
    }
    assert_eq!(v.pruefungen.lock().unwrap().len(), MAX_PRUEFUNGEN);
    assert_eq!(uebernehmen(&v, &s, &erste)["isError"], true);
}

#[test]
fn mcp_parallele_uebernahmen_sind_einmalig() {
    let (v, s) = (Verbindung::default(), initialisierte_sitzung());
    let p = pruefen(&v, &s, "Nur einmal");
    thread::scope(|scope| {
        let a = scope.spawn(|| uebernehmen(&v, &s, &p));
        let b = scope.spawn(|| uebernehmen(&v, &s, &p));
        assert_ne!(a.join().unwrap()["isError"], b.join().unwrap()["isError"]);
    });
}

fn netzanfrage(bytes: Vec<u8>, verbindung: Verbindung) -> Value {
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
    let adresse = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        verbindung_bearbeiten(
            stream,
            "richtig",
            &verbindung,
            |_| json!({ "berechtigt": true }),
        )
        .unwrap();
    });
    let mut client = TcpStream::connect(adresse).unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    client.write_all(&bytes).unwrap();
    client.shutdown(std::net::Shutdown::Write).unwrap();
    let mut antwort = Vec::new();
    client.read_to_end(&mut antwort).unwrap();
    server.join().unwrap();
    serde_json::from_slice(&antwort).unwrap()
}

#[test]
fn mcp_lokale_verbindung_prueft_token_widerruf_und_groesse() {
    let request =
        |token| format!("{}\n", json!({ "token": token, "methode": "werkzeuge" })).into_bytes();
    assert_eq!(
        netzanfrage(request("falsch"), Verbindung::default())["isError"],
        true
    );
    assert_eq!(
        netzanfrage(request("richtig"), Verbindung::default())["berechtigt"],
        true
    );
    let beendet = Verbindung::default();
    beendet.beendet.store(true, Ordering::Release);
    assert_eq!(netzanfrage(request("richtig"), beendet)["isError"], true);

    let mut grenzanfrage = request("richtig");
    grenzanfrage.pop();
    grenzanfrage.resize(MAX_REQUEST_BYTES as usize - 1, b' ');
    grenzanfrage.push(b'\n');
    assert_eq!(
        netzanfrage(grenzanfrage, Verbindung::default())["berechtigt"],
        true
    );
    for ueberhang in [1, 2, 8192] {
        assert_eq!(
            netzanfrage(
                vec![b' '; MAX_REQUEST_BYTES as usize + ueberhang],
                Verbindung::default()
            )["isError"],
            true
        );
    }
}
