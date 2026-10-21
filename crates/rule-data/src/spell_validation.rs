use std::collections::BTreeSet;

use heldenprogramm_domain::{KatalogId, Katalogart, Quellenreferenz};

use crate::{
    validation::problem, RegeldatenKatalogreferenz, Regeldatenproblem, Regelpaket, Zaubereinheit,
    Zaubereintrag, Zauberkurzregel, Zaubermagieresistenz, Zaubermerkmal, Zauberregelwert,
};

pub(crate) fn pruefe_zauber(
    id: &str,
    zauber: &Zaubereintrag,
    paket: &Regelpaket,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    let pfad = format!("/kataloge/zauber/{id}");
    let quelle = &zauber.quelle;
    pruefe_quelle(quelle, &format!("{pfad}/quelle"), probleme);
    let mut offene_felder = BTreeSet::new();
    for (index, luecke) in zauber.offene_angaben.iter().enumerate() {
        let lueckenpfad = format!("{pfad}/offene_angaben/{index}");
        pruefe_kurzregel(&luecke.regel, &format!("{lueckenpfad}/regel"), probleme);
        if !offene_felder.insert(luecke.feld) {
            problem(
                probleme,
                "ZAUBER_QUELLENLUECKE_DOPPELT",
                &lueckenpfad,
                quelle,
                "Jedes offene Zauberfeld darf nur einmal als Quellenlücke dokumentiert sein.",
            );
        }
    }
    for (feld, fehlt) in [
        (
            crate::Zauberangabefeld::Eigenschaftsprobe,
            zauber.eigenschaftsprobe.is_none(),
        ),
        (
            crate::Zauberangabefeld::Komplexitaet,
            zauber.komplexitaet.is_none(),
        ),
    ] {
        if fehlt && !offene_felder.contains(&feld) {
            problem(probleme, "ZAUBER_QUELLENLUECKE_FEHLT", &pfad, quelle,
                "Fehlende Probe oder Komplexität benötigt eine ausdrücklich quellenbelegte Feldlücke.");
        }
    }
    if zauber.id.as_str() != id || zauber.anzeig_name.trim().is_empty() {
        problem(probleme, "ZAUBER_IDENTITAET_UNGUELTIG", &pfad, quelle,
            "Katalogschlüssel und Zauber-ID müssen übereinstimmen; der Anzeigename darf nicht leer sein.");
    }
    if zauber.aliasnamen.iter().any(|name| name.trim().is_empty())
        || zauber.aliasnamen.iter().collect::<BTreeSet<_>>().len() != zauber.aliasnamen.len()
    {
        problem(
            probleme,
            "ZAUBER_ALIAS_UNGUELTIG",
            &format!("{pfad}/aliasnamen"),
            quelle,
            "Aliasnamen müssen nichtleer und eindeutig sein.",
        );
    }
    pruefe_merkmale(
        &zauber.merkmale,
        &format!("{pfad}/merkmale"),
        quelle,
        probleme,
    );
    for (name, regel) in [
        ("zaubertechnik", &zauber.zaubertechnik),
        ("wirkung", &zauber.wirkung),
        ("verbreitungsdetails", &zauber.verbreitungsdetails),
        ("reversalis", &zauber.reversalis),
        ("antimagie", &zauber.antimagie),
        ("zielobjekte/regel", &zauber.zielobjekte.regel),
    ] {
        pruefe_kurzregel(regel, &format!("{pfad}/{name}"), probleme);
    }
    for (index, regel) in zauber.probenzuschlaege.iter().enumerate() {
        pruefe_kurzregel(regel, &format!("{pfad}/probenzuschlaege/{index}"), probleme);
    }
    for (index, regel) in zauber.ergaenzende_regeln.iter().enumerate() {
        pruefe_kurzregel(
            regel,
            &format!("{pfad}/ergaenzende_regeln/{index}"),
            probleme,
        );
    }
    if let Zaubermagieresistenz::Speziell { regel } = &zauber.magieresistenz {
        pruefe_kurzregel(regel, &format!("{pfad}/magieresistenz/regel"), probleme);
    }
    if zauber.zielobjekte.arten.is_empty()
        || zauber
            .zielobjekte
            .arten
            .iter()
            .collect::<BTreeSet<_>>()
            .len()
            != zauber.zielobjekte.arten.len()
    {
        problem(
            probleme,
            "ZAUBER_ZIELOBJEKTE_UNGUELTIG",
            &format!("{pfad}/zielobjekte/arten"),
            quelle,
            "Zielobjektarten müssen vorhanden und eindeutig sein.",
        );
    }
    for (name, wert) in [
        ("zauberdauer", &zauber.zauberdauer),
        ("kosten", &zauber.kosten),
        ("reichweite", &zauber.reichweite),
        ("wirkungsdauer", &zauber.wirkungsdauer),
    ] {
        pruefe_wert(wert, name, &format!("{pfad}/{name}"), quelle, probleme);
    }
    let mut erwartet = BTreeSet::new();
    let mut verbreitungen = BTreeSet::new();
    for (index, eintrag) in zauber.verbreitung.iter().enumerate() {
        let pfad = format!("{pfad}/verbreitung/{index}");
        pruefe_quelle(&eintrag.quelle, &format!("{pfad}/quelle"), probleme);
        let tradition = pruefe_referenz(
            &eintrag.tradition,
            Some(Katalogart::Tradition),
            paket,
            &format!("{pfad}/tradition"),
            quelle,
            probleme,
        );
        let repraesentation = pruefe_referenz(
            &eintrag.repraesentation,
            Some(Katalogart::Repraesentation),
            paket,
            &format!("{pfad}/repraesentation"),
            quelle,
            probleme,
        );
        if let Some(id) = repraesentation {
            erwartet.insert(id);
        }
        if eintrag.grad > 7 || !verbreitungen.insert((tradition, repraesentation)) {
            problem(probleme, "ZAUBER_VERBREITUNG_UNGUELTIG", &pfad, quelle,
                "Verbreitungsgrade müssen zwischen 0 und 7 liegen; Tradition/Repräsentation-Paare müssen eindeutig sein.");
        }
        for (index, regel) in eintrag.einschraenkungen.iter().enumerate() {
            pruefe_kurzregel(regel, &format!("{pfad}/einschraenkungen/{index}"), probleme);
        }
    }
    let mut repraesentationen = BTreeSet::new();
    for (index, referenz) in zauber.repraesentationen.iter().enumerate() {
        if let Some(id) = pruefe_referenz(
            referenz,
            Some(Katalogart::Repraesentation),
            paket,
            &format!("{pfad}/repraesentationen/{index}"),
            quelle,
            probleme,
        ) {
            repraesentationen.insert(id);
        }
    }
    if erwartet != repraesentationen || repraesentationen.len() != zauber.repraesentationen.len() {
        problem(probleme, "ZAUBER_REPRAESENTATIONEN_ABWEICHEND", &format!("{pfad}/repraesentationen"), quelle,
            "Repräsentationen müssen genau der eindeutigen, aus der Verbreitung abgeleiteten Liste entsprechen.");
    }
    let mut merkmals_reps = BTreeSet::new();
    for (index, variante) in zauber.merkmalsvarianten.iter().enumerate() {
        let pfad = format!("{pfad}/merkmalsvarianten/{index}");
        pruefe_kurzregel(&variante.regel, &format!("{pfad}/regel"), probleme);
        pruefe_merkmale(
            &variante.merkmale,
            &format!("{pfad}/merkmale"),
            quelle,
            probleme,
        );
        if variante.repraesentationen.is_empty() {
            problem(
                probleme,
                "ZAUBER_MERKMALSREPRAESENTATION_UNGUELTIG",
                &pfad,
                quelle,
                "Eine Merkmalsvariante muss mindestens eine Repräsentation ausdrücklich benennen.",
            );
        }
        for (index, referenz) in variante.repraesentationen.iter().enumerate() {
            if let Some(id) = pruefe_referenz(
                referenz,
                Some(Katalogart::Repraesentation),
                paket,
                &format!("{pfad}/repraesentationen/{index}"),
                quelle,
                probleme,
            ) {
                if !repraesentationen.contains(id) || !merkmals_reps.insert(id) {
                    problem(probleme, "ZAUBER_MERKMALSREPRAESENTATION_UNGUELTIG", &pfad, quelle,
                        "Merkmalsvarianten dürfen nur verfügbare Repräsentationen ersetzen; je Repräsentation ist genau eine Ersetzung erlaubt.");
                }
            }
        }
    }
    let mut modifikationen = BTreeSet::new();
    for (index, modifikation) in zauber.spontane_modifikationen.iter().enumerate() {
        let pfad = format!("{pfad}/spontane_modifikationen/{index}");
        pruefe_kurzregel(&modifikation.regel, &format!("{pfad}/regel"), probleme);
        if !modifikationen.insert(&modifikation.id) {
            problem(
                probleme,
                "ZAUBER_MODIFIKATION_DOPPELT",
                &pfad,
                quelle,
                "Spontane Modifikationen benötigen eindeutige IDs.",
            );
        }
    }
    let mut varianten = BTreeSet::new();
    for (index, variante) in zauber.varianten.iter().enumerate() {
        let pfad = format!("{pfad}/varianten/{index}");
        pruefe_quelle(&variante.quelle, &format!("{pfad}/quelle"), probleme);
        if !varianten.insert(&variante.id) || variante.anzeig_name.trim().is_empty() {
            problem(
                probleme,
                "ZAUBER_VARIANTE_UNGUELTIG",
                &pfad,
                quelle,
                "Zaubervarianten benötigen eindeutige IDs und nichtleere Anzeigenamen.",
            );
        }
        let mut varianten_reps = BTreeSet::new();
        for (index, referenz) in variante.repraesentationen.iter().enumerate() {
            if let Some(id) = pruefe_referenz(
                referenz,
                Some(Katalogart::Repraesentation),
                paket,
                &format!("{pfad}/repraesentationen/{index}"),
                quelle,
                probleme,
            ) {
                if !repraesentationen.contains(id) || !varianten_reps.insert(id) {
                    problem(probleme, "ZAUBER_VARIANTENREPRAESENTATION_UNGUELTIG", &pfad, quelle,
                        "Varianten dürfen nur eindeutige, beim Grundzauber verfügbare Repräsentationen einschränken.");
                }
            }
        }
        for (index, regel) in variante.voraussetzungen.iter().enumerate() {
            pruefe_kurzregel(regel, &format!("{pfad}/voraussetzungen/{index}"), probleme);
        }
        pruefe_wert(
            &variante.erschwernis,
            "erschwernis",
            &format!("{pfad}/erschwernis"),
            quelle,
            probleme,
        );
        pruefe_kurzregel(
            &variante.kombination,
            &format!("{pfad}/kombination"),
            probleme,
        );
        let mut felder = BTreeSet::new();
        if variante.aenderungen.is_empty() {
            problem(probleme, "ZAUBER_VARIANTENAENDERUNG_FEHLT", &format!("{pfad}/aenderungen"), quelle,
                "Jede Variante muss ihre Änderungen gegenüber dem Grundzauber ausdrücklich benennen.");
        }
        for (index, aenderung) in variante.aenderungen.iter().enumerate() {
            pruefe_kurzregel(
                &aenderung.regel,
                &format!("{pfad}/aenderungen/{index}/regel"),
                probleme,
            );
            if !felder.insert(aenderung.feld) {
                problem(
                    probleme,
                    "ZAUBER_VARIANTENFELD_DOPPELT",
                    &format!("{pfad}/aenderungen/{index}"),
                    quelle,
                    "Mehrere Änderungen desselben Feldes sind in einer Kurzregel zusammenzufassen.",
                );
            }
        }
    }
    for (index, referenz) in zauber.abhaengige_referenzen.iter().enumerate() {
        pruefe_referenz(
            referenz,
            None,
            paket,
            &format!("{pfad}/abhaengige_referenzen/{index}"),
            quelle,
            probleme,
        );
    }
    for (index, quelle) in zauber.errata.iter().enumerate() {
        pruefe_quelle(quelle, &format!("{pfad}/errata/{index}"), probleme);
    }
}

