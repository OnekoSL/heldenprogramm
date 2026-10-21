use std::collections::BTreeSet;

use heldenprogramm_domain::{Fertigkeitsart, KatalogId, Katalogart, Quellenreferenz};
use serde::Serialize;
use serde_json::Value;

use crate::{
    validation::problem, Kultgruppe, Liturgieeinheit, Liturgieeintrag, Liturgiekultziel,
    Liturgiekultzuordnung, Liturgiequellenluecke, Liturgieregelwert, Liturgiezugangsart,
    Mirakelziel, RegeldatenKatalogreferenz, Regeldatenproblem, Regelpaket, Weiheeintrag,
};

pub(crate) fn pruefe_liturgie(
    id: &str,
    liturgie: &Liturgieeintrag,
    paket: &Regelpaket,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    let pfad = format!("/kataloge/liturgie/{id}");
    let quelle = &liturgie.quelle;
    pruefe_identitaet(
        id,
        &liturgie.id,
        &liturgie.anzeig_name,
        &pfad,
        quelle,
        probleme,
    );
    pruefe_aliasnamen(&liturgie.aliasnamen, &pfad, quelle, probleme);
    pruefe_kultnamen(&liturgie.kultnamen, paket, &pfad, quelle, probleme);
    pruefe_grad(
        liturgie.grad,
        liturgie.grad_bereich.as_ref(),
        false,
        &pfad,
        quelle,
        probleme,
    );
    pruefe_belege(liturgie, &pfad, quelle, paket, probleme);
    pruefe_luecken(liturgie, &liturgie.offene_angaben, &pfad, quelle, probleme);
    if liturgie.ziel.kategorien.is_empty()
        || liturgie
            .ziel
            .kategorien
            .iter()
            .collect::<BTreeSet<_>>()
            .len()
            != liturgie.ziel.kategorien.len()
    {
        problem(
            probleme,
            "LITURGIE_ZIEL_UNGUELTIG",
            &format!("{pfad}/ziel"),
            quelle,
            "Zielkategorien müssen vorhanden und eindeutig sein.",
        );
    }
    pruefe_kulte(
        &liturgie.herkunft,
        paket,
        &format!("{pfad}/herkunft"),
        quelle,
        probleme,
    );
    pruefe_kulte(
        &liturgie.zugang.kulte,
        paket,
        &format!("{pfad}/zugang/kulte"),
        quelle,
        probleme,
    );
    if liturgie.zugang.art == Liturgiezugangsart::Speziell && liturgie.zugang.kulte.is_empty() {
        problem(
            probleme,
            "LITURGIE_ZUGANG_LEER",
            &format!("{pfad}/zugang"),
            quelle,
            "Spezielle Liturgien benötigen einen ausdrücklich benannten Kultzugang.",
        );
    }
    for (feld, wert) in [
        ("erwerb/ap_kosten", &liturgie.erwerb.ap_kosten),
        ("ritualdauer", &liturgie.ritualdauer),
        ("kosten/gesamt", &liturgie.kosten.gesamt),
        ("kosten/davon_permanent", &liturgie.kosten.davon_permanent),
        ("reichweite", &liturgie.reichweite),
        ("wirkungsdauer", &liturgie.wirkungsdauer),
    ] {
        pruefe_wert(wert, feld, &format!("{pfad}/{feld}"), quelle, probleme);
    }
    if let (
        Liturgieregelwert::Fest { wert: gesamt, .. },
        Liturgieregelwert::Fest {
            wert: permanent, ..
        },
    ) = (&liturgie.kosten.gesamt, &liturgie.kosten.davon_permanent)
    {
        if permanent > gesamt {
            problem(
                probleme,
                "LITURGIE_PERMANENTE_KOSTEN_UNGUELTIG",
                &format!("{pfad}/kosten"),
                quelle,
                "Der permanente KaP-Anteil darf die gesamten KaP-Kosten nicht überschreiten.",
            );
        }
    }
    let mut varianten = BTreeSet::new();
    for (index, variante) in liturgie.varianten.iter().enumerate() {
        let vp = format!("{pfad}/varianten/{index}");
        if !varianten.insert(&variante.id) || variante.anzeig_name.trim().is_empty() {
            problem(
                probleme,
                "LITURGIE_VARIANTE_UNGUELTIG",
                &vp,
                quelle,
                "Varianten benötigen eindeutige IDs und nichtleere Anzeigenamen.",
            );
        }
        pruefe_aliasnamen(&variante.aliasnamen, &vp, &variante.quelle, probleme);
        pruefe_kultnamen(&variante.kultnamen, paket, &vp, quelle, probleme);
        pruefe_grad(
            variante.grad,
            variante.grad_bereich.as_ref(),
            true,
            &vp,
            quelle,
            probleme,
        );
        pruefe_kulte(
            &variante.kulte,
            paket,
            &format!("{vp}/kulte"),
            quelle,
            probleme,
        );
        pruefe_wert(
            &variante.ap_kosten,
            "ap_kosten",
            &format!("{vp}/ap_kosten"),
            quelle,
            probleme,
        );
        pruefe_wert(
            &variante.erschwernis,
            "erschwernis",
            &format!("{vp}/erschwernis"),
            quelle,
            probleme,
        );
        let mut felder = BTreeSet::new();
        if variante.aenderungen.is_empty()
            || variante.aenderungen.iter().any(|a| !felder.insert(a.feld))
        {
            problem(probleme, "LITURGIE_VARIANTENAENDERUNG_UNGUELTIG", &format!("{vp}/aenderungen"), quelle,
                "Varianten müssen Änderungen benennen; jedes Änderungsfeld darf nur einmal vorkommen.");
        }
        if ((variante.grad.is_some() && variante.grad != liturgie.grad)
            || (variante.grad_bereich.is_some() && variante.grad_bereich != liturgie.grad_bereich))
            && !felder.contains(&crate::Liturgievariantenfeld::Grad)
        {
            problem(
                probleme,
                "LITURGIE_VARIANTENGRAD_UNBELEGT",
                &format!("{vp}/grad"),
                quelle,
                "Ein abweichender Variantengrad benötigt eine ausdrücklich belegte Gradänderung.",
            );
        }
    }
    let mut referenzen = BTreeSet::new();
    for (index, referenz) in liturgie.variantenreferenzen.iter().enumerate() {
        let rp = format!("{pfad}/variantenreferenzen/{index}");
        let id = pruefe_referenz(
            &referenz.liturgie,
            Some(Katalogart::Liturgie),
            paket,
            &rp,
            quelle,
            probleme,
        );
        if let Some(id) = id {
            if !referenzen.insert((id, &referenz.variante))
                || !paket.kataloge.liturgie.get(id).is_some_and(|ziel| {
                    ziel.varianten
                        .iter()
                        .any(|variante| variante.id == referenz.variante)
                })
            {
                problem(probleme, "LITURGIE_VARIANTENREFERENZ_UNGUELTIG", &rp, quelle,
                    "Die adressierte Liturgievariante muss existieren; doppelte Variantenverweise sind ungültig.");
            }
        }
    }
}

