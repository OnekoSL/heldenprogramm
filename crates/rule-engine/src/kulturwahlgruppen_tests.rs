use super::*;

const VARIANTE: &str = "neutrale-kulturvariante";
fn id(s: &str) -> KatalogId {
    KatalogId::neu(s).unwrap()
}
fn vorbereitet() -> (Regelpaket, Heldenentwurf) {
    let mut p = paket();
    p.manifest.schema_version = Schemaversion::V29;
    p.referenzindex
        .kulturvariante
        .get_mut(&id(VARIANTE))
        .unwrap()
        .ursprungs_schema_version = Some(Schemaversion::V29);
    p.kataloge
        .kultur
        .get_mut(&id("neutrale-kultur"))
        .unwrap()
        .varianten
        .push(id(VARIANTE));
    let mut t = serde_json::to_value(&p.kataloge.fertigkeit[&id("neutrales-talent")]).unwrap();
    t["id"] = "zweites-talent".into();
    p.kataloge
        .fertigkeit
        .insert(id("zweites-talent"), serde_json::from_value(t).unwrap());
    let index = p.referenzindex.fertigkeit[&id("neutrales-talent")].clone();
    p.referenzindex
        .fertigkeit
        .insert(id("zweites-talent"), index);
    p.manifest.eintragsanzahlen.fertigkeit = p.kataloge.fertigkeit.len() as u32;
    p.kataloge.kulturvariante.get_mut(&id(VARIANTE)).unwrap().wahlgruppen = vec![serde_json::from_value(serde_json::json!({
        "id":"handwerk", "minimum":2, "maximum":2, "verschieden":true,
        "optionen":[{"status":"aufgeloest","katalogart":"fertigkeit","id":"neutrales-talent"},{"status":"aufgeloest","katalogart":"fertigkeit","id":"zweites-talent"}],
        "wert_je_wahl":{"typ":"ganzzahl","wert":1},"punktebudget":null,"maximum_pro_option":null,"ziel_muss_aktiv_sein":false
    })).unwrap()];
    let mut h = vollstaendiger_held(&p);
    h.auswahlen.as_mut().unwrap().kulturvarianten =
        vec![referenz(&p, Katalogart::Kulturvariante, VARIANTE)];
    (p, h)
}
fn wahl(p: &Regelpaket, talente: &[&str]) -> Paketwahl {
    Paketwahl {
        ursprung: referenz(p, Katalogart::Kulturvariante, VARIANTE),
        wahlgruppen_id: id("handwerk"),
        gewaehlt: talente
            .iter()
            .map(|t| referenz(p, Katalogart::Fertigkeit, t))
            .collect(),
        sonderfertigkeitsvariante: None,
        punkteverteilung: None,
    }
}
fn start(h: &Heldenentwurf) -> i32 {
    h.talente
        .as_ref()
        .and_then(|t| t.get(&id("neutrales-talent")))
        .and_then(|t| t.startwert_aus_paketen)
        .unwrap_or(0)
}

#[test]
fn kulturvariantenwahl_ist_additiv_atomisch_und_idempotent() {
    let (p, mut h) = vorbereitet();
    let ohne = werte_heldenentwurf_aus(&h, &p).unwrap();
    assert!(ohne
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str() == "KULTUR_WAHLGRUPPE_UNGUELTIG"));
    assert!(aktive_paketwahlgruppen(&h, &p)
        .iter()
        .any(|a| heldenreferenz_id(&a.ursprung) == Some(&id(VARIANTE))));
    h.auswahlen
        .as_mut()
        .unwrap()
        .paketwahlen
        .push(wahl(&p, &["neutrales-talent", "zweites-talent"]));
    let mit = werte_heldenentwurf_aus(&h, &p).unwrap();
    assert_eq!(start(&mit), start(&ohne) + 1);
    assert_eq!(
        mit.talente.as_ref().unwrap()[&id("zweites-talent")].startwert_aus_paketen,
        Some(1)
    );
    assert_eq!(
        serde_json::to_value(werte_heldenentwurf_aus(&mit, &p).unwrap()).unwrap(),
        serde_json::to_value(&mit).unwrap()
    );
    for ziele in [
        vec!["neutrales-talent"],
        vec!["neutrales-talent", "neutrales-talent"],
        vec!["neutrales-talent", "zweites-talent", "zweites-talent"],
    ] {
        let a = h.auswahlen.as_mut().unwrap();
        a.paketwahlen = vec![wahl(&p, &ziele)];
        let falsch = werte_heldenentwurf_aus(&h, &p).unwrap();
        assert_eq!(start(&falsch), start(&ohne));
        assert!(falsch
            .pruefergebnisse
            .iter()
            .any(|e| e.code.as_str() == "KULTUR_WAHLGRUPPE_UNGUELTIG"));
    }
}

