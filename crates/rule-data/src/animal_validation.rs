//! Invariants for catalogue descriptions, not evaluation of an individual animal.
use std::collections::{BTreeMap, BTreeSet};

use heldenprogramm_domain::{KatalogId, Katalogart, Quellenreferenz};
use serde::Serialize;
use serde_json::Value;

use crate::{validation::problem, *};

const INTERNAL: &[&str] = &[
    "tier",
    "tierausbildung",
    "tierfaehigkeit",
    "vertrautenprofil",
    "tierregel",
];

pub(crate) fn pruefe_tierkataloge(paket: &Regelpaket, probleme: &mut Vec<Regeldatenproblem>) {
    for (id, e) in &paket.kataloge.tier {
        let p = format!("/kataloge/tier/{}", id.as_str());
        pruefe_eintrag(id, e, &p, &e.quelle, paket, probleme);
        pruefe_werte(&e.werte, &format!("{p}/werte"), &e.quelle, probleme);
        erwartete_art(
            e.basisprofil.iter(),
            Katalogart::Tier,
            &p,
            &e.quelle,
            probleme,
        );
        erwartete_art(
            e.ausbildungen.iter(),
            Katalogart::Tierausbildung,
            &p,
            &e.quelle,
            probleme,
        );
        let mut beschraenkte_ausbildungen = BTreeSet::new();
        for b in &e.ausbildungsbeschraenkungen {
            erwartete_art(
                [&b.ausbildung],
                Katalogart::Tierausbildung,
                &p,
                &e.quelle,
                probleme,
            );
            let identitaet =
                serde_json::to_string(&b.ausbildung).expect("catalogue reference serializes");
            let enthalten = e.ausbildungen.contains(&b.ausbildung);
            if !beschraenkte_ausbildungen.insert(identitaet)
                || b.bedingungen.is_empty()
                || matches!(b.art, Tierausbildungsbeschraenkungsart::Bedingt) != enthalten
            {
                problem(probleme, "TIER_AUSBILDUNGSZUGANG_WIDERSPRUECHLICH", &p, &e.quelle,
                    "Bedingte Ausbildung benötigt eine passende Zulassung und belegte Bedingungen; ausgeschlossene Ausbildung darf nicht zugleich zugelassen sein. Beschränkungen sind eindeutig.");
            }
        }
        erwartete_art(
            e.faehigkeiten.iter().map(|f| &f.faehigkeit),
            Katalogart::Tierfaehigkeit,
            &p,
            &e.quelle,
            probleme,
        );
    }
    for (id, e) in &paket.kataloge.vertrautenprofil {
        let p = format!("/kataloge/vertrautenprofil/{}", id.as_str());
        pruefe_eintrag(id, e, &p, &e.quelle, paket, probleme);
        pruefe_werte(&e.werte, &format!("{p}/werte"), &e.quelle, probleme);
        pruefe_zugang(&e.zugang, &p, &e.quelle, probleme);
        if e.bindungsart != Tierbindungsart::MagischerVertrauter
            || e.faehigkeitsausfuehrender != Tierausfuehrender::Tier
        {
            problem(probleme, "TIER_VERTRAUTENBINDUNG_UNGUELTIG", &p, &e.quelle,
                "Ein Vertrautenprofil beschreibt magische Vertrautenbindung mit dem Tier als Ausführendem seiner Fähigkeiten; gewöhnliche und elfische Tierbegleiter erhalten dadurch keine Vertrautenmagie.");
        }
        erwartete_art([&e.bindung], Katalogart::Ritual, &p, &e.quelle, probleme);
        erwartete_art(
            [&e.kenntnis],
            Katalogart::Fertigkeit,
            &p,
            &e.quelle,
            probleme,
        );
        erwartete_art(
            e.generierung.iter().chain(&e.entwicklung),
            Katalogart::Tierregel,
            &p,
            &e.quelle,
            probleme,
        );
        for (eigenschaft, maximum) in &e.generierungsmaxima {
            match (e.werte.eigenschaften.get(eigenschaft), maximum) {
                (Some(Tierregelwert::Fest { wert: start, einheit: a, .. }), Tierregelwert::Fest { wert: max, einheit: b, .. }) if start <= max && a == b => {}
                _ => problem(probleme, "TIER_GENERIERUNGSMAXIMUM_UNGUELTIG", &format!("{p}/generierungsmaxima"), &e.quelle,
                    "Ein Generierungsmaximum benötigt einen festen Startwert mit gleicher Einheit und darf diesen nicht unterschreiten."),
            }
        }
    }
    for (id, e) in &paket.kataloge.tierausbildung {
        let p = format!("/kataloge/tierausbildung/{}", id.as_str());
        pruefe_eintrag(id, e, &p, &e.quelle, paket, probleme);
        pruefe_zugang(&e.zugang, &p, &e.quelle, probleme);
        for wahl in &e.wahlaenderungen {
            if wahl.anzahl == 0 || usize::from(wahl.anzahl) > wahl.optionen.len() {
                problem(probleme, "TIER_AENDERUNGSAUSWAHL_UNGUELTIG", &format!("{p}/wahlaenderungen"), &e.quelle,
                    "Eine Änderungsauswahl muss mindestens eine und höchstens die Zahl der vorhandenen Optionen verlangen.");
            }
        }
        erwartete_art(
            e.vorausbildungen.iter().chain(&e.ersetzt),
            Katalogart::Tierausbildung,
            &p,
            &e.quelle,
            probleme,
        );
        erwartete_art(
            e.faehigkeiten.iter(),
            Katalogart::Tierfaehigkeit,
            &p,
            &e.quelle,
            probleme,
        );
        erwartete_art(
            e.proben.iter().map(|probe| &probe.fertigkeit),
            Katalogart::Fertigkeit,
            &p,
            &e.quelle,
            probleme,
        );
        if e.ersetzt.iter().any(|r| e.vorausbildungen.contains(r)) {
            problem(probleme, "TIER_AUSBILDUNG_WIDERSPRUCH", &p, &e.quelle,
                "Eine ersetzte Ausbildung darf nicht gleichzeitig als vorausgesetzter Ausbildungsaufsatz angerechnet werden.");
        }
    }
    for (id, e) in &paket.kataloge.tierfaehigkeit {
        let p = format!("/kataloge/tierfaehigkeit/{}", id.as_str());
        pruefe_eintrag(id, e, &p, &e.quelle, paket, probleme);
        pruefe_zugang(&e.zugang, &p, &e.quelle, probleme);
    }
    for (id, e) in &paket.kataloge.tierregel {
        let p = format!("/kataloge/tierregel/{}", id.as_str());
        pruefe_eintrag(id, e, &p, &e.quelle, paket, probleme);
        erwartete_art(
            e.abhaengigkeiten.iter(),
            Katalogart::Tierregel,
            &p,
            &e.quelle,
            probleme,
        );
    }
    // Only dependency edges are acyclic. Descriptive links may be reciprocal.
    let mut graph = BTreeMap::new();
    for (id, e) in &paket.kataloge.tier {
        graph.insert(
            format!("tier/{}", id.as_str()),
            (e.basisprofil.iter().filter_map(ziel).collect(), &e.quelle),
        );
    }
    for (id, e) in &paket.kataloge.tierausbildung {
        graph.insert(
            format!("tierausbildung/{}", id.as_str()),
            (
                e.vorausbildungen
                    .iter()
                    .chain(&e.ersetzt)
                    .filter_map(ziel)
                    .collect(),
                &e.quelle,
            ),
        );
    }
    for (id, e) in &paket.kataloge.tierregel {
        graph.insert(
            format!("tierregel/{}", id.as_str()),
            (
                e.abhaengigkeiten.iter().filter_map(ziel).collect(),
                &e.quelle,
            ),
        );
    }
    let mut fertig = BTreeSet::new();
    for id in graph.keys() {
        pruefe_zyklus(id, &graph, &mut BTreeSet::new(), &mut fertig, probleme);
    }
}

