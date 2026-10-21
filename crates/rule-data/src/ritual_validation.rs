use std::collections::BTreeSet;

use heldenprogramm_domain::{Fertigkeitsart, Katalogart, Quellenreferenz};
use serde::Serialize;
use serde_json::Value;

use crate::{validation::problem, *};

pub(crate) fn pruefe_ritual(
    id: &str,
    ritual: &Ritualeintrag,
    paket: &Regelpaket,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    let pfad = format!("/kataloge/ritual/{id}");
    let quelle = &ritual.quelle;
    if ritual.id.as_str() != id || ritual.anzeig_name.trim().is_empty() {
        problem(probleme, "RITUAL_IDENTITAET_UNGUELTIG", &pfad, quelle,
            "Katalogschlüssel und Ritual-ID müssen übereinstimmen; der Anzeigename darf nicht leer sein.");
    }
    if ritual.grad == Some(0)
        || (ritual.art == Ritualart::Schamanenritual
            && (ritual.grad.is_none() || ritual.aufstufung.is_none()))
    {
        problem(probleme, "RITUAL_GRAD_UNGUELTIG", &pfad, quelle,
            "Ritualgrade müssen positiv sein; Schamanenrituale benötigen Grundgrad und ausdrückliche Aufstufungsregel.");
    }
    pruefe_belege(ritual, &pfad, quelle, paket, probleme);
    pruefe_aliasnamen(&ritual.aliasnamen, &pfad, quelle, probleme);
    pruefe_zugang(
        &ritual.zugang,
        &format!("{pfad}/zugang"),
        quelle,
        paket,
        probleme,
    );
    for (index, verbreitung) in ritual.verbreitung.iter().enumerate() {
        let vp = format!("{pfad}/verbreitung/{index}");
        if let Some(tradition) = &verbreitung.tradition {
            pruefe_referenz(
                tradition,
                Some(Katalogart::Tradition),
                &vp,
                quelle,
                paket,
                probleme,
            );
        }
        pruefe_wert(&verbreitung.grad, "grad", &vp, quelle, probleme);
    }
    for (feld, wert) in [
        ("ap_kosten", &ritual.erwerb.ap_kosten),
        ("reichweite", &ritual.reichweite),
        ("wirkungsdauer", &ritual.wirkungsdauer),
    ] {
        pruefe_wert(wert, feld, &format!("{pfad}/{feld}"), quelle, probleme);
    }
    let mut phasen = BTreeSet::new();
    if ritual.phasen.is_empty() {
        problem(
            probleme,
            "RITUAL_PHASEN_LEER",
            &pfad,
            quelle,
            "Ein Ritual benötigt mindestens eine belegte Anwendungsphase.",
        );
    }
    for (index, phase) in ritual.phasen.iter().enumerate() {
        let pp = format!("{pfad}/phasen/{index}");
        if !phasen.insert(&phase.id) {
            problem(
                probleme,
                "RITUAL_PHASE_DOPPELT",
                &pp,
                quelle,
                "Anwendungsphasen benötigen innerhalb des Rituals eindeutige IDs.",
            );
        }
        pruefe_probe(
            &phase.probe,
            &format!("{pp}/probe"),
            quelle,
            paket,
            probleme,
        );
        pruefe_wert(
            &phase.dauer,
            "dauer",
            &format!("{pp}/dauer"),
            quelle,
            probleme,
        );
        let mut ressourcen = BTreeSet::new();
        for (kostenindex, kosten) in phase.kosten.iter().enumerate() {
            let kp = format!("{pp}/kosten/{kostenindex}");
            if !ressourcen.insert((kosten.ressource, kosten.wiederkehrend)) {
                problem(
                    probleme,
                    "RITUAL_KOSTEN_DOPPELT",
                    &kp,
                    quelle,
                    "Kosten derselben Ressource und Wiederkehr müssen zusammengefasst werden.",
                );
            }
            let feld = match kosten.ressource {
                Ritualressource::Asp => "asp",
                Ritualressource::Lep => "lep",
                Ritualressource::Aup => "aup",
                Ritualressource::Ap => "ap_kosten",
                Ritualressource::Sonstige => "sonstige",
            };
            pruefe_wert(
                &kosten.gesamt,
                feld,
                &format!("{kp}/gesamt"),
                quelle,
                probleme,
            );
            pruefe_wert(
                &kosten.davon_permanent,
                feld,
                &format!("{kp}/davon_permanent"),
                quelle,
                probleme,
            );
            if let (
                Ritualregelwert::Fest { wert: gesamt, .. },
                Ritualregelwert::Fest {
                    wert: permanent, ..
                },
            ) = (&kosten.gesamt, &kosten.davon_permanent)
            {
                if permanent > gesamt {
                    problem(probleme, "RITUAL_PERMANENTE_KOSTEN_UNGUELTIG", &kp, quelle,
                        "Der enthaltene permanente Anteil darf die gesamten Kosten nicht überschreiten.");
                }
            }
        }
    }
    if ritual.art == Ritualart::Vertrautenzauber
        && ritual.zugang.ausfuehrender != Ritualausfuehrender::Vertrautentier
    {
        problem(
            probleme,
            "RITUAL_AUSFUEHRENDER_UNGUELTIG",
            &pfad,
            quelle,
            "Vertrautenzauber werden durch das Vertrautentier ausgeführt.",
        );
    }
    let zeichenart = matches!(
        ritual.art,
        Ritualart::Arkanoglyphe
            | Ritualart::Zusatzzeichen
            | Ritualart::Bannkreis
            | Ritualart::Schutzkreis
            | Ritualart::Rune
    );
    if zeichenart != ritual.zeichen.is_some()
        || (ritual.art == Ritualart::Objekt && ritual.objekt.is_none())
    {
        problem(
            probleme,
            "RITUAL_ARTDETAILS_FEHLEN",
            &pfad,
            quelle,
            "Zeichenarten benötigen Zeichendetails; Objektrituale benötigen Objektdetails.",
        );
    }
    if let Some(objekt) = &ritual.objekt {
        for (feld, wert) in [
            ("kapazitaet", &objekt.kapazitaet),
            ("belegung", &objekt.belegung),
        ] {
            pruefe_wert(
                wert,
                feld,
                &format!("{pfad}/objekt/{feld}"),
                quelle,
                probleme,
            );
        }
        if let (
            Ritualregelwert::Fest {
                wert: kapazitaet,
                einheit: kapazitaetseinheit,
                ..
            },
            Ritualregelwert::Fest {
                wert: belegung,
                einheit: belegungseinheit,
                ..
            },
        ) = (&objekt.kapazitaet, &objekt.belegung)
        {
            if kapazitaetseinheit != belegungseinheit {
                problem(probleme, "RITUAL_KAPAZITAET_EINHEIT_ABWEICHEND", &format!("{pfad}/objekt"), quelle,
                    "Kapazität und Belegung müssen dieselbe Zähleinheit verwenden; Ritualplätze sind keine Volumenpunkte.");
            } else if belegung > kapazitaet {
                problem(
                    probleme,
                    "RITUAL_KAPAZITAET_UEBERSCHRITTEN",
                    &format!("{pfad}/objekt"),
                    quelle,
                    "Die feste Belegung darf die feste Objektkapazität nicht überschreiten.",
                );
            }
        }
        for referenz in &objekt.gegenstaende {
            pruefe_referenz(
                referenz,
                Some(Katalogart::Ausruestung),
                &format!("{pfad}/objekt/gegenstaende"),
                quelle,
                paket,
                probleme,
            );
        }
        for referenz in objekt
            .vorausgehende_rituale
            .iter()
            .chain(&objekt.ausschluesse)
        {
            pruefe_referenz(
                referenz,
                Some(Katalogart::Ritual),
                &format!("{pfad}/objekt"),
                quelle,
                paket,
                probleme,
            );
            if matches!(referenz, RegeldatenKatalogreferenz::Aufgeloest { id, .. } if *id == ritual.id)
            {
                problem(
                    probleme,
                    "RITUAL_OBJEKTSELBSTVERWEIS",
                    &format!("{pfad}/objekt"),
                    quelle,
                    "Ein Ritual kann sich weder selbst voraussetzen noch selbst ausschließen.",
                );
            }
        }
    }
    if let Some(zeichen) = &ritual.zeichen {
        pruefe_wert(
            &zeichen.komplexitaet,
            "komplexitaet",
            &format!("{pfad}/zeichen/komplexitaet"),
            quelle,
            probleme,
        );
        for referenz in &zeichen.zusatzzeichen {
            pruefe_referenz(
                referenz,
                Some(Katalogart::Ritual),
                &format!("{pfad}/zeichen/zusatzzeichen"),
                quelle,
                paket,
                probleme,
            );
            if let RegeldatenKatalogreferenz::Aufgeloest { id, .. } = referenz {
                if !paket
                    .kataloge
                    .ritual
                    .get(id)
                    .is_some_and(|eintrag| eintrag.art == Ritualart::Zusatzzeichen)
                {
                    problem(probleme, "RITUAL_ZUSATZZEICHEN_UNGUELTIG", &format!("{pfad}/zeichen/zusatzzeichen"), quelle,
                        "Zusatzzeichen müssen eigenständige Ritualeinträge der Art Zusatzzeichen adressieren.");
                }
            }
        }
    }
    if ritual.merkmale.iter().collect::<BTreeSet<_>>().len() != ritual.merkmale.len() {
        problem(
            probleme,
            "RITUAL_MERKMAL_DOPPELT",
            &format!("{pfad}/merkmale"),
            quelle,
            "Ritualmerkmale müssen eindeutig sein.",
        );
    }
    let mut varianten = BTreeSet::new();
    for (index, variante) in ritual.varianten.iter().enumerate() {
        let vp = format!("{pfad}/varianten/{index}");
        if !varianten.insert(&variante.id) || variante.anzeig_name.trim().is_empty() {
            problem(
                probleme,
                "RITUAL_VARIANTE_UNGUELTIG",
                &vp,
                quelle,
                "Varianten benötigen eindeutige IDs und nichtleere Anzeigenamen.",
            );
        }
        if variante.grad == Some(0)
            || (variante.grad.is_some()
                && variante.grad != ritual.grad
                && !variante
                    .aenderungen
                    .iter()
                    .any(|a| a.feld == Ritualvariantenfeld::Grad))
        {
            problem(
                probleme,
                "RITUAL_VARIANTENGRAD_UNGUELTIG",
                &vp,
                quelle,
                "Ein abweichender Variantengrad muss positiv und als Änderung benannt sein.",
            );
        }
        pruefe_aliasnamen(&variante.aliasnamen, &vp, quelle, probleme);
        if let Some(zugang) = &variante.zugang {
            pruefe_zugang(zugang, &format!("{vp}/zugang"), quelle, paket, probleme);
        }
        pruefe_wert(
            &variante.ap_kosten,
            "ap_kosten",
            &format!("{vp}/ap_kosten"),
            quelle,
            probleme,
        );
        pruefe_wert(
            &variante.erschwernis,
            "modifikator",
            &format!("{vp}/erschwernis"),
            quelle,
            probleme,
        );
        let mut felder = BTreeSet::new();
        if variante.aenderungen.is_empty()
            || variante.aenderungen.iter().any(|a| !felder.insert(a.feld))
        {
            problem(probleme, "RITUAL_VARIANTENAENDERUNG_UNGUELTIG", &vp, quelle,
                "Varianten müssen mindestens eine Änderung benennen und dürfen Änderungsfelder nicht doppelt angeben.");
        }
        if variante.zugang.is_some() && !felder.contains(&Ritualvariantenfeld::Zugang) {
            problem(
                probleme,
                "RITUAL_VARIANTENZUGANG_UNBELEGT",
                &vp,
                quelle,
                "Abweichender Variantenzugang muss unter den Änderungen benannt werden.",
            );
        }
    }
    let mut variantenreferenzen = BTreeSet::new();
    for (index, referenz) in ritual.variantenreferenzen.iter().enumerate() {
        let rp = format!("{pfad}/variantenreferenzen/{index}");
        pruefe_referenz(
            &referenz.ritual,
            Some(Katalogart::Ritual),
            &rp,
            quelle,
            paket,
            probleme,
        );
        if let RegeldatenKatalogreferenz::Aufgeloest { id, .. } = &referenz.ritual {
            if !variantenreferenzen.insert((id, &referenz.variante))
                || !paket
                    .kataloge
                    .ritual
                    .get(id)
                    .is_some_and(|r| r.varianten.iter().any(|v| v.id == referenz.variante))
            {
                problem(
                    probleme,
                    "RITUAL_VARIANTENREFERENZ_UNGUELTIG",
                    &rp,
                    quelle,
                    "Ritualvariantenreferenzen müssen vorhandene Varianten eindeutig adressieren.",
                );
            }
        }
    }
    let wert = serde_json::to_value(ritual).expect("serialisierbares Ritual");
    let mut luecken = BTreeSet::new();
    for (index, luecke) in ritual.offene_angaben.iter().enumerate() {
        if !luecken.insert(luecke.feld.as_str())
            || luecke.feld.starts_with('/')
            || luecke.feld.starts_with("offene_angaben")
            || wert.pointer(&format!("/{}", luecke.feld)).is_none()
        {
            problem(probleme, "RITUAL_QUELLENLUECKE_UNGUELTIG", &format!("{pfad}/offene_angaben/{index}"), quelle,
                "Quellenlücken benötigen eindeutige relative JSON-Zeiger auf existierende fachliche Felder.");
        }
    }
    pruefe_offene_werte(&wert, "", &luecken, &pfad, quelle, probleme);
}