fn pruefe_merkmale(
    merkmale: &[Zaubermerkmal],
    pfad: &str,
    quelle: &Quellenreferenz,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    if merkmale.is_empty()
        || merkmale.iter().collect::<BTreeSet<_>>().len() != merkmale.len()
        || merkmale
            .iter()
            .any(|merkmal| merkmal.aspekt.as_ref().is_some_and(|a| a.trim().is_empty()))
    {
        problem(probleme, "ZAUBER_MERKMALE_UNGUELTIG", pfad, quelle,
            "Zaubermerkmale müssen vorhanden und eindeutig sein; angegebene Aspekte dürfen nicht leer sein.");
    }
}

fn pruefe_quelle(quelle: &Quellenreferenz, pfad: &str, probleme: &mut Vec<Regeldatenproblem>) {
    if quelle.buchseiten.is_empty()
        || quelle.pdf_seiten.is_empty()
        || quelle
            .buchseiten
            .iter()
            .chain(&quelle.pdf_seiten)
            .any(|s| s.von == 0 || s.von > s.bis)
    {
        problem(
            probleme,
            "ZAUBER_QUELLE_UNGUELTIG",
            pfad,
            quelle,
            "Zauberregeln benötigen positive, geordnete Buch- und PDF-Seitenbereiche.",
        );
    }
}