fn ziel(r: &RegeldatenKatalogreferenz) -> Option<String> {
    match r {
        RegeldatenKatalogreferenz::Aufgeloest { katalogart, id } => Some(format!(
            "{}/{}",
            serde_json::to_value(katalogart).ok()?.as_str()?,
            id.as_str()
        )),
        _ => None,
    }
}

type Graph<'a> = BTreeMap<String, (Vec<String>, &'a Quellenreferenz)>;
fn pruefe_zyklus(
    id: &str,
    graph: &Graph<'_>,
    aktiv: &mut BTreeSet<String>,
    fertig: &mut BTreeSet<String>,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    if fertig.contains(id) {
        return;
    }
    let Some((kanten, quelle)) = graph.get(id) else {
        return;
    };
    if !aktiv.insert(id.into()) {
        problem(probleme, "TIER_ABHAENGIGKEITSZYKLUS", &format!("/kataloge/{id}"), quelle, "Tierprofile, Ausbildungen und gemeinsame Regeln dürfen keine zyklischen Abhängigkeiten haben.");
        return;
    }
    for kante in kanten {
        pruefe_zyklus(kante, graph, aktiv, fertig, probleme);
    }
    aktiv.remove(id);
    fertig.insert(id.into());
}

fn erwartete_art<'a>(
    refs: impl IntoIterator<Item = &'a RegeldatenKatalogreferenz>,
    art: Katalogart,
    p: &str,
    q: &Quellenreferenz,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    for r in refs {
        let (RegeldatenKatalogreferenz::Aufgeloest { katalogart, .. }
        | RegeldatenKatalogreferenz::Ausstehend { katalogart, .. }) = r;
        if *katalogart != art {
            problem(
                probleme,
                "TIER_REFERENZART_UNGUELTIG",
                p,
                q,
                "Die Referenz gehört nicht zur für dieses Feld vorgesehenen Katalogart.",
            );
        }
    }
}