fn pruefe_offene_werte(
    wert: &Value,
    feld: &str,
    luecken: &BTreeSet<&str>,
    pfad: &str,
    quelle: &Quellenreferenz,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    match wert {
        Value::Object(objekt) => {
            if objekt.get("art").and_then(Value::as_str) == Some("ungeklaert")
                && !luecken.contains(feld)
            {
                problem(
                    probleme,
                    "RITUAL_QUELLENLUECKE_NICHT_DOKUMENTIERT",
                    &format!("{pfad}/{feld}"),
                    quelle,
                    "Ein ausdrücklich ungeklärter Wert benötigt eine feldbezogene Quellenlücke.",
                );
            }
            for (name, wert) in objekt {
                let next = if feld.is_empty() {
                    name.clone()
                } else {
                    format!("{feld}/{name}")
                };
                pruefe_offene_werte(wert, &next, luecken, pfad, quelle, probleme);
            }
        }
        Value::Array(werte) => {
            for (index, wert) in werte.iter().enumerate() {
                pruefe_offene_werte(
                    wert,
                    &format!("{feld}/{index}"),
                    luecken,
                    pfad,
                    quelle,
                    probleme,
                );
            }
        }
        _ => {}
    }
}

fn pruefe_aliasnamen(
    aliase: &[String],
    pfad: &str,
    quelle: &Quellenreferenz,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    if aliase.iter().any(|alias| alias.trim().is_empty())
        || aliase.iter().collect::<BTreeSet<_>>().len() != aliase.len()
    {
        problem(
            probleme,
            "RITUAL_ALIAS_UNGUELTIG",
            pfad,
            quelle,
            "Aliasnamen müssen nichtleer und eindeutig sein.",
        );
    }
}