pub(crate) fn pruefe_weihe(
    id: &str,
    weihe: &Weiheeintrag,
    paket: &Regelpaket,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    let pfad = format!("/kataloge/weihe/{id}");
    let quelle = &weihe.quelle;
    pruefe_identitaet(id, &weihe.id, &weihe.anzeig_name, &pfad, quelle, probleme);
    pruefe_aliasnamen(&weihe.aliasnamen, &pfad, quelle, probleme);
    pruefe_belege(weihe, &pfad, quelle, paket, probleme);
    pruefe_luecken(weihe, &weihe.offene_angaben, &pfad, quelle, probleme);
    if weihe.gruppen.iter().collect::<BTreeSet<_>>().len() != weihe.gruppen.len() {
        problem(
            probleme,
            "WEIHE_GRUPPE_DOPPELT",
            &format!("{pfad}/gruppen"),
            quelle,
            "Kultgruppen müssen eindeutig sein.",
        );
    }
    if let Some(id) = pruefe_referenz(
        &weihe.liturgiekenntnis,
        Some(Katalogart::Fertigkeit),
        paket,
        &format!("{pfad}/liturgiekenntnis"),
        quelle,
        probleme,
    ) {
        if !paket.kataloge.fertigkeit.get(id).is_some_and(|kenntnis| {
            kenntnis.art() == Fertigkeitsart::Liturgiekenntnis
                || (weihe.gruppen.contains(&Kultgruppe::Hochschamanen)
                    && kenntnis.art() == Fertigkeitsart::Ritualkenntnis)
        }) {
            problem(probleme, "WEIHE_KENNTNIS_UNGUELTIG", &format!("{pfad}/liturgiekenntnis"), quelle,
                "Kulte benötigen Liturgiekenntnis; Hochschamanen dürfen eine belegte Ritualkenntnis nutzen.");
        }
    }
    if let Some(segnung) = &weihe.primaere_segnung {
        if let Some(id) = pruefe_referenz(
            segnung,
            Some(Katalogart::Liturgie),
            paket,
            &format!("{pfad}/primaere_segnung"),
            quelle,
            probleme,
        ) {
            if !paket.kataloge.liturgie.get(id).is_some_and(|liturgie| {
                liturgie.art == crate::Liturgieart::Segnung && liturgie.zugang.erlaubt_fuer(weihe)
            }) {
                problem(probleme, "WEIHE_PRIMAERE_SEGNUNG_UNGUELTIG", &format!("{pfad}/primaere_segnung"), quelle,
                    "Eine primäre Segnung muss eine für diesen Kult zugängliche Segnung referenzieren.");
            }
        }
    }
    for (name, zuordnungen) in [
        ("mirakel_plus", &weihe.mirakel_plus),
        ("mirakel_minus", &weihe.mirakel_minus),
    ] {
        let mut ziele = BTreeSet::new();
        for (index, zuordnung) in zuordnungen.iter().enumerate() {
            let mp = format!("{pfad}/{name}/{index}");
            pruefe_mirakelziel(&zuordnung.ziel, paket, &mp, quelle, probleme);
            if !ziele.insert(serde_json::to_string(&zuordnung.ziel).expect("serialisierbares Ziel"))
            {
                problem(
                    probleme,
                    "WEIHE_MIRAKEL_DOPPELT",
                    &mp,
                    quelle,
                    "Ein Mirakelziel darf je Vorzeichen nur einmal genannt sein.",
                );
            }
        }
    }
}