fn pruefe_zugang(
    z: &Tierzugang,
    p: &str,
    q: &Quellenreferenz,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    erwartete_art(z.tiere.iter(), Katalogart::Tier, p, q, probleme);
    erwartete_art(z.traditionen.iter(), Katalogart::Tradition, p, q, probleme);
    if z.tiere.is_empty() && z.beschraenkungen.is_empty() {
        problem(probleme, "TIER_ZUGANG_LEER", p, q, "Ein Zugang benötigt konkrete Tierprofile oder eine quellenbelegte Beschreibung seines Geltungsbereichs.");
    }
}

fn pruefe_eintrag<T: Serialize>(
    id: &KatalogId,
    e: &T,
    p: &str,
    q: &Quellenreferenz,
    paket: &Regelpaket,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    let v = serde_json::to_value(e).expect("serialisierbarer Tiervertrag");
    if v["id"].as_str() != Some(id.as_str()) {
        problem(
            probleme,
            "TIER_ID_WIDERSPRUCH",
            p,
            q,
            "Eintrags-ID und Katalogschlüssel müssen übereinstimmen.",
        );
    }
    let mut gaps = BTreeSet::new();
    for gap in v["offene_angaben"].as_array().expect("typisierte Liste") {
        let feld = gap["feld"].as_str().expect("typisierter Feldpfad");
        if !feld.starts_with('/')
            || !gaps.insert(feld.to_owned())
            || v.pointer(feld).is_none_or(|w| {
                w.get("art").is_none_or(|a| a != "ungeklaert")
                    && !w.as_array().is_some_and(Vec::is_empty)
                    && !w.as_object().is_some_and(serde_json::Map::is_empty)
            })
        {
            problem(
                probleme,
                "TIER_QUELLENLUECKE_UNGUELTIG",
                &format!("{p}/offene_angaben"),
                q,
                "Offene Angaben benötigen einen eindeutigen Feldpfad zu einem ungeklärten Wert oder einer mangels Quelle leeren Sammlung.",
            );
        }
    }
    besuche(&v, "", p, q, paket, &gaps, probleme);
}