fn pruefe_zugang(
    zugang: &Ritualzugang,
    pfad: &str,
    quelle: &Quellenreferenz,
    paket: &Regelpaket,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    if zugang.art == Ritualzugangsart::Traditionsgebunden && zugang.traditionen.is_empty() {
        problem(
            probleme,
            "RITUAL_ZUGANG_LEER",
            pfad,
            quelle,
            "Traditionsgebundener Zugang benötigt mindestens eine ausdrückliche Tradition.",
        );
    }
    for (refs, art) in [
        (&zugang.traditionen, Katalogart::Tradition),
        (&zugang.repraesentationen, Katalogart::Repraesentation),
        (&zugang.ritualkenntnisse, Katalogart::Fertigkeit),
    ] {
        let mut gesehen = BTreeSet::new();
        for referenz in refs {
            pruefe_referenz(referenz, Some(art), pfad, quelle, paket, probleme);
            if !gesehen.insert(serde_json::to_string(referenz).expect("serialisierbare Referenz")) {
                problem(
                    probleme,
                    "RITUAL_ZUGANG_DOPPELT",
                    pfad,
                    quelle,
                    "Zugangsreferenzen müssen eindeutig sein.",
                );
            }
            if art == Katalogart::Fertigkeit {
                pruefe_ritualkenntnisreferenz(referenz, pfad, quelle, paket, probleme);
            }
        }
    }
}