fn pruefe_kurzregel(regel: &Zauberkurzregel, pfad: &str, probleme: &mut Vec<Regeldatenproblem>) {
    if regel.text.trim().is_empty() {
        problem(
            probleme,
            "ZAUBER_KURZREGEL_LEER",
            pfad,
            &regel.quelle,
            "Quellenbelegte Kurzregeln dürfen nicht leer sein.",
        );
    }
    pruefe_quelle(&regel.quelle, &format!("{pfad}/quelle"), probleme);
}

fn pruefe_wert(
    wert: &Zauberregelwert,
    feld: &str,
    pfad: &str,
    quelle: &Quellenreferenz,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    let einheit = match wert {
        Zauberregelwert::Fest {
            wert,
            einheit,
            quelle,
            ..
        } => {
            if !wert.is_finite() || (*wert < 0.0 && feld != "erschwernis") {
                problem(probleme, "ZAUBER_REGELWERT_UNGUELTIG", pfad, quelle,
                    "Feste Regelwerte müssen endlich sein; negative Werte sind nur als Probenmodifikator zulässig.");
            }
            pruefe_quelle(quelle, &format!("{pfad}/quelle"), probleme);
            Some(einheit)
        }
        Zauberregelwert::Formel {
            formel,
            einheit,
            quelle,
            ..
        } => {
            if formel.trim().is_empty() {
                problem(
                    probleme,
                    "ZAUBER_FORMEL_LEER",
                    pfad,
                    quelle,
                    "Beschreibende, nicht ausführbare Formeln dürfen nicht leer sein.",
                );
            }
            pruefe_quelle(quelle, &format!("{pfad}/quelle"), probleme);
            Some(einheit)
        }
        Zauberregelwert::Speziell { regel } => {
            pruefe_kurzregel(regel, pfad, probleme);
            None
        }
        Zauberregelwert::Dauerhaft { regel } | Zauberregelwert::Aufrechterhalten { regel } => {
            pruefe_kurzregel(regel, pfad, probleme);
            if feld != "wirkungsdauer" {
                problem(
                    probleme,
                    "ZAUBER_DAUERART_UNGUELTIG",
                    pfad,
                    quelle,
                    "Dauerhaft und aufrechterhalten sind ausschließlich Wirkungsdauerarten.",
                );
            }
            None
        }
    };
    if let Some(einheit) = einheit {
        let passt = match feld {
            "kosten" => matches!(einheit, Zaubereinheit::Asp | Zaubereinheit::PermanenteAsp),
            "reichweite" => matches!(
                einheit,
                Zaubereinheit::Spann | Zaubereinheit::Schritt | Zaubereinheit::Meile
            ),
            "erschwernis" => matches!(einheit, Zaubereinheit::Anzahl | Zaubereinheit::Ohne),
            _ => matches!(
                einheit,
                Zaubereinheit::Aktion
                    | Zaubereinheit::Kampfrunde
                    | Zaubereinheit::Spielrunde
                    | Zaubereinheit::Sekunde
                    | Zaubereinheit::Minute
                    | Zaubereinheit::Stunde
                    | Zaubereinheit::Tag
                    | Zaubereinheit::Woche
                    | Zaubereinheit::Monat
                    | Zaubereinheit::Jahr
            ),
        };
        if !passt {
            problem(
                probleme,
                "ZAUBER_EINHEIT_UNGUELTIG",
                pfad,
                quelle,
                "Die Einheit stimmt nicht mit dem beschriebenen Zauberfeld überein.",
            );
        }
    }
}