fn pruefe_identitaet(
    id: &str,
    eintrag: &KatalogId,
    name: &str,
    pfad: &str,
    quelle: &Quellenreferenz,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    if eintrag.as_str() != id || name.trim().is_empty() {
        problem(
            probleme,
            "LITURGIE_IDENTITAET_UNGUELTIG",
            pfad,
            quelle,
            "Katalogschlüssel und ID müssen übereinstimmen; Anzeigenamen dürfen nicht leer sein.",
        );
    }
}

fn pruefe_grad(
    grad: Option<u8>,
    bereich: Option<&crate::Liturgiegradbereich>,
    geerbt: bool,
    pfad: &str,
    quelle: &Quellenreferenz,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    if (grad.is_some() && bereich.is_some())
        || (!geerbt && grad.is_none() && bereich.is_none())
        || bereich.is_some_and(|bereich| bereich.minimum >= bereich.maximum)
    {
        problem(probleme, "LITURGIE_GRAD_UNGUELTIG", pfad, quelle,
            "Ein Grundgrad ist entweder fest oder ein aufsteigender Bereich; nur Varianten dürfen den Grundgrad übernehmen.");
    }
}

fn pruefe_kultnamen(
    namen: &[crate::Liturgiekultname],
    paket: &Regelpaket,
    pfad: &str,
    quelle: &Quellenreferenz,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    let mut gesehen = BTreeSet::new();
    for (index, name) in namen.iter().enumerate() {
        let np = format!("{pfad}/kultnamen/{index}");
        if name.name.trim().is_empty()
            || name.kulte.is_empty()
            || !gesehen.insert(serde_json::to_string(name).expect("serialisierbarer Kultname"))
        {
            problem(probleme, "LITURGIE_KULTNAME_UNGUELTIG", &np, quelle,
                "Kultnamen benötigen einen Namen und belegte Kultzuordnungen; identische Einträge sind ungültig.");
        }
        pruefe_kulte(&name.kulte, paket, &format!("{np}/kulte"), quelle, probleme);
    }
}

fn pruefe_aliasnamen(
    aliase: &[String],
    pfad: &str,
    quelle: &Quellenreferenz,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    if aliase.iter().any(|name| name.trim().is_empty())
        || aliase.iter().collect::<BTreeSet<_>>().len() != aliase.len()
    {
        problem(
            probleme,
            "LITURGIE_ALIAS_UNGUELTIG",
            &format!("{pfad}/aliasnamen"),
            quelle,
            "Aliasnamen müssen nichtleer und eindeutig sein.",
        );
    }
}

fn pruefe_luecken<T: Serialize>(
    eintrag: &T,
    luecken: &[Liturgiequellenluecke],
    pfad: &str,
    quelle: &Quellenreferenz,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    let wert = serde_json::to_value(eintrag).expect("serialisierbarer Katalogeintrag");
    let mut felder = BTreeSet::new();
    for (index, luecke) in luecken.iter().enumerate() {
        if !felder.insert(&luecke.feld)
            || luecke.feld.starts_with('/')
            || luecke.feld.starts_with("offene_angaben")
            || wert.pointer(&format!("/{}", luecke.feld)).is_none()
        {
            problem(probleme, "LITURGIE_QUELLENLUECKE_UNGUELTIG", &format!("{pfad}/offene_angaben/{index}"), quelle,
                "Quellenlücken benötigen einen eindeutigen relativen JSON-Zeiger auf ein existierendes fachliches Feld.");
        }
    }
}