fn pruefe_ritualkenntnisreferenz(
    referenz: &RegeldatenKatalogreferenz,
    pfad: &str,
    quelle: &Quellenreferenz,
    paket: &Regelpaket,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    if !matches!(referenz, RegeldatenKatalogreferenz::Aufgeloest { katalogart: Katalogart::Fertigkeit, id }
        if paket.kataloge.fertigkeit.get(id).is_some_and(|f| f.art() == Fertigkeitsart::Ritualkenntnis))
    {
        problem(probleme, "RITUAL_KENNTNIS_UNGUELTIG", pfad, quelle,
            "Eine Ritualkenntnisreferenz muss eine vorhandene Fertigkeit der Art Ritualkenntnis adressieren.");
    }
}

pub(crate) fn pruefe_kenntnis(
    probe: &Ritualkenntnisprobe,
    pfad: &str,
    quelle: &Quellenreferenz,
    paket: &Regelpaket,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    pruefe_belege(probe, pfad, quelle, paket, probleme);
}

fn pruefe_probe(
    probe: &Ritualprobe,
    pfad: &str,
    quelle: &Quellenreferenz,
    paket: &Regelpaket,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    match probe {
        Ritualprobe::Eigenschaft { modifikator, .. } => {
            pruefe_wert(modifikator, "modifikator", pfad, quelle, probleme)
        }
        Ritualprobe::Fertigkeit {
            fertigkeiten,
            modifikator,
            ..
        } => {
            if fertigkeiten.is_empty() {
                problem(
                    probleme,
                    "RITUAL_PROBE_LEER",
                    pfad,
                    quelle,
                    "Eine Fertigkeitsprobe benötigt mindestens eine Fertigkeit.",
                );
            }
            let mut gesehen = BTreeSet::new();
            for referenz in fertigkeiten {
                pruefe_referenz(
                    referenz,
                    Some(Katalogart::Fertigkeit),
                    pfad,
                    quelle,
                    paket,
                    probleme,
                );
                if !gesehen
                    .insert(serde_json::to_string(referenz).expect("serialisierbare Referenz"))
                {
                    problem(
                        probleme,
                        "RITUAL_PROBE_DOPPELT",
                        pfad,
                        quelle,
                        "Fertigkeitsalternativen müssen eindeutig sein.",
                    );
                }
            }
            pruefe_wert(modifikator, "modifikator", pfad, quelle, probleme);
        }
        Ritualprobe::Kombiniert { proben, .. } | Ritualprobe::Alternativ { proben, .. } => {
            if proben.len() < 2 {
                problem(probleme, "RITUAL_MEHRTEILIGE_PROBE_UNGUELTIG", pfad, quelle,
                    "Kombinationen und Alternativen benötigen mindestens zwei ausdrücklich benannte Proben.");
            }
            for (index, probe) in proben.iter().enumerate() {
                pruefe_probe(
                    probe,
                    &format!("{pfad}/proben/{index}"),
                    quelle,
                    paket,
                    probleme,
                );
            }
        }
        _ => {}
    }
}

fn pruefe_wert(
    wert: &Ritualregelwert,
    feld: &str,
    pfad: &str,
    quelle: &Quellenreferenz,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    let einheit = match wert {
        Ritualregelwert::Fest { wert, einheit, .. } => {
            if !wert.is_finite() || (*wert < 0.0 && feld != "modifikator") {
                problem(probleme, "RITUAL_WERT_UNGUELTIG", pfad, quelle,
                    "Regelwerte müssen endlich und außerhalb von Probenzuschlägen nichtnegativ sein.");
            }
            Some(einheit)
        }
        Ritualregelwert::Intervall {
            minimum,
            maximum,
            einheit,
            ..
        } => {
            if !minimum.is_finite()
                || !maximum.is_finite()
                || minimum > maximum
                || (*minimum < 0.0 && feld != "modifikator")
            {
                problem(probleme, "RITUAL_INTERVALL_UNGUELTIG", pfad, quelle,
                    "Intervalle benötigen endliche, geordnete Grenzen und außerhalb von Probenzuschlägen nichtnegative Werte.");
            }
            Some(einheit)
        }
        Ritualregelwert::Formel {
            ausdruck, einheit, ..
        } => {
            if ausdruck.trim().is_empty() {
                problem(
                    probleme,
                    "RITUAL_FORMEL_LEER",
                    pfad,
                    quelle,
                    "Variable Formeln benötigen einen nichtleeren Ausdruck.",
                );
            }
            Some(einheit)
        }
        Ritualregelwert::Augenblicklich { .. }
        | Ritualregelwert::Dauerhaft { .. }
        | Ritualregelwert::Bedingt { .. }
        | Ritualregelwert::Aufrechterhalten { .. } => {
            if feld != "wirkungsdauer" {
                problem(
                    probleme,
                    "RITUAL_DAUERART_UNGUELTIG",
                    pfad,
                    quelle,
                    "Wirkungsdauerarten dürfen nur die Wirkungsdauer beschreiben.",
                );
            }
            None
        }
        _ => None,
    };
    if let Some(einheit) = einheit {
        let passt = match feld {
            "asp" => *einheit == Ritualeinheit::Asp,
            "lep" => *einheit == Ritualeinheit::Lep,
            "aup" => *einheit == Ritualeinheit::Aup,
            "ap_kosten" => *einheit == Ritualeinheit::Ap,
            "modifikator" | "komplexitaet" | "grad" => *einheit == Ritualeinheit::Punkte,
            "kapazitaet" | "belegung" => matches!(
                einheit,
                Ritualeinheit::Volumenpunkte | Ritualeinheit::Rituale
            ),
            "reichweite" => matches!(einheit, Ritualeinheit::Schritt | Ritualeinheit::Meilen),
            "sonstige" => true,
            _ => matches!(
                einheit,
                Ritualeinheit::Aktionen
                    | Ritualeinheit::Kampfrunden
                    | Ritualeinheit::Spielrunden
                    | Ritualeinheit::Zeiteinheiten
                    | Ritualeinheit::Sekunden
                    | Ritualeinheit::Minuten
                    | Ritualeinheit::Stunden
                    | Ritualeinheit::Tage
                    | Ritualeinheit::Wochen
                    | Ritualeinheit::Monate
                    | Ritualeinheit::Jahre
            ),
        };
        if !passt {
            problem(
                probleme,
                "RITUAL_EINHEIT_UNGUELTIG",
                pfad,
                quelle,
                "Die Einheit muss zum beschriebenen Ritualfeld passen.",
            );
        }
    }
}