fn besuche(
    v: &Value,
    lokal: &str,
    p: &str,
    q: &Quellenreferenz,
    paket: &Regelpaket,
    gaps: &BTreeSet<String>,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    let pfad = format!("{p}{lokal}");
    match v {
        Value::Object(o) => {
            if let Some(beleg) = o.get("quelle").filter(|v| !v.is_null()) {
                let beleg: Quellenreferenz =
                    serde_json::from_value(beleg.clone()).expect("typisierte Quelle");
                if beleg.pdf_seiten.is_empty()
                    || (beleg.buchseiten.is_empty()
                        && beleg.hinweis.as_ref().is_none_or(|s| s.trim().is_empty()))
                    || beleg
                        .buchseiten
                        .iter()
                        .chain(&beleg.pdf_seiten)
                        .any(|s| s.von == 0 || s.von > s.bis)
                {
                    problem(probleme, "TIER_QUELLE_UNGUELTIG", &pfad, &beleg, "Tierdaten benötigen gültige positive Seitenbelege; unpaginierte Quellen einen Hinweis.");
                }
            }
            for feld in ["text", "anzeig_name", "ausdruck"] {
                if o.get(feld)
                    .is_some_and(|v| v.as_str().is_none_or(|s| s.trim().is_empty()))
                {
                    problem(
                        probleme,
                        "TIER_TEXT_LEER",
                        &pfad,
                        q,
                        "Namen, Formeln und Kurzregeln dürfen nicht leer sein.",
                    );
                }
            }
            if o.contains_key("status") && o.contains_key("katalogart") {
                let r: RegeldatenKatalogreferenz =
                    serde_json::from_value(v.clone()).expect("typisierte Referenz");
                match &r {
                    RegeldatenKatalogreferenz::Aufgeloest { katalogart, id } => {
                        if !crate::ritual_validation::referenzziel_vorhanden(*katalogart, id, paket)
                        {
                            problem(
                                probleme,
                                "TIER_REFERENZ_FEHLT",
                                &pfad,
                                q,
                                "Das referenzierte Katalogziel fehlt im Laufzeitpaket.",
                            );
                        }
                    }
                    RegeldatenKatalogreferenz::Ausstehend {
                        katalogart,
                        erwartete_id,
                        detail,
                        quelle,
                        ..
                    } => {
                        if INTERNAL.contains(&v["katalogart"].as_str().unwrap_or_default())
                            || erwartete_id.is_none()
                            || quelle.is_none()
                            || detail.as_ref().is_none_or(|s| s.trim().is_empty())
                            || erwartete_id.as_ref().is_some_and(|id| {
                                crate::ritual_validation::referenzziel_vorhanden(
                                    *katalogart,
                                    id,
                                    paket,
                                )
                            })
                        {
                            problem(probleme, "TIER_REFERENZ_UNAUFGELOEST", &pfad, q, "Interne Tierverweise müssen aufgelöst sein; offene Fremdverweise benötigen konkrete ID, Beleg und Begründung.");
                        }
                    }
                }
            }
            match o.get("art").and_then(Value::as_str) {
                Some("fest") if o.contains_key("einheit") => {
                    if o["wert"].as_f64().is_none_or(|v| !v.is_finite()) {
                        problem(
                            probleme,
                            "TIER_WERT_UNGUELTIG",
                            &pfad,
                            q,
                            "Feste Werte müssen endlich sein.",
                        );
                    }
                }
                Some("intervall") if o.contains_key("einheit") => {
                    if !matches!((o["minimum"].as_f64(), o["maximum"].as_f64()), (Some(a),Some(b)) if a.is_finite() && b.is_finite() && a <= b)
                    {
                        problem(
                            probleme,
                            "TIER_INTERVALL_UNGUELTIG",
                            &pfad,
                            q,
                            "Ein Intervall benötigt endliche, geordnete Grenzen.",
                        );
                    }
                }
                Some("wuerfel") if o.contains_key("einheit") => {
                    if o["anzahl"].as_u64().unwrap_or(0) == 0
                        || o["seiten"].as_u64().unwrap_or(0) < 2
                    {
                        problem(probleme, "TIER_WUERFEL_UNGUELTIG", &pfad, q, "Ein Würfelausdruck benötigt mindestens einen Würfel mit mindestens zwei Seiten.");
                    }
                }
                Some("ungeklaert") if !gaps.contains(lokal) => problem(
                    probleme,
                    "TIER_QUELLENLUECKE_FEHLT",
                    &pfad,
                    q,
                    "Ein ungeklärter Wert benötigt eine feldbezogene Quellenlücke.",
                ),
                _ => {}
            }
            for (key, value) in o {
                besuche(
                    value,
                    &format!("{lokal}/{}", key.replace('~', "~0").replace('/', "~1")),
                    p,
                    q,
                    paket,
                    gaps,
                    probleme,
                );
            }
        }
        Value::Array(a) => {
            let mut ids = BTreeSet::new();
            for (i, v) in a.iter().enumerate() {
                if let Some(id) = v.get("id").and_then(Value::as_str) {
                    if !ids.insert(id) {
                        problem(probleme, "TIER_DOPPELTE_ID", &pfad, q, "Varianten und Angriffe benötigen innerhalb ihrer Liste eindeutige IDs.");
                    }
                }
                besuche(v, &format!("{lokal}/{i}"), p, q, paket, gaps, probleme);
            }
        }
        _ => {}
    }
}