fn pruefe_belege<T: Serialize>(
    eintrag: &T,
    pfad: &str,
    quelle: &Quellenreferenz,
    paket: &Regelpaket,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    fn besuche(
        wert: &Value,
        pfad: &str,
        quelle: &Quellenreferenz,
        paket: &Regelpaket,
        probleme: &mut Vec<Regeldatenproblem>,
    ) {
        match wert {
            Value::Object(felder) => {
                if let Some(beleg) = felder.get("quelle").filter(|wert| !wert.is_null()) {
                    let beleg: Quellenreferenz =
                        serde_json::from_value(beleg.clone()).expect("typisierte Quelle");
                    if (beleg.buchseiten.is_empty()
                        && beleg
                            .hinweis
                            .as_ref()
                            .is_none_or(|hinweis| hinweis.trim().is_empty()))
                        || beleg.pdf_seiten.is_empty()
                        || beleg
                            .buchseiten
                            .iter()
                            .chain(&beleg.pdf_seiten)
                            .any(|s| s.von == 0 || s.von > s.bis)
                    {
                        problem(probleme, "LITURGIE_QUELLE_UNGUELTIG", &format!("{pfad}/quelle"), &beleg,
                            "Liturgieregeln benötigen positive, geordnete Seitenbereiche; unpaginierte Quellen brauchen PDF-Seiten und einen Hinweis.");
                    }
                }
                if felder
                    .get("text")
                    .is_some_and(|text| text.as_str().is_none_or(|text| text.trim().is_empty()))
                {
                    problem(
                        probleme,
                        "LITURGIE_KURZREGEL_LEER",
                        pfad,
                        quelle,
                        "Quellenbelegte Kurzregeln dürfen nicht leer sein.",
                    );
                }
                if felder.contains_key("status") && felder.contains_key("katalogart") {
                    let referenz =
                        serde_json::from_value(wert.clone()).expect("typisierte Katalogreferenz");
                    pruefe_referenz(&referenz, None, paket, pfad, quelle, probleme);
                }
                for (name, wert) in felder {
                    besuche(wert, &format!("{pfad}/{name}"), quelle, paket, probleme);
                }
            }
            Value::Array(werte) => {
                for (index, wert) in werte.iter().enumerate() {
                    besuche(wert, &format!("{pfad}/{index}"), quelle, paket, probleme);
                }
            }
            _ => {}
        }
    }
    besuche(
        &serde_json::to_value(eintrag).expect("serialisierbarer Katalogeintrag"),
        pfad,
        quelle,
        paket,
        probleme,
    );
}

fn pruefe_kulte(
    kulte: &[Liturgiekultzuordnung],
    paket: &Regelpaket,
    pfad: &str,
    quelle: &Quellenreferenz,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    let mut ziele = BTreeSet::new();
    for (index, kult) in kulte.iter().enumerate() {
        let kp = format!("{pfad}/{index}");
        if let Liturgiekultziel::Weihe { referenz } = &kult.ziel {
            pruefe_referenz(
                referenz,
                Some(Katalogart::Weihe),
                paket,
                &kp,
                quelle,
                probleme,
            );
        }
        if !ziele.insert(serde_json::to_string(kult).expect("serialisierbare Kultzuordnung")) {
            problem(
                probleme,
                "LITURGIE_KULT_DOPPELT",
                &kp,
                quelle,
                "Identische Kultzuordnungen dürfen nicht mehrfach vorkommen.",
            );
        }
    }
}