pub(crate) fn pruefe_profession(
    profession: &Professionseintrag,
    paket: &Regelpaket,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    let Some(ritual) = &profession.ritualpaket else {
        return;
    };
    let pfad = format!(
        "/kataloge/profession/{}/ritualpaket",
        profession.id.as_str()
    );
    let quelle = &profession.quelle;
    pruefe_belege(ritual, &pfad, quelle, paket, probleme);
    pruefe_referenz(
        &ritual.tradition,
        Some(Katalogart::Tradition),
        &pfad,
        quelle,
        paket,
        probleme,
    );
    let mut kenntnisse = BTreeSet::new();
    for (index, kenntnis) in ritual.ritualkenntnisse.iter().enumerate() {
        let kp = format!("{pfad}/ritualkenntnisse/{index}");
        pruefe_ritualkenntnisreferenz(&kenntnis.referenz, &kp, quelle, paket, probleme);
        if !kenntnisse
            .insert(serde_json::to_string(&kenntnis.referenz).expect("serialisierbare Referenz"))
        {
            problem(
                probleme,
                "RITUAL_PAKETKENNTNIS_DOPPELT",
                &kp,
                quelle,
                "Ein Ritualpaket darf dieselbe Kenntnis nur einmal vergeben.",
            );
        }
        if profession
            .magiepaket
            .as_ref()
            .and_then(|m| m.ritualkenntnis.as_ref())
            .is_some_and(|m| m.referenz == kenntnis.referenz)
        {
            problem(probleme, "RITUAL_PAKETKENNTNIS_DOPPELT", &kp, quelle,
                "Eine Kenntnis darf nicht zugleich über Magiepaket und Ritualpaket vergeben werden.");
        }
    }
    for vergabe in ritual
        .rituale
        .iter()
        .chain(&ritual.verbilligte_rituale)
        .chain(
            ritual
                .bedingte_rituale
                .iter()
                .flat_map(|b| b.rituale.iter().chain(&b.verbilligte_rituale)),
        )
    {
        let refs = match vergabe {
            ReferenzOderWahlgruppe::Referenz { referenz } => std::slice::from_ref(referenz),
            ReferenzOderWahlgruppe::Wahl { gruppe } => gruppe.optionen.as_slice(),
        };
        for referenz in refs {
            pruefe_referenz(
                referenz,
                Some(Katalogart::Ritual),
                &pfad,
                quelle,
                paket,
                probleme,
            );
            if let (
                RegeldatenKatalogreferenz::Aufgeloest { id, .. },
                RegeldatenKatalogreferenz::Aufgeloest { id: tradition, .. },
            ) = (referenz, &ritual.tradition)
            {
                if paket
                    .kataloge
                    .ritual
                    .get(id)
                    .is_some_and(|r| !r.zugang.erlaubt_fuer(tradition))
                {
                    problem(
                        probleme,
                        "RITUAL_PAKETZUGANG_UNGUELTIG",
                        &pfad,
                        quelle,
                        "Eine Ritualvergabe muss zur Tradition des Startpakets passen.",
                    );
                }
            }
        }
    }
}

pub(crate) fn pruefe_belege<T: Serialize>(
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
                if let Some(beleg) = felder.get("quelle").filter(|q| !q.is_null()) {
                    let beleg: Quellenreferenz =
                        serde_json::from_value(beleg.clone()).expect("typisierte Quelle");
                    if (beleg.buchseiten.is_empty()
                        && beleg.hinweis.as_ref().is_none_or(|h| h.trim().is_empty()))
                        || beleg.pdf_seiten.is_empty()
                        || beleg
                            .buchseiten
                            .iter()
                            .chain(&beleg.pdf_seiten)
                            .any(|s| s.von == 0 || s.von > s.bis)
                    {
                        problem(probleme, "RITUAL_QUELLE_UNGUELTIG", &format!("{pfad}/quelle"), &beleg,
                            "Ritualregeln benötigen positive, geordnete Seitenbereiche; unpaginierte Quellen benötigen einen Hinweis.");
                    }
                }
                if felder
                    .get("text")
                    .is_some_and(|t| t.as_str().is_none_or(|t| t.trim().is_empty()))
                {
                    problem(
                        probleme,
                        "RITUAL_KURZREGEL_LEER",
                        pfad,
                        quelle,
                        "Quellenbelegte Kurzregeln dürfen nicht leer sein.",
                    );
                }
                if felder.contains_key("status") && felder.contains_key("katalogart") {
                    let referenz =
                        serde_json::from_value(wert.clone()).expect("typisierte Referenz");
                    pruefe_referenz(&referenz, None, pfad, quelle, paket, probleme);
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
        &serde_json::to_value(eintrag).expect("serialisierbarer Ritualvertrag"),
        pfad,
        quelle,
        paket,
        probleme,
    );
}