fn pruefe_referenz<'a>(
    referenz: &'a RegeldatenKatalogreferenz,
    erwartet: Option<Katalogart>,
    paket: &Regelpaket,
    pfad: &str,
    quelle: &Quellenreferenz,
    probleme: &mut Vec<Regeldatenproblem>,
) -> Option<&'a KatalogId> {
    match referenz {
        RegeldatenKatalogreferenz::Aufgeloest { katalogart, id } => {
            let vorhanden = match katalogart {
                Katalogart::Rasse => paket.kataloge.rasse.contains_key(id),
                Katalogart::Rassenvariante => paket.kataloge.rassenvariante.contains_key(id),
                Katalogart::Kultur => paket.kataloge.kultur.contains_key(id),
                Katalogart::Kulturvariante => paket.kataloge.kulturvariante.contains_key(id),
                Katalogart::Profession => paket.kataloge.profession.contains_key(id),
                Katalogart::Professionsvariante => {
                    paket.kataloge.professionsvariante.contains_key(id)
                }
                Katalogart::Professionsgruppe => false,
                Katalogart::Merkmal => paket.kataloge.merkmal.contains_key(id),
                Katalogart::Sonderfertigkeit => paket.kataloge.sonderfertigkeit.contains_key(id),
                Katalogart::Fertigkeit => paket.kataloge.fertigkeit.contains_key(id),
                Katalogart::Zauber => paket.kataloge.zauber.contains_key(id),
                Katalogart::Repraesentation => paket.kataloge.repraesentation.contains_key(id),
                Katalogart::Liturgie => paket.kataloge.liturgie.contains_key(id),
                Katalogart::Ritual => paket.kataloge.ritual.contains_key(id),
                Katalogart::Tier => paket.kataloge.tier.contains_key(id),
                Katalogart::Tierausbildung => paket.kataloge.tierausbildung.contains_key(id),
                Katalogart::Tierfaehigkeit => paket.kataloge.tierfaehigkeit.contains_key(id),
                Katalogart::Vertrautenprofil => paket.kataloge.vertrautenprofil.contains_key(id),
                Katalogart::Tierregel => paket.kataloge.tierregel.contains_key(id),

                Katalogart::Tradition => paket.kataloge.tradition.contains_key(id),
                Katalogart::Weihe => paket.kataloge.weihe.contains_key(id),
                Katalogart::Altersgrundgruppe => paket.kataloge.altersgrundgruppe.contains_key(id),
                Katalogart::Ausruestung => paket.kataloge.ausruestung.contains_key(id),
            };
            if erwartet.is_some_and(|art| art != *katalogart) || !vorhanden {
                problem(
                    probleme,
                    "ZAUBER_REFERENZ_UNGUELTIG",
                    pfad,
                    quelle,
                    "Die Zauberreferenz hat eine falsche Katalogart oder ihr Ziel fehlt im Paket.",
                );
            }
            Some(id)
        }
        RegeldatenKatalogreferenz::Ausstehend {
            katalogart,
            erwartete_id,
            detail,
            quelle: beleg,
            ..
        } => {
            if erwartet.is_some()
                || *katalogart == Katalogart::Zauber
                || erwartete_id.is_none()
                || detail.as_ref().is_none_or(|text| text.trim().is_empty())
                || beleg.is_none()
            {
                problem(probleme, "ZAUBER_REFERENZ_UNAUFGELOEST", pfad, quelle,
                    "Zauberinterne Referenzen müssen aufgelöst sein; offene Fremdverweise benötigen ID, Begründung und Quelle.");
            }
            if let Some(beleg) = beleg {
                pruefe_quelle(beleg, &format!("{pfad}/quelle"), probleme);
            }
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};
    use sha2::{Digest, Sha256};

    use super::*;
    use crate::{
        pruefe_regeldaten, pruefe_regelpaket_bytes, Regelpaketprueffehler, Zauberdokument,
    };

    fn paketwert() -> Value {
        serde_json::from_str(include_str!(
            "../../rule-engine/tests/fixtures/neutral.rulepack.json"
        ))
        .unwrap()
    }

    fn veraendert(aendern: impl FnOnce(&mut Value)) -> Regelpaket {
        let mut wert = paketwert();
        aendern(&mut wert["kataloge"]["zauber"]["neutraler-zauber"]);
        serde_json::from_value(wert).unwrap()
    }

    fn enthaelt(paket: &Regelpaket, code: &str) -> bool {
        pruefe_regeldaten(paket)
            .iter()
            .any(|problem| problem.code.as_str() == code)
    }

    #[test]
    fn unbekannte_probe_und_komplexitaet_benoetigen_passende_quellenluecken() {
        let belegt = veraendert(|zauber| {
            zauber["eigenschaftsprobe"] = Value::Null;
            zauber["komplexitaet"] = Value::Null;
            zauber["offene_angaben"] = json!([
                {"feld":"eigenschaftsprobe","regel":{
                    "text":"Die Quelle nennt einen eigenständigen Zauber, gibt aber keine Probe an.","quelle":zauber["quelle"].clone()}},
                {"feld":"komplexitaet","regel":{
                    "text":"Die Quelle gibt für diesen eigenständigen Zauber keine Komplexität an.","quelle":zauber["quelle"].clone()}}
            ]);
        });
        assert!(pruefe_regeldaten(&belegt).is_empty());
        let unbelegt = veraendert(|zauber| {
            zauber["eigenschaftsprobe"] = Value::Null;
            zauber["komplexitaet"] = Value::Null;
        });
        assert!(enthaelt(&unbelegt, "ZAUBER_QUELLENLUECKE_FEHLT"));
        let doppelt = veraendert(|zauber| {
            zauber["offene_angaben"] = json!([
                {"feld":"wirkung","regel":zauber["wirkung"].clone()},
                {"feld":"wirkung","regel":zauber["wirkung"].clone()}
            ])
        });
        assert!(enthaelt(&doppelt, "ZAUBER_QUELLENLUECKE_DOPPELT"));
        let quellenlos = veraendert(|zauber| {
            zauber["offene_angaben"] = json!([
                {"feld":"wirkung","regel":{"text":"Ungeklärte Wirkung","quelle":{
                    "quelle_id":"wdh3","buchseiten":[],"pdf_seiten":[]
                }}}
            ])
        });
        assert!(enthaelt(&quellenlos, "ZAUBER_QUELLE_UNGUELTIG"));
    }
    #[test]
    fn probe_kann_die_jeweils_gesteigerte_eigenschaft_bezeichnen() {
        let paket = veraendert(|zauber| {
            zauber["eigenschaftsprobe"] = json!(["kl", "ch", "gesteigerte-eigenschaft"]);
            zauber["probenzuschlaege"] = json!([{
                "text": "Die dritte Teilprobe erfolgt auf die jeweils gesteigerte Eigenschaft.",
                "quelle": zauber["quelle"].clone()
            }]);
            zauber["merkmale"] = json!([{"merkmal":"herbeirufung","aspekt":null}]);
        });
        assert!(pruefe_regeldaten(&paket).is_empty());
        assert_eq!(
            paket
                .kataloge
                .zauber
                .values()
                .next()
                .unwrap()
                .eigenschaftsprobe
                .unwrap()[2],
            crate::Zauberprobeneigenschaft::GesteigerteEigenschaft
        );
    }
    #[test]
    fn variable_kosten_bleiben_beschrieben_ohne_ausfuehrung() {
        let paket = veraendert(|zauber| {
            zauber["kosten"]["formel"] = json!("2 + ZfP* je Ziel, mindestens 1 AsP");
        });
        assert!(pruefe_regeldaten(&paket).is_empty());
        assert!(matches!(
            paket.kataloge.zauber.values().next().unwrap().kosten,
            Zauberregelwert::Formel { .. }
        ));
        let leer = veraendert(|zauber| zauber["kosten"]["formel"] = json!("  "));
        assert!(enthaelt(&leer, "ZAUBER_FORMEL_LEER"));
    }

    #[test]
    fn dauerhafte_und_aufrechterhaltene_wirkung_sind_eigene_dauerarten() {
        for art in ["dauerhaft", "aufrechterhalten"] {
            let paket = veraendert(|zauber| {
                zauber["wirkungsdauer"] = json!({"art":art,"regel":zauber["wirkung"].clone()});
            });
            assert!(pruefe_regeldaten(&paket).is_empty());
            let falsch = veraendert(|zauber| {
                zauber["kosten"] = json!({"art":art,"regel":zauber["wirkung"].clone()});
            });
            assert!(enthaelt(&falsch, "ZAUBER_DAUERART_UNGUELTIG"));
        }
    }

    #[test]
    fn tradition_und_repraesentation_sind_unterschiedliche_identitaeten() {
        let paket: Regelpaket = serde_json::from_value(paketwert()).unwrap();
        let zauber = paket.kataloge.zauber.values().next().unwrap();
        assert_ne!(
            zauber.verbreitung[0].tradition,
            zauber.verbreitung[0].repraesentation
        );
        assert!(pruefe_regeldaten(&paket).is_empty());
        let falsch = veraendert(|zauber| {
            zauber["verbreitung"][0]["repraesentation"] =
                zauber["verbreitung"][0]["tradition"].clone();
        });
        assert!(enthaelt(&falsch, "ZAUBER_REFERENZ_UNGUELTIG"));
        assert!(enthaelt(&falsch, "ZAUBER_REPRAESENTATIONEN_ABWEICHEND"));
        let fehlend = veraendert(|zauber| zauber["repraesentationen"] = json!([]));
        assert!(enthaelt(&fehlend, "ZAUBER_REPRAESENTATIONEN_ABWEICHEND"));
    }

    #[test]
    fn merkmalsvarianten_ersetzen_merkmale_nur_fuer_benannte_repraesentationen() {
        let paket = veraendert(|zauber| {
            zauber["merkmalsvarianten"] = json!([{
                "repraesentationen":zauber["repraesentationen"].clone(),
                "merkmale":[{"merkmal":"daemonisch","aspekt":"Neutrales Testmerkmal"}],
                "regel":{"text":"In dieser Repräsentation gelten diese Merkmale anstelle der Grundmerkmale.",
                    "quelle":zauber["quelle"].clone()}
            }]);
        });
        assert!(pruefe_regeldaten(&paket).is_empty());
        let zauber = paket.kataloge.zauber.values().next().unwrap();
        assert_ne!(zauber.merkmale, zauber.merkmalsvarianten[0].merkmale);

        for (aendern, code) in [
            (
                (|v: &mut Value| {
                    v["merkmalsvarianten"][0]["repraesentationen"][0]["id"] =
                        json!("unbekannte-repraesentation");
                }) as fn(&mut Value),
                "ZAUBER_REFERENZ_UNGUELTIG",
            ),
            (
                |v| v["merkmalsvarianten"][0]["repraesentationen"] = json!([]),
                "ZAUBER_MERKMALSREPRAESENTATION_UNGUELTIG",
            ),
            (
                |v| {
                    let variante = v["merkmalsvarianten"][0].clone();
                    v["merkmalsvarianten"]
                        .as_array_mut()
                        .unwrap()
                        .push(variante);
                },
                "ZAUBER_MERKMALSREPRAESENTATION_UNGUELTIG",
            ),
            (
                |v| v["merkmalsvarianten"][0]["merkmale"] = json!([]),
                "ZAUBER_MERKMALE_UNGUELTIG",
            ),
            (
                |v| {
                    let merkmal = v["merkmalsvarianten"][0]["merkmale"][0].clone();
                    v["merkmalsvarianten"][0]["merkmale"]
                        .as_array_mut()
                        .unwrap()
                        .push(merkmal);
                },
                "ZAUBER_MERKMALE_UNGUELTIG",
            ),
            (
                |v| v["merkmalsvarianten"][0]["regel"]["quelle"]["buchseiten"] = json!([]),
                "ZAUBER_QUELLE_UNGUELTIG",
            ),
        ] {
            let mut wert = serde_json::to_value(&paket).unwrap();
            aendern(&mut wert["kataloge"]["zauber"]["neutraler-zauber"]);
            let ungueltig = serde_json::from_value(wert).unwrap();
            assert!(enthaelt(&ungueltig, code), "{code}");
        }
    }

    #[test]
    fn varianten_bewahren_voraussetzungen_und_eindeutige_aenderungen() {
        let paket = veraendert(|zauber| {
            zauber["varianten"][0]["minimum_zfw"] = json!(11);
            zauber["varianten"][0]["voraussetzungen"] = json!([zauber["wirkung"].clone()]);
        });
        let variante = &paket.kataloge.zauber.values().next().unwrap().varianten[0];
        assert_eq!(variante.minimum_zfw, Some(11));
        assert_eq!(variante.voraussetzungen.len(), 1);
        assert!(pruefe_regeldaten(&paket).is_empty());
        let doppelt = veraendert(|zauber| {
            let variante = zauber["varianten"][0].clone();
            zauber["varianten"].as_array_mut().unwrap().push(variante);
        });
        assert!(enthaelt(&doppelt, "ZAUBER_VARIANTE_UNGUELTIG"));
        let fehlend = veraendert(|zauber| zauber["varianten"][0]["aenderungen"] = json!([]));
        assert!(enthaelt(&fehlend, "ZAUBER_VARIANTENAENDERUNG_FEHLT"));
    }

    #[test]
    fn abhaengigkeiten_muessen_aufgeloest_oder_begruendet_sein() {
        let fehlt = veraendert(|zauber| {
            zauber["abhaengige_referenzen"] = json!([
                {"status":"aufgeloest","katalogart":"zauber","id":"nicht-vorhanden"}
            ])
        });
        assert!(enthaelt(&fehlt, "ZAUBER_REFERENZ_UNGUELTIG"));
        let offen = veraendert(|zauber| {
            zauber["abhaengige_referenzen"] = json!([
                {"status":"ausstehend","katalogart":"zauber","erwartete_id":"nicht-vorhanden",
                 "anzeig_name":"Unvollständig","grund":"katalogeintrag-fehlt","detail":"fehlt","quelle":zauber["quelle"].clone()}
            ])
        });
        assert!(enthaelt(&offen, "ZAUBER_REFERENZ_UNAUFGELOEST"));
        let fremd = veraendert(|zauber| {
            zauber["abhaengige_referenzen"] = json!([
                {"status":"ausstehend","katalogart":"ritual","erwartete_id":"neutrales-fremdritual",
                 "anzeig_name":"Fremdritual","grund":"katalogeintrag-fehlt","detail":"Der getrennte Ritualkatalog ist noch nicht erfasst.","quelle":zauber["quelle"].clone()}
            ])
        });
        assert!(pruefe_regeldaten(&fremd).is_empty());
    }

    #[test]
    fn quellen_dauerwerte_und_einheiten_werden_auch_zur_laufzeit_geprueft() {
        let quelle = veraendert(|zauber| zauber["wirkung"]["quelle"]["buchseiten"] = json!([]));
        assert!(enthaelt(&quelle, "ZAUBER_QUELLE_UNGUELTIG"));
        let negativ = veraendert(|zauber| zauber["zauberdauer"]["wert"] = json!(-1));
        assert!(enthaelt(&negativ, "ZAUBER_REGELWERT_UNGUELTIG"));
        let einheit = veraendert(|zauber| zauber["reichweite"]["einheit"] = json!("asp"));
        assert!(enthaelt(&einheit, "ZAUBER_EINHEIT_UNGUELTIG"));
    }

    #[test]
    fn gueltige_pruefsumme_umgeht_keine_zauberinvariante() {
        let mut wert = paketwert();
        wert["kataloge"]["zauber"]["neutraler-zauber"]["verbreitung"][0]["grad"] = json!(8);
        wert["manifest"]
            .as_object_mut()
            .unwrap()
            .remove("pruefsumme");
        let bytes = serde_json_canonicalizer::to_vec(&wert).unwrap();
        wert["manifest"]["pruefsumme"] =
            json!({"algorithmus":"sha256","wert":format!("{:x}",Sha256::digest(bytes))});
        let fehler = pruefe_regelpaket_bytes(&serde_json::to_vec(&wert).unwrap()).unwrap_err();
        let Regelpaketprueffehler::Regeldaten(probleme) = fehler else {
            panic!("Fachliche Prüfung muss fehlschlagen");
        };
        assert!(probleme
            .iter()
            .any(|problem| problem.code.as_str() == "ZAUBER_VERBREITUNG_UNGUELTIG"));
    }

    #[test]
    fn unvollstaendige_und_alte_zaubervertraege_werden_abgelehnt() {
        let zauber = paketwert()["kataloge"]["zauber"]["neutraler-zauber"].clone();
        let aktuell = json!({"schema_version":7,"katalogart":"zauber","eintrag":zauber});
        assert!(serde_json::from_value::<Zauberdokument>(aktuell.clone()).is_ok());
        let mut ohne_mindestwert = aktuell.clone();
        ohne_mindestwert["eintrag"]["varianten"][0]["minimum_zfw"] = Value::Null;
        assert!(serde_json::from_value::<Zauberdokument>(ohne_mindestwert).is_ok());
        for mutate in [
            |v: &mut Value| {
                v["schema_version"] = json!(3);
            },
            |v: &mut Value| {
                v["eintrag"]["eigenschaftsprobe"] = json!(["mu", "kl"]);
            },
            |v: &mut Value| {
                v["eintrag"].as_object_mut().unwrap().remove("kosten");
            },
            |v: &mut Value| {
                v["eintrag"]["varianten"][0]["minimum_zfw"] = json!(-1);
            },
            |v: &mut Value| {
                v["eintrag"]["varianten"][0]
                    .as_object_mut()
                    .unwrap()
                    .remove("minimum_zfw");
            },
            |v: &mut Value| {
                v["eintrag"]["zielobjekte"]["arten"] = json!(["ausgedacht"]);
            },
        ] {
            let mut ungueltig = aktuell.clone();
            mutate(&mut ungueltig);
            assert!(serde_json::from_value::<Zauberdokument>(ungueltig).is_err());
        }
    }
}