fn pruefe_wert(
    wert: &Liturgieregelwert,
    feld: &str,
    pfad: &str,
    quelle: &Quellenreferenz,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    let einheit = match wert {
        Liturgieregelwert::Fest { wert, einheit, .. } => {
            if !wert.is_finite() || (*wert < 0.0 && feld != "erschwernis") {
                problem(probleme, "LITURGIE_WERT_UNGUELTIG", pfad, quelle,
                    "Regelwerte müssen endlich und außerhalb von Probenzuschlägen nichtnegativ sein.");
            }
            Some(einheit)
        }
        Liturgieregelwert::Intervall {
            minimum,
            maximum,
            einheit,
            ..
        } => {
            if !minimum.is_finite()
                || !maximum.is_finite()
                || minimum > maximum
                || (*minimum < 0.0 && feld != "erschwernis")
            {
                problem(probleme, "LITURGIE_INTERVALL_UNGUELTIG", pfad, quelle,
                    "Intervalle benötigen endliche, geordnete Grenzen und außerhalb von Probenzuschlägen nichtnegative Werte.");
            }
            Some(einheit)
        }
        Liturgieregelwert::Formel {
            ausdruck, einheit, ..
        } => {
            if ausdruck.trim().is_empty() {
                problem(probleme, "LITURGIE_FORMEL_LEER", pfad, quelle,
                    "Eine variable Formel benötigt einen nichtleeren Ausdruck und einen Quellenbeleg.");
            }
            Some(einheit)
        }
        Liturgieregelwert::Kategorie { kategorien, .. } => {
            if feld != "reichweite"
                || kategorien.is_empty()
                || kategorien.iter().collect::<BTreeSet<_>>().len() != kategorien.len()
            {
                problem(probleme, "LITURGIE_REICHWEITENKATEGORIE_UNGUELTIG", pfad, quelle,
                    "Reichweitenkategorien sind ausschließlich für Reichweite zulässig und müssen eindeutig und nichtleer sein.");
            }
            None
        }
        Liturgieregelwert::Speziell { .. } => None,
        Liturgieregelwert::Augenblicklich { .. }
        | Liturgieregelwert::Dauerhaft { .. }
        | Liturgieregelwert::Bedingt { .. } => {
            if feld != "wirkungsdauer" {
                problem(
                    probleme,
                    "LITURGIE_DAUERART_UNGUELTIG",
                    pfad,
                    quelle,
                    "Augenblicklich, dauerhaft und bedingt sind ausschließlich Wirkungsdauerarten.",
                );
            }
            None
        }
    };
    if let Some(einheit) = einheit {
        let passt = match feld {
            "kosten/gesamt" | "kosten/davon_permanent" => *einheit == Liturgieeinheit::Kap,
            "ap_kosten" | "erwerb/ap_kosten" => *einheit == Liturgieeinheit::Ap,
            "erschwernis" => *einheit == Liturgieeinheit::Punkte,
            "reichweite" => matches!(einheit, Liturgieeinheit::Schritt | Liturgieeinheit::Meilen),
            _ => matches!(
                einheit,
                Liturgieeinheit::Aktionen
                    | Liturgieeinheit::Kampfrunden
                    | Liturgieeinheit::Spielrunden
                    | Liturgieeinheit::Sekunden
                    | Liturgieeinheit::Minuten
                    | Liturgieeinheit::Stunden
                    | Liturgieeinheit::Tage
                    | Liturgieeinheit::Wochen
                    | Liturgieeinheit::Monate
                    | Liturgieeinheit::Jahre
            ),
        };
        if !passt {
            problem(
                probleme,
                "LITURGIE_EINHEIT_UNGUELTIG",
                pfad,
                quelle,
                "Die Einheit muss zum beschriebenen Liturgiefeld passen.",
            );
        }
    }
}