fn pruefe_referenz(
    referenz: &RegeldatenKatalogreferenz,
    erwartet: Option<Katalogart>,
    pfad: &str,
    quelle: &Quellenreferenz,
    paket: &Regelpaket,
    probleme: &mut Vec<Regeldatenproblem>,
) {
    match referenz {
        RegeldatenKatalogreferenz::Aufgeloest { katalogart, id } => {
            let vorhanden = referenzziel_vorhanden(*katalogart, id, paket);
            if !vorhanden || erwartet.is_some_and(|art| art != *katalogart) {
                problem(
                    probleme,
                    "RITUAL_REFERENZ_UNGUELTIG",
                    pfad,
                    quelle,
                    "Die Referenz hat eine falsche Katalogart oder ihr Ziel fehlt im Paket.",
                );
            }
        }
        RegeldatenKatalogreferenz::Ausstehend {
            katalogart,
            erwartete_id,
            detail,
            quelle: beleg,
            ..
        } => {
            if matches!(
                katalogart,
                Katalogart::Ritual | Katalogart::Tradition | Katalogart::Repraesentation
            ) || erwartet.is_some_and(|art| art != *katalogart)
                || erwartete_id.is_none()
                || erwartete_id
                    .as_ref()
                    .is_some_and(|id| referenzziel_vorhanden(*katalogart, id, paket))
                || detail.as_ref().is_none_or(|d| d.trim().is_empty())
                || beleg.is_none()
            {
                problem(probleme, "RITUAL_REFERENZ_UNAUFGELOEST", pfad, quelle,
                    "Interne Ritual-, Traditions- und Repräsentationsverweise müssen aufgelöst sein; offene Fremdverweise benötigen ID, Begründung und Quelle und dürfen kein bereits vorhandenes Ziel adressieren.");
            }
        }
    }
}