#[test]
fn kulturvariantenwahl_prueft_ursprung_und_doppelte_eingaben() {
    let (p, mut h) = vorbereitet();
    let basis = start(&werte_heldenentwurf_aus(&h, &p).unwrap());
    let w = wahl(&p, &["neutrales-talent", "zweites-talent"]);
    for doppelt in [true, false] {
        let mut falsch = w.clone();
        if !doppelt {
            if let Katalogreferenz::Aufgeloest { katalogart, .. } = &mut falsch.ursprung {
                *katalogart = Katalogart::Kultur;
            }
        }
        h.auswahlen.as_mut().unwrap().paketwahlen = if doppelt {
            vec![w.clone(), falsch]
        } else {
            vec![falsch]
        };
        let neu = werte_heldenentwurf_aus(&h, &p).unwrap();
        assert_eq!(start(&neu), basis);
        assert!(neu
            .pruefergebnisse
            .iter()
            .any(|e| e.code.as_str() == "KULTUR_WAHLGRUPPE_UNGUELTIG"));
    }
}

#[test]
fn kulturvariantenwahl_entfaellt_bei_verlust_und_wird_ausdruecklich_bereinigt() {
    let (p, mut h) = vorbereitet();
    h.auswahlen
        .as_mut()
        .unwrap()
        .paketwahlen
        .push(wahl(&p, &["neutrales-talent", "zweites-talent"]));
    let mit = werte_heldenentwurf_aus(&h, &p).unwrap();
    h.auswahlen.as_mut().unwrap().kulturvarianten.clear();
    let ohne = werte_heldenentwurf_aus(&h, &p).unwrap();
    assert_eq!(start(&ohne), start(&mit) - 1);
    assert!(aktive_paketwahlgruppen(&ohne, &p)
        .iter()
        .all(|a| heldenreferenz_id(&a.ursprung) != Some(&id(VARIANTE))));
    assert_eq!(ohne.auswahlen.as_ref().unwrap().paketwahlen.len(), 1);
    let abgleich =
        gleiche_heldenentwurf_nach_aenderung_ab(&ohne, &p, Erstellungsschritt::Kultur).unwrap();
    assert!(abgleich
        .heldenentwurf
        .auswahlen
        .unwrap()
        .paketwahlen
        .is_empty());
    assert!(!abgleich.verworfene_folgeentscheidungen.is_empty());
    let mut fremd = h;
    fremd.auswahlen.as_mut().unwrap().kulturvarianten =
        vec![referenz(&p, Katalogart::Kulturvariante, VARIANTE)];
    fremd.auswahlen.as_mut().unwrap().kultur = None;
    assert!(aktive_paketwahlgruppen(&fremd, &p)
        .iter()
        .all(|a| heldenreferenz_id(&a.ursprung) != Some(&id(VARIANTE))));
}

#[test]
fn kulturvariantenwahl_benoetigt_schema_und_gueltige_definition() {
    let (p, h) = vorbereitet();
    assert!(kulturvarianten_wahlgruppen_gueltig(&p, &id(VARIANTE)));
    for fall in 0..6 {
        let mut falsch = p.clone();
        match fall {
            0 => falsch.manifest.schema_version = Schemaversion::V28,
            1 => {
                falsch
                    .referenzindex
                    .kulturvariante
                    .get_mut(&id(VARIANTE))
                    .unwrap()
                    .ursprungs_schema_version = Some(Schemaversion::V28)
            }
            2 => {
                let v = falsch
                    .kataloge
                    .kulturvariante
                    .get_mut(&id(VARIANTE))
                    .unwrap();
                v.wahlgruppen.push(v.wahlgruppen[0].clone());
            }
            3 => {
                falsch
                    .kataloge
                    .kulturvariante
                    .get_mut(&id(VARIANTE))
                    .unwrap()
                    .wahlgruppen[0]
                    .minimum = 3
            }
            4 => {
                falsch
                    .kataloge
                    .kulturvariante
                    .get_mut(&id(VARIANTE))
                    .unwrap()
                    .wahlgruppen[0]
                    .optionen[0] = RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Merkmal,
                    id: id("neutrales-merkmal"),
                }
            }
            _ => falsch
                .kataloge
                .kulturvariante
                .get_mut(&id(VARIANTE))
                .unwrap()
                .wahlgruppen[0]
                .ausschluss_wahlgruppen
                .insert(id("fremde-gruppe"))
                .then_some(())
                .unwrap(),
        }
        assert!(
            !kulturvarianten_wahlgruppen_gueltig(&falsch, &id(VARIANTE)),
            "{fall}"
        );
        assert!(pruefe_regeldaten(&falsch)
            .iter()
            .any(|e| e.code.as_str() == "KULTURVARIANTE_WAHLGRUPPEN_UNGUELTIG"));
        assert!(aktive_paketwahlgruppen(&h, &falsch)
            .iter()
            .all(|a| heldenreferenz_id(&a.ursprung) != Some(&id(VARIANTE))));
    }
    let alt = paket();
    let v = &alt.kataloge.kulturvariante[&id(VARIANTE)];
    assert!(v.wahlgruppen.is_empty());
    assert!(serde_json::to_value(v)
        .unwrap()
        .get("wahlgruppen")
        .is_none());
}