fn pruefe_mirakelziel(
    ziel: &Mirakelziel,
    paket: &Regelpaket,
    pfad: &str,
    quelle: &Quellenreferenz,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    match ziel {
        Mirakelziel::Fertigkeit { referenz } => {
            pruefe_referenz(
                referenz,
                Some(Katalogart::Fertigkeit),
                paket,
                pfad,
                quelle,
                probleme,
            );
        }
        Mirakelziel::Gruppe { bezeichnung } if bezeichnung.trim().is_empty() => {
            problem(
                probleme,
                "WEIHE_MIRAKELGRUPPE_LEER",
                pfad,
                quelle,
                "Eine Mirakelgruppe benötigt eine belegte Bezeichnung.",
            );
        }
        Mirakelziel::Auswahl {
            anzahl,
            moeglichkeiten,
        } => {
            let mut gesehen = BTreeSet::new();
            if *anzahl == 0 || moeglichkeiten.is_empty() {
                problem(probleme, "WEIHE_MIRAKELAUSWAHL_UNGUELTIG", pfad, quelle,
                    "Eine Mirakelauswahl benötigt eine positive Anzahl und mindestens eine Möglichkeit.");
            }
            for (index, ziel) in moeglichkeiten.iter().enumerate() {
                if !gesehen
                    .insert(serde_json::to_string(ziel).expect("serialisierbares Mirakelziel"))
                {
                    problem(
                        probleme,
                        "WEIHE_MIRAKELAUSWAHL_UNGUELTIG",
                        pfad,
                        quelle,
                        "Möglichkeiten einer Mirakelauswahl müssen eindeutig sein.",
                    );
                }
                pruefe_mirakelziel(
                    ziel,
                    paket,
                    &format!("{pfad}/moeglichkeiten/{index}"),
                    quelle,
                    probleme,
                );
            }
            if !moeglichkeiten.iter().any(|ziel| {
                matches!(
                    ziel,
                    Mirakelziel::Gruppe { .. } | Mirakelziel::Auswahl { .. }
                )
            }) && usize::from(*anzahl) > moeglichkeiten.len()
            {
                problem(
                    probleme,
                    "WEIHE_MIRAKELAUSWAHL_UNGUELTIG",
                    pfad,
                    quelle,
                    "Eine endliche Auswahl kann nicht mehr Ziele wählen als angegeben.",
                );
            }
        }
        _ => {}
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
                    "LITURGIE_REFERENZ_UNGUELTIG",
                    pfad,
                    quelle,
                    "Die Referenz hat eine falsche Katalogart oder ihr Ziel fehlt im Paket.",
                );
                None
            } else {
                Some(id)
            }
        }
        RegeldatenKatalogreferenz::Ausstehend {
            katalogart,
            erwartete_id,
            detail,
            quelle: beleg,
            ..
        } => {
            if erwartet.is_some_and(|art| art != *katalogart)
                || matches!(katalogart, Katalogart::Liturgie | Katalogart::Weihe)
                || erwartete_id.is_none()
                || detail.as_ref().is_none_or(|text| text.trim().is_empty())
                || beleg.is_none()
            {
                problem(probleme, "LITURGIE_REFERENZ_UNAUFGELOEST", pfad, quelle,
                    "Interne Liturgie- und Kultverweise müssen aufgelöst sein; offene Fremdverweise benötigen ID, Begründung und Quelle.");
            }
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use super::*;
    use crate::{pruefe_regeldaten, Liturgiedokument};

    fn paketwert() -> Value {
        serde_json::from_str(include_str!(
            "../../rule-engine/tests/fixtures/neutral.rulepack.json"
        ))
        .unwrap()
    }

    fn paket(aendern: impl FnOnce(&mut Value)) -> Regelpaket {
        let mut wert = paketwert();
        aendern(&mut wert);
        serde_json::from_value(wert).unwrap()
    }

    fn liturgie(aendern: impl FnOnce(&mut Value)) -> Regelpaket {
        paket(|wert| aendern(&mut wert["kataloge"]["liturgie"]["neutrale-liturgie"]))
    }

    fn enthaelt(paket: &Regelpaket, code: &str) -> bool {
        pruefe_regeldaten(paket)
            .iter()
            .any(|problem| problem.code.as_str() == code)
    }

    #[test]
    fn neutrale_liturgie_und_kult_mit_mirakelauswahl_sind_gueltig() {
        assert!(pruefe_regeldaten(&paket(|_| {})).is_empty());
    }

    #[test]
    fn unpaginierte_errata_benoetigen_pdf_seiten_und_einen_hinweis() {
        let unpaginiert = liturgie(|l| {
            l["errata"] = json!([{"text":"Eine neutrale Korrektur.",
                "quelle":{"quelle_id":"neutrale-errata","buchseiten":[],
                    "pdf_seiten":[{"von":1,"bis":2}],"hinweis":"Unpaginierte Quelle; PDF-Zählung."}}]);
        });
        assert!(pruefe_regeldaten(&unpaginiert).is_empty());
        let ohne_seiten = liturgie(|l| {
            l["wirkung"]["quelle"]["buchseiten"] = json!([]);
            l["wirkung"]["quelle"]["pdf_seiten"] = json!([]);
        });
        assert!(enthaelt(&ohne_seiten, "LITURGIE_QUELLE_UNGUELTIG"));
    }

    #[test]
    fn variable_kosten_und_alle_dauerarten_bleiben_quellenbelegt() {
        for art in ["augenblicklich", "dauerhaft", "bedingt"] {
            let paket = liturgie(|liturgie| {
                liturgie["kosten"]["gesamt"] = json!({
                    "art":"formel","ausdruck":"LkP* + 2","einheit":"kap",
                    "regel":liturgie["kosten"]["regel"].clone()
                });
                liturgie["wirkungsdauer"] = json!({"art":art,"regel":liturgie["wirkung"].clone()});
            });
            assert!(pruefe_regeldaten(&paket).is_empty());
        }
        let paket = liturgie(|liturgie| {
            liturgie["kosten"]["gesamt"] =
                json!({"art":"dauerhaft","regel":liturgie["wirkung"].clone()});
        });
        assert!(enthaelt(&paket, "LITURGIE_DAUERART_UNGUELTIG"));
    }

    #[test]
    fn kosten_pruefen_einheit_vorzeichen_und_permanenten_anteil() {
        let falsche_einheit = liturgie(|l| l["kosten"]["gesamt"]["einheit"] = json!("ap"));
        assert!(enthaelt(&falsche_einheit, "LITURGIE_EINHEIT_UNGUELTIG"));
        let negativer_wert = liturgie(|l| l["kosten"]["gesamt"]["wert"] = json!(-1));
        assert!(enthaelt(&negativer_wert, "LITURGIE_WERT_UNGUELTIG"));
        let zu_viel_permanent = liturgie(|l| l["kosten"]["davon_permanent"]["wert"] = json!(6));
        assert!(enthaelt(
            &zu_viel_permanent,
            "LITURGIE_PERMANENTE_KOSTEN_UNGUELTIG"
        ));
        let erleichterung = liturgie(|l| l["varianten"][0]["erschwernis"]["wert"] = json!(-2));
        assert!(pruefe_regeldaten(&erleichterung).is_empty());
    }

    #[test]
    fn intervalle_benoetigen_geordnete_grenzen() {
        for (minimum, maximum, gueltig) in [(1, 3, true), (3, 1, false), (-1, 3, false)] {
            let paket = liturgie(|l| {
                l["ritualdauer"] = json!({"art":"intervall","minimum":minimum,"maximum":maximum,
                    "einheit":"stunden","quelle":l["quelle"].clone()});
            });
            assert_eq!(enthaelt(&paket, "LITURGIE_INTERVALL_UNGUELTIG"), !gueltig);
        }
    }

    #[test]
    fn ziel_und_reichweitenkategorien_bleiben_eindeutig_und_feldgebunden() {
        let gueltig = liturgie(|l| {
            l["ziel"]["kategorien"] = json!(["p", "z"]);
            l["reichweite"] = json!({"art":"kategorie","kategorien":["beruehrung","sicht"],
                "regel":l["ziel"]["regel"].clone()});
        });
        assert!(pruefe_regeldaten(&gueltig).is_empty());
        let doppelt = liturgie(|l| l["ziel"]["kategorien"] = json!(["p", "p"]));
        assert!(enthaelt(&doppelt, "LITURGIE_ZIEL_UNGUELTIG"));
        let falsches_feld = liturgie(|l| {
            l["kosten"]["gesamt"] = json!({"art":"kategorie","kategorien":["sicht"],
                "regel":l["wirkung"].clone()});
        });
        assert!(enthaelt(
            &falsches_feld,
            "LITURGIE_REICHWEITENKATEGORIE_UNGUELTIG"
        ));
    }

    #[test]
    fn gradbereiche_ersetzen_feste_grade_und_varianten_duerfen_uebernehmen() {
        let bereich = liturgie(|l| {
            l["grad"] = Value::Null;
            l["grad_bereich"] = json!({"minimum":2,"maximum":6});
            l["varianten"][0]["grad"] = Value::Null;
        });
        assert!(pruefe_regeldaten(&bereich).is_empty());
        let doppelt = liturgie(|l| l["grad_bereich"] = json!({"minimum":2,"maximum":6}));
        assert!(enthaelt(&doppelt, "LITURGIE_GRAD_UNGUELTIG"));
        let umgekehrt = liturgie(|l| {
            l["grad"] = Value::Null;
            l["grad_bereich"] = json!({"minimum":6,"maximum":2});
        });
        assert!(enthaelt(&umgekehrt, "LITURGIE_GRAD_UNGUELTIG"));
        let hoher_effektiver_grad = liturgie(|l| l["varianten"][0]["grad"] = json!(8));
        assert!(pruefe_regeldaten(&hoher_effektiver_grad).is_empty());
    }

    #[test]
    fn variantenvoraussetzungen_und_aenderungen_duerfen_nicht_verloren_gehen() {
        let leer = liturgie(|l| l["varianten"][0]["voraussetzungen"][0]["text"] = json!(" "));
        assert!(enthaelt(&leer, "LITURGIE_KURZREGEL_LEER"));
        let ohne_beleg = liturgie(|l| {
            l["varianten"][0]["voraussetzungen"][0]["quelle"]["buchseiten"] = json!([])
        });
        assert!(enthaelt(&ohne_beleg, "LITURGIE_QUELLE_UNGUELTIG"));
        let ohne_aenderung = liturgie(|l| l["varianten"][0]["aenderungen"] = json!([]));
        assert!(enthaelt(
            &ohne_aenderung,
            "LITURGIE_VARIANTENAENDERUNG_UNGUELTIG"
        ));
        let doppelte_id = liturgie(|l| {
            let variante = l["varianten"][0].clone();
            l["varianten"].as_array_mut().unwrap().push(variante);
        });
        assert!(enthaelt(&doppelte_id, "LITURGIE_VARIANTE_UNGUELTIG"));
        let ohne_gradbeleg = liturgie(|l| {
            l["varianten"][0]["aenderungen"]
                .as_array_mut()
                .unwrap()
                .remove(0);
        });
        assert!(enthaelt(&ohne_gradbeleg, "LITURGIE_VARIANTENGRAD_UNBELEGT"));
    }

    #[test]
    fn variantenreferenzen_werden_bis_zum_nested_ziel_geprueft() {
        for (variante, gueltig) in [("neutrale-variante", true), ("fehlende-variante", false)] {
            let paket = liturgie(|l| {
                l["variantenreferenzen"] = json!([{
                    "liturgie":{"status":"aufgeloest","katalogart":"liturgie","id":"neutrale-liturgie"},
                    "variante":variante,"quelle":l["quelle"].clone()
                }]);
            });
            assert_eq!(
                enthaelt(&paket, "LITURGIE_VARIANTENREFERENZ_UNGUELTIG"),
                !gueltig
            );
        }
    }

    #[test]
    fn interne_referenzen_sind_geschlossen_fremdreferenzen_benoetigen_begruendung() {
        for (art, detail, gueltig) in [
            (
                "liturgie",
                "Eine fremde Liturgie ist noch nicht erfasst.",
                false,
            ),
            (
                "ritual",
                "Ein belegter Fremdkatalog wird separat erfasst.",
                true,
            ),
            ("ritual", "", false),
        ] {
            let paket = liturgie(|l| {
                l["referenzen"] = json!([{"status":"ausstehend","katalogart":art,
                    "erwartete_id":"fremdes-ziel","anzeig_name":"Fremdes Ziel","grund":"katalogeintrag-fehlt",
                    "detail":detail,"quelle":l["quelle"].clone()}]);
            });
            assert_eq!(enthaelt(&paket, "LITURGIE_REFERENZ_UNAUFGELOEST"), !gueltig);
        }
    }

    #[test]
    fn quellenluecken_muessen_eindeutige_existierende_felder_benennen() {
        for (feld, gueltig) in [
            ("kosten/gesamt", true),
            ("fehlend", false),
            ("/kosten", false),
        ] {
            let paket = liturgie(|l| {
                l["offene_angaben"] = json!([{"feld":feld,"regel":l["wirkung"].clone()}]);
            });
            assert_eq!(
                enthaelt(&paket, "LITURGIE_QUELLENLUECKE_UNGUELTIG"),
                !gueltig
            );
        }
        let doppelt = liturgie(|l| {
            let luecke = json!({"feld":"wirkung","regel":l["wirkung"].clone()});
            l["offene_angaben"] = json!([luecke.clone(), luecke]);
        });
        assert!(enthaelt(&doppelt, "LITURGIE_QUELLENLUECKE_UNGUELTIG"));
    }

    #[test]
    fn nur_hochschamanen_duerfen_eine_ritualkenntnis_als_anwendungskenntnis_nutzen() {
        for hochschamane in [false, true] {
            let paket = paket(|p| {
                p["kataloge"]["fertigkeit"]["neutrale-liturgiekenntnis"]["art"] =
                    json!("ritualkenntnis");
                let kenntnis = p["kataloge"]["fertigkeit"]["neutrale-liturgiekenntnis"]
                    .as_object_mut()
                    .unwrap();
                let eigenschaften = kenntnis.remove("eigenschaftsprobe").unwrap();
                kenntnis.insert(
                    "probe".to_owned(),
                    json!({"art":"fest","eigenschaften":eigenschaften}),
                );
                if hochschamane {
                    p["kataloge"]["weihe"]["neutrale-weihe"]["gruppen"] = json!(["hochschamanen"]);
                }
            });
            assert_eq!(enthaelt(&paket, "WEIHE_KENNTNIS_UNGUELTIG"), !hochschamane);
        }
    }

    #[test]
    fn mirakelauswahl_unterscheidet_endliche_ziele_und_offene_gruppen() {
        let gruppe = paket(|p| {
            p["kataloge"]["weihe"]["neutrale-weihe"]["mirakel_plus"][1]["ziel"]["anzahl"] =
                json!(11);
        });
        assert!(pruefe_regeldaten(&gruppe).is_empty());
        let endliche = paket(|p| {
            let ziel = &mut p["kataloge"]["weihe"]["neutrale-weihe"]["mirakel_plus"][1]["ziel"];
            ziel["anzahl"] = json!(2);
            ziel["moeglichkeiten"].as_array_mut().unwrap().pop();
        });
        assert!(enthaelt(&endliche, "WEIHE_MIRAKELAUSWAHL_UNGUELTIG"));
    }

    #[test]
    fn primaere_segnung_muss_zugaengliche_segnung_sein() {
        let pruefen = |segnung: bool| {
            paket(|p| {
                p["kataloge"]["weihe"]["neutrale-weihe"]["primaere_segnung"] =
                    json!({"status":"aufgeloest","katalogart":"liturgie","id":"neutrale-liturgie"});
                if segnung {
                    p["kataloge"]["liturgie"]["neutrale-liturgie"]["art"] = json!("segnung");
                }
            })
        };
        assert!(pruefe_regeldaten(&pruefen(true)).is_empty());
        assert!(enthaelt(
            &pruefen(false),
            "WEIHE_PRIMAERE_SEGNUNG_UNGUELTIG"
        ));
    }

    #[test]
    fn neue_pflichtfelder_und_alte_schemaversionen_werden_strikt_geprueft() {
        let aktuell = json!({"schema_version":7,"katalogart":"liturgie",
            "eintrag":paketwert()["kataloge"]["liturgie"]["neutrale-liturgie"].clone()});
        assert!(serde_json::from_value::<Liturgiedokument>(aktuell.clone()).is_ok());
        let mut alt = aktuell.clone();
        alt["schema_version"] = json!(4);
        assert!(serde_json::from_value::<Liturgiedokument>(alt).is_err());
        for feld in ["grad", "grad_bereich", "kultnamen", "wirkung", "varianten"] {
            let mut fehlend = aktuell.clone();
            fehlend["eintrag"].as_object_mut().unwrap().remove(feld);
            assert!(
                serde_json::from_value::<Liturgiedokument>(fehlend).is_err(),
                "{feld}"
            );
        }
    }
}