fn einheit(w: &Tierregelwert) -> Option<Tiereinheit> {
    match w {
        Tierregelwert::Fest { einheit, .. }
        | Tierregelwert::Intervall { einheit, .. }
        | Tierregelwert::Wuerfel { einheit, .. }
        | Tierregelwert::Formel { einheit, .. } => Some(*einheit),
        _ => None,
    }
}

fn pruefe_einheit(
    w: &Tierregelwert,
    erlaubt: &[Tiereinheit],
    p: &str,
    q: &Quellenreferenz,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    if einheit(w).is_some_and(|e| !erlaubt.contains(&e)) {
        problem(probleme, "TIER_EINHEIT_UNGUELTIG", p, q, "Die Einheit passt nicht zum fachlichen Wert; Ressourcenpunkte, Zeit und Gewicht bleiben getrennt.");
    }
}

fn pruefe_werte(
    w: &Tierprofilwerte,
    p: &str,
    q: &Quellenreferenz,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    use Tiereinheit::*;
    for (feld, wert, einheiten) in [
        ("lebensenergie", &w.lebensenergie, &[Lep][..]),
        ("astralenergie", &w.astralenergie, &[Asp][..]),
        ("ausdauerpunkte", &w.ausdauerpunkte, &[Aup][..]),
        ("tragkraft", &w.tragkraft, &[Stein, Unzen][..]),
        ("zugkraft", &w.zugkraft, &[Stein, Unzen][..]),
    ] {
        pruefe_einheit(wert, einheiten, &format!("{p}/{feld}"), q, probleme);
    }
    let mut modi = BTreeSet::new();
    for (i, b) in w.bewegung.iter().enumerate() {
        let p = format!("{p}/bewegung/{i}");
        if !modi.insert((b.art, b.gangart)) {
            problem(
                probleme,
                "TIER_BEWEGUNG_DOPPELT",
                &p,
                q,
                "Eine Bewegungsart mit derselben Gangart darf nur einmal angegeben werden.",
            );
        }
        pruefe_einheit(
            &b.geschwindigkeit,
            &[SchrittProSekunde, MeilenProStunde],
            &format!("{p}/geschwindigkeit"),
            q,
            probleme,
        );
        pruefe_einheit(
            &b.ausdauerzeit,
            &[Aktionen, Kampfrunden, Spielrunden, Minuten, Stunden],
            &format!("{p}/ausdauerzeit"),
            q,
            probleme,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn wert() -> Value {
        serde_json::from_str(include_str!(
            "../../rule-engine/tests/fixtures/neutral.rulepack.json"
        ))
        .unwrap()
    }
    fn pruefen(aendern: impl FnOnce(&mut Value)) -> Vec<Regeldatenproblem> {
        let mut v = wert();
        aendern(&mut v);
        pruefe_regeldaten(&serde_json::from_value(v).unwrap())
    }
    fn hat(aendern: impl FnOnce(&mut Value), code: &str) {
        let probleme = pruefen(aendern);
        assert!(
            probleme.iter().any(|p| p.code.as_str() == code),
            "{probleme:#?}"
        );
    }

    #[test]
    fn tier_neutrale_null_negative_lo_mehrere_angriffe_und_geteilte_mr_sind_gueltig() {
        assert!(pruefen(|_| {}).is_empty());
        let p: Regelpaket = serde_json::from_value(wert()).unwrap();
        let tier = &p.kataloge.tier[&KatalogId::neu("neutrales-tier").unwrap()];
        assert!(matches!(
            tier.werte.eigenschaften[&RegelEigenschaft::Mu],
            Tierregelwert::Fest { wert: 0.0, .. }
        ));
        assert!(matches!(
            tier.werte.loyalitaet.start,
            Tierregelwert::Fest { wert: -2.0, .. }
        ));
        assert!(matches!(
            tier.werte.astralenergie,
            Tierregelwert::NichtAngegeben { .. }
        ));
        assert_eq!(tier.werte.angriffe.len(), 2);
        assert_eq!(tier.werte.bewegung.len(), 3);
        assert!(matches!(&tier.werte.magieresistenz,
            Tiermagieresistenz::Geteilt { geist, koerper } if geist != koerper));
    }

    #[test]
    fn tier_ausdauerzeit_ist_keine_ausdauerressource_und_gewicht_keine_geschwindigkeit() {
        hat(
            |v| {
                v["kataloge"]["tier"]["neutrales-tier"]["werte"]["ausdauerpunkte"] = v["kataloge"]
                    ["tier"]["neutrales-tier"]["werte"]["bewegung"][0]["ausdauerzeit"]
                    .clone()
            },
            "TIER_EINHEIT_UNGUELTIG",
        );
        hat(
            |v| {
                v["kataloge"]["tier"]["neutrales-tier"]["werte"]["tragkraft"]["einheit"] =
                    json!("schritt-pro-sekunde")
            },
            "TIER_EINHEIT_UNGUELTIG",
        );
    }

    #[test]
    fn tier_startwert_und_generierungsmaximum_sind_getrennt() {
        hat(
            |v| {
                v["kataloge"]["vertrautenprofil"]["neutrales-vertrautenprofil"]
                    ["generierungsmaxima"]["kk"]["wert"] = json!(2)
            },
            "TIER_GENERIERUNGSMAXIMUM_UNGUELTIG",
        );
        hat(
            |v| {
                v["kataloge"]["vertrautenprofil"]["neutrales-vertrautenprofil"]["werte"]
                    ["eigenschaften"]
                    .as_object_mut()
                    .unwrap()
                    .remove("kk")
                    .map(|_| ())
                    .unwrap()
            },
            "TIER_GENERIERUNGSMAXIMUM_UNGUELTIG",
        );
    }

    #[test]
    fn tier_aenderungsauswahl_ist_begrenzt_und_kein_doppelter_bonus() {
        let auswahl = |v: &mut Value| {
            let e = &mut v["kataloge"]["tierausbildung"]["neutrale-tierausbildung"];
            let mut zweite = e["aenderungen"][0].clone();
            zweite["wert"]["wert"] = json!(3);
            e["wahlaenderungen"] = json!([{
                "anzahl": 1, "optionen": [e["aenderungen"][0], zweite],
                "regel": {"text": "Eine der beiden Alternativen wählen.", "quelle": e["quelle"]}
            }]);
        };
        assert!(pruefen(auswahl).is_empty());
        for anzahl in [0, 3] {
            hat(
                |v| {
                    auswahl(v);
                    v["kataloge"]["tierausbildung"]["neutrale-tierausbildung"]["wahlaenderungen"]
                        [0]["anzahl"] = json!(anzahl);
                },
                "TIER_AENDERUNGSAUSWAHL_UNGUELTIG",
            );
        }
    }

    #[test]
    fn tier_bindungsart_und_ausfuehrender_uebertragen_keine_magie_auf_begleiter() {
        hat(
            |v| {
                v["kataloge"]["vertrautenprofil"]["neutrales-vertrautenprofil"]["bindungsart"] =
                    json!("elfischer-tierbegleiter")
            },
            "TIER_VERTRAUTENBINDUNG_UNGUELTIG",
        );
        hat(
            |v| {
                v["kataloge"]["vertrautenprofil"]["neutrales-vertrautenprofil"]
                    ["faehigkeitsausfuehrender"] = json!("held")
            },
            "TIER_VERTRAUTENBINDUNG_UNGUELTIG",
        );
    }

    #[test]
    fn tier_wuerfel_und_intervalle_benoetigen_sinnvolle_grenzen() {
        hat(
            |v| v["kataloge"]["tier"]["neutrales-tier"]["werte"]["initiative"]["anzahl"] = json!(0),
            "TIER_WUERFEL_UNGUELTIG",
        );
        hat(
            |v| v["kataloge"]["tier"]["neutrales-tier"]["masse"][0]["wert"]["minimum"] = json!(7),
            "TIER_INTERVALL_UNGUELTIG",
        );
    }

    #[test]
    fn tier_quellenluecke_benoetigt_den_konkreten_feldpfad() {
        let aendern = |v: &mut Value| {
            let e = &mut v["kataloge"]["tier"]["neutrales-tier"];
            e["werte"]["astralenergie"]["art"] = json!("ungeklaert");
        };
        hat(aendern, "TIER_QUELLENLUECKE_FEHLT");
        assert!(pruefen(|v| {
            aendern(v);
            let e = &mut v["kataloge"]["tier"]["neutrales-tier"];
            e["offene_angaben"] = json!([{"feld":"/werte/astralenergie","regel":e["werte"]["astralenergie"]["regel"]}]);
        }).is_empty());
        hat(
            |v| {
                aendern(v);
                let e = &mut v["kataloge"]["tier"]["neutrales-tier"];
                e["offene_angaben"] =
                    json!([{"feld":"/werte/fehlt","regel":e["werte"]["astralenergie"]["regel"]}]);
            },
            "TIER_QUELLENLUECKE_UNGUELTIG",
        );
    }

    #[test]
    fn tier_unbekannte_sammlung_benoetigt_einen_beleg_und_darf_keine_werte_enthalten() {
        let markieren = |v: &mut Value| {
            let e = &mut v["kataloge"]["tier"]["neutrales-tier"];
            e["offene_angaben"] = json!([{"feld":"/werte/angriffe","regel":{"text":"Die betreffende Quellenseite ist nicht verfügbar.","quelle":e["quelle"]}}]);
        };
        hat(markieren, "TIER_QUELLENLUECKE_UNGUELTIG");
        assert!(pruefen(|v| {
            markieren(v);
            v["kataloge"]["tier"]["neutrales-tier"]["werte"]["angriffe"] = json!([]);
        })
        .is_empty());
    }

    #[test]
    fn tier_interne_referenzen_zugang_und_zyklen_werden_geprueft() {
        hat(
            |v| {
                v["kataloge"]["tier"]["neutrales-tier"]["ausbildungen"][0]["id"] =
                    json!("fehlende-ausbildung")
            },
            "TIER_REFERENZ_FEHLT",
        );
        hat(
            |v| {
                v["kataloge"]["tierausbildung"]["neutrale-tierausbildung"]["zugang"]["tiere"][0] =
                    json!({"status":"aufgeloest","katalogart":"ritual","id":"neutrales-ritual"})
            },
            "TIER_REFERENZART_UNGUELTIG",
        );
        hat(
            |v| {
                v["kataloge"]["tier"]["neutrales-tier"]["basisprofil"] =
                    json!({"status":"aufgeloest","katalogart":"tier","id":"neutrales-tier"})
            },
            "TIER_ABHAENGIGKEITSZYKLUS",
        );
        hat(
            |v| {
                v["kataloge"]["tierregel"]["neutrale-tierregel"]["abhaengigkeiten"] = json!([{"status":"aufgeloest","katalogart":"tierregel","id":"neutrale-tierregel"}])
            },
            "TIER_ABHAENGIGKEITSZYKLUS",
        );
    }

    #[test]
    fn tier_ausbildungsverbote_und_bedingte_zugaenge_sind_widerspruchsfrei() {
        let bedingt = |v: &mut Value| {
            let e = &mut v["kataloge"]["tier"]["neutrales-tier"];
            e["ausbildungsbeschraenkungen"] = json!([{
                "ausbildung": e["ausbildungen"][0], "art": "bedingt",
                "bedingungen": [{"text": "Nur unter einer ausdrücklich dokumentierten Bedingung.", "quelle": e["quelle"]}]
            }]);
        };
        assert!(pruefen(bedingt).is_empty());
        hat(
            |v| {
                bedingt(v);
                v["kataloge"]["tier"]["neutrales-tier"]["ausbildungsbeschraenkungen"][0]["art"] =
                    json!("ausgeschlossen");
            },
            "TIER_AUSBILDUNGSZUGANG_WIDERSPRUECHLICH",
        );
        hat(
            |v| {
                bedingt(v);
                v["kataloge"]["tier"]["neutrales-tier"]["ausbildungen"] = json!([]);
            },
            "TIER_AUSBILDUNGSZUGANG_WIDERSPRUECHLICH",
        );
        assert!(pruefen(|v| {
            bedingt(v);
            let e = &mut v["kataloge"]["tier"]["neutrales-tier"];
            e["ausbildungen"] = json!([]);
            e["ausbildungsbeschraenkungen"][0]["art"] = json!("ausgeschlossen");
        })
        .is_empty());
    }

    #[test]
    fn tier_ersetzende_ausbildung_ist_kein_zusaetzlicher_aufsatz() {
        hat(
            |v| {
                let e = &mut v["kataloge"]["tierausbildung"]["neutrale-tierausbildung"];
                let r = json!([{"status":"aufgeloest","katalogart":"tierausbildung","id":"neutrale-tierausbildung"}]);
                e["ersetzt"] = r.clone();
                e["vorausbildungen"] = r;
            },
            "TIER_AUSBILDUNG_WIDERSPRUCH",
        );
        let v = wert();
        assert_eq!(
            v["kataloge"]["tierfaehigkeit"]["neutrale-tierfaehigkeit"]["aenderungen"][0]
                ["bereits_enthalten"],
            true
        );
        assert_eq!(
            v["kataloge"]["tierausbildung"]["neutrale-tierausbildung"]["aenderungen"][0]
                ["bereits_enthalten"],
            false
        );
    }

    #[test]
    fn tier_meisterentscheidung_und_kostentraeger_gehen_beim_roundtrip_nicht_verloren() {
        let v = wert();
        let e = v["kataloge"]["vertrautenprofil"]["neutrales-vertrautenprofil"].clone();
        let typed: Vertrautenprofileintrag = serde_json::from_value(e.clone()).unwrap();
        let roundtrip: Vertrautenprofileintrag =
            serde_json::from_slice(&serde_json::to_vec(&typed).unwrap()).unwrap();
        assert_eq!(roundtrip, typed);
        assert_eq!(e["kosten"][0]["traeger"], "held");
        assert_eq!(e["kosten"][1]["traeger"], "tier");
        assert_eq!(
            e["machtvolle_formen"][0]["aenderungen"][0]["wert"]["art"],
            "meisterentscheid"
        );
    }

    #[test]
    fn tier_fehlendes_pflichtfeld_ist_keine_null_und_keine_leere_liste() {
        let mut e = wert()["kataloge"]["tier"]["neutrales-tier"].clone();
        e.as_object_mut().unwrap().remove("basisprofil");
        assert!(serde_json::from_value::<Tiereintrag>(e).is_err());
        let mut e = wert()["kataloge"]["tier"]["neutrales-tier"].clone();
        e["werte"].as_object_mut().unwrap().remove("ausdauerpunkte");
        assert!(serde_json::from_value::<Tiereintrag>(e).is_err());
    }
}