pub(crate) fn referenzziel_vorhanden(
    katalogart: Katalogart,
    id: &KatalogId,
    paket: &Regelpaket,
) -> bool {
    match katalogart {
        Katalogart::Rasse => paket.kataloge.rasse.contains_key(id),
        Katalogart::Rassenvariante => paket.kataloge.rassenvariante.contains_key(id),
        Katalogart::Kultur => paket.kataloge.kultur.contains_key(id),
        Katalogart::Kulturvariante => paket.kataloge.kulturvariante.contains_key(id),
        Katalogart::Profession => paket.kataloge.profession.contains_key(id),
        Katalogart::Professionsvariante => paket.kataloge.professionsvariante.contains_key(id),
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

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
    fn ritual(aendern: impl FnOnce(&mut Value)) -> Regelpaket {
        paket(|wert| aendern(&mut wert["kataloge"]["ritual"]["neutrales-ritual"]))
    }
    fn hat(paket: &Regelpaket, code: &str) -> bool {
        pruefe_regeldaten(paket)
            .iter()
            .any(|p| p.code.as_str() == code)
    }
    fn regel(ritual: &Value) -> Value {
        ritual["wirkung"].clone()
    }
    fn fest(ritual: &Value, wert: i32, einheit: &str) -> Value {
        json!({"art":"fest","wert":wert,"einheit":einheit,"quelle":ritual["quelle"]})
    }
    fn variante(ritual: &Value) -> Value {
        json!({
            "id":"neutrale-variante","anzeig_name":"Neutrale Variante","aliasnamen":[],
            "erwerbsart":"separat","grad":null,"ap_kosten":fest(ritual,10,"ap"),
            "voraussetzungen":[{"bedingung":{"typ":"vergleich","links":{"typ":"eigenschaft","eigenschaft":"mu"},
                "operator":"mindestens","rechts":{"typ":"ganzzahl","wert":12}},"regel":regel(ritual)}],
            "zugang":null,"erschwernis":fest(ritual,-2,"punkte"),
            "kombination":regel(ritual),"aenderungen":[{"feld":"wirkung","regel":regel(ritual)}],
            "quelle":ritual["quelle"]
        })
    }

    #[test]
    fn neutrale_phasenbindung_mit_ritualabhaengiger_kenntnis_ist_gueltig() {
        let paket = paket(|_| {});
        assert!(
            pruefe_regeldaten(&paket).is_empty(),
            "{:?}",
            pruefe_regeldaten(&paket)
        );
        let kenntnis = &paket.kataloge.fertigkeit[&KatalogId::neu("neutrale-kenntnis").unwrap()];
        assert!(kenntnis.eigenschaftsprobe().is_empty());
    }

    #[test]
    fn allgemeiner_zugang_ist_nicht_auf_bekannte_verbreitung_begrenzt() {
        let mut paket = paket(|_| {});
        let ritual = paket.kataloge.ritual.values_mut().next().unwrap();
        let fremd = KatalogId::neu("andere-tradition").unwrap();
        assert!(!ritual.zugang.erlaubt_fuer(&fremd));
        ritual.zugang.art = Ritualzugangsart::Allgemein;
        assert!(ritual.zugang.erlaubt_fuer(&fremd));
        ritual.zugang.art = Ritualzugangsart::Traditionsgebunden;
        ritual
            .zugang
            .traditionen
            .push(RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Tradition,
                id: fremd.clone(),
            });
        assert!(ritual.zugang.erlaubt_fuer(&fremd));
    }

    #[test]
    fn proben_unterscheiden_eigenschaft_alternative_und_kombination() {
        let gueltig = ritual(|r| {
            let eigenschaft = json!({"art":"eigenschaft","eigenschaft":"ko",
                "modifikator":fest(r,-1,"punkte"),"regel":regel(r)});
            let fertigkeit = r["phasen"][0]["probe"].clone();
            r["phasen"][0]["probe"] = json!({"art":"kombiniert","regel":regel(r),
                "proben":[eigenschaft.clone(),{"art":"alternativ","regel":regel(r),"proben":[eigenschaft,fertigkeit]}]});
        });
        assert!(pruefe_regeldaten(&gueltig).is_empty());
        let leer = ritual(|r| {
            r["phasen"][0]["probe"] = json!({"art":"kombiniert","proben":[],"regel":regel(r)})
        });
        assert!(hat(&leer, "RITUAL_MEHRTEILIGE_PROBE_UNGUELTIG"));
    }

    #[test]
    fn kosten_trennen_formel_gesamtkosten_und_enthaltenen_permanenten_anteil() {
        let variabel = ritual(|r| {
            r["phasen"][0]["kosten"][0]["gesamt"] =
                json!({"art":"formel","ausdruck":"2 * Stufe","einheit":"asp","regel":regel(r)});
            r["phasen"][0]["kosten"][0]["davon_permanent"] = fest(r, 0, "asp");
            r["phasen"][0]["kosten"][0]["wiederkehrend"] = json!(true);
        });
        assert!(pruefe_regeldaten(&variabel).is_empty());
        let zu_hoch = ritual(|r| r["phasen"][0]["kosten"][0]["davon_permanent"]["wert"] = json!(5));
        assert!(hat(&zu_hoch, "RITUAL_PERMANENTE_KOSTEN_UNGUELTIG"));
        let falsch = ritual(|r| r["phasen"][0]["kosten"][0]["gesamt"]["einheit"] = json!("lep"));
        assert!(hat(&falsch, "RITUAL_EINHEIT_UNGUELTIG"));
    }

    #[test]
    fn wiederholte_phasen_und_ungueltige_intervalle_werden_erkannt() {
        let doppelt = ritual(|r| {
            let phase = r["phasen"][0].clone();
            r["phasen"].as_array_mut().unwrap().push(phase);
        });
        assert!(hat(&doppelt, "RITUAL_PHASE_DOPPELT"));
        let intervall = ritual(
            |r| r["phasen"][0]["dauer"] = json!({"art":"intervall","minimum":3,"maximum":1,"einheit":"stunden","quelle":r["quelle"]}),
        );
        assert!(hat(&intervall, "RITUAL_INTERVALL_UNGUELTIG"));
    }

    #[test]
    fn dauerzustand_ist_nur_in_der_wirkungsdauer_zulaessig() {
        for art in ["augenblicklich", "dauerhaft", "bedingt", "aufrechterhalten"] {
            let gueltig = ritual(|r| r["wirkungsdauer"] = json!({"art":art,"regel":regel(r)}));
            assert!(pruefe_regeldaten(&gueltig).is_empty());
            let falsch = ritual(|r| r["erwerb"]["ap_kosten"] = json!({"art":art,"regel":regel(r)}));
            assert!(hat(&falsch, "RITUAL_DAUERART_UNGUELTIG"));
        }
    }

    #[test]
    fn separat_erworbene_variante_bewahrt_voraussetzungen_und_benannte_aenderungen() {
        let gueltig = ritual(|r| r["varianten"] = json!([variante(r)]));
        assert!(pruefe_regeldaten(&gueltig).is_empty());
        let falsch = ritual(|r| {
            let mut v = variante(r);
            v["aenderungen"] = json!([]);
            r["varianten"] = json!([v]);
        });
        assert!(hat(&falsch, "RITUAL_VARIANTENAENDERUNG_UNGUELTIG"));
    }

    #[test]
    fn objektkapazitaet_und_vertrautenausfuehrender_sind_fachlich_geprueft() {
        let zu_gross = ritual(|r| r["objekt"]["belegung"]["wert"] = json!(6));
        assert!(hat(&zu_gross, "RITUAL_KAPAZITAET_UEBERSCHRITTEN"));
        let falsch = ritual(|r| r["art"] = json!("vertrautenzauber"));
        assert!(hat(&falsch, "RITUAL_AUSFUEHRENDER_UNGUELTIG"));
    }

    #[test]
    fn ritualplaetze_werden_von_volumenpunkten_unterschieden() {
        let plaetze = ritual(|r| {
            r["objekt"]["kapazitaet"] = fest(r, 6, "rituale");
            r["objekt"]["belegung"] = fest(r, 1, "rituale");
        });
        assert!(pruefe_regeldaten(&plaetze).is_empty());
        let falsch = ritual(|r| {
            r["objekt"]["kapazitaet"] = fest(r, 6, "rituale");
            r["objekt"]["belegung"] = fest(r, 1, "volumenpunkte");
        });
        assert!(hat(&falsch, "RITUAL_KAPAZITAET_EINHEIT_ABWEICHEND"));
    }

    #[test]
    fn zeichen_benoetigen_details_und_aufgeloeste_zusatzzeichen() {
        let ohne_details = ritual(|r| r["art"] = json!("arkanoglyphe"));
        assert!(hat(&ohne_details, "RITUAL_ARTDETAILS_FEHLEN"));
        let falsch = ritual(|r| {
            r["art"] = json!("arkanoglyphe");
            r["zeichen"] = json!({"komplexitaet":fest(r,2,"punkte"),"herstellung":regel(r),
                "zusatzzeichen":[{"status":"aufgeloest","katalogart":"ritual","id":"fehlt"}],
                "kombination":regel(r),"reaktivierung":regel(r)});
        });
        assert!(hat(&falsch, "RITUAL_REFERENZ_UNGUELTIG"));
        assert!(hat(&falsch, "RITUAL_ZUSATZZEICHEN_UNGUELTIG"));
    }

    #[test]
    fn unbelegte_luecken_ungueltige_seiten_und_interne_fremdverweise_scheitern() {
        let offen = ritual(|r| r["reichweite"] = json!({"art":"ungeklaert","regel":regel(r)}));
        assert!(hat(&offen, "RITUAL_QUELLENLUECKE_NICHT_DOKUMENTIERT"));
        let dokumentiert = ritual(|r| {
            r["reichweite"] = json!({"art":"ungeklaert","regel":regel(r)});
            r["offene_angaben"] = json!([{"feld":"reichweite","regel":regel(r)}]);
        });
        assert!(pruefe_regeldaten(&dokumentiert).is_empty());
        let quelle = ritual(|r| r["wirkung"]["quelle"]["pdf_seiten"][0]["von"] = json!(0));
        assert!(hat(&quelle, "RITUAL_QUELLE_UNGUELTIG"));
        let referenz = ritual(|r| {
            r["referenzen"] = json!([{
                "status":"ausstehend","katalogart":"ritual","erwartete_id":"fehlendes-ritual",
                "anzeig_name":"Fehlt","grund":"katalogeintrag-fehlt","detail":"Nicht vorhanden","quelle":r["quelle"]
            }])
        });
        assert!(hat(&referenz, "RITUAL_REFERENZ_UNAUFGELOEST"));
    }

    #[test]
    fn offene_fremdreferenz_darf_keinen_vorhandenen_eintrag_verbergen() {
        let fremdreferenz = |id: &str| {
            ritual(|r| {
                r["referenzen"] = json!([{
                    "status":"ausstehend","katalogart":"fertigkeit","erwartete_id":id,
                    "anzeig_name":"Neutrale Fremdfertigkeit","grund":"katalogeintrag-fehlt",
                    "detail":"Die bezeichnete Fremdfertigkeit gehört zu einer einzeln dokumentierten Kataloglücke.",
                    "quelle":r["quelle"]
                }]);
            })
        };
        let fehlend = fremdreferenz("neutrale-fremdfertigkeit");
        assert!(pruefe_regeldaten(&fehlend).is_empty());
        let vorhanden = fremdreferenz("neutrale-kenntnis");
        assert!(hat(&vorhanden, "RITUAL_REFERENZ_UNAUFGELOEST"));
    }

    #[test]
    fn kenntnisvertrag_lehnt_alte_probe_und_ritualvertrag_fehlende_pflichtoptionen_ab() {
        let mut kenntnis = paketwert()["kataloge"]["fertigkeit"]["neutrale-kenntnis"].clone();
        kenntnis.as_object_mut().unwrap().remove("probe");
        kenntnis["eigenschaftsprobe"] = json!(["mu", "kl", "in"]);
        assert!(serde_json::from_value::<Fertigkeitseintrag>(kenntnis).is_err());
        for feld in ["objekt", "zeichen", "phasen", "verbreitung", "erwerb"] {
            let mut r = paketwert()["kataloge"]["ritual"]["neutrales-ritual"].clone();
            r.as_object_mut().unwrap().remove(feld);
            assert!(
                serde_json::from_value::<Ritualeintrag>(r).is_err(),
                "{feld}"
            );
        }
    }

    #[test]
    fn schamanengrade_und_explizite_aufstufung_bleiben_getrennt() {
        let gueltig = ritual(|r| {
            r["art"] = json!("schamanenritual");
            r["grad"] = json!(2);
            r["aufstufung"] = json!({"erlaubt":true,"regel":regel(r),"ausnahmen":[]});
            let mut v = variante(r);
            v["grad"] = json!(7);
            v["aenderungen"] = json!([{"feld":"grad","regel":regel(r)}]);
            r["varianten"] = json!([v]);
        });
        assert!(pruefe_regeldaten(&gueltig).is_empty());
        let ohne = ritual(|r| r["art"] = json!("schamanenritual"));
        assert!(hat(&ohne, "RITUAL_GRAD_UNGUELTIG"));
        let falsch = ritual(|r| {
            let mut v = variante(r);
            v["grad"] = json!(2);
            r["varianten"] = json!([v]);
        });
        assert!(hat(&falsch, "RITUAL_VARIANTENGRAD_UNGUELTIG"));
    }

    #[test]
    fn rein_beschreibende_sf_verbreitung_ist_als_katalogmetadatum_gueltig() {
        let gueltig = paket(|p| {
            let q = p["kataloge"]["ritual"]["neutrales-ritual"]["quelle"].clone();
            p["kataloge"]["sonderfertigkeit"]["neutrale-sonderfertigkeit"]["verbreitung"] = json!({"art":"speziell","regel":{"text":"Nur in einer ausdrücklich benannten Gemeinschaft.","quelle":q}});
        });
        assert!(pruefe_regeldaten(&gueltig).is_empty());
    }
}
