//! Freie Spezialisierungen mit Text und einem Zahlenwert pro Zeile.
//! Grenzen und Geldwerte stammen aus der jeweiligen Paketformel.
use super::*;
use std::collections::BTreeSet;

pub(super) fn parameter(wahl: &Merkmalswahl) -> Result<&str, String> {
    let Merkmalsauspraegung::Spezialisierung(text) = &wahl.auspraegung else {
        return Err("Diese Wahl benötigt eine Spezialisierung.".into());
    };
    if text.trim().is_empty()
        || text
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\r' | '\n' | '\t'))
    {
        return Err("Bitte eine gültige Beschreibung angeben.".into());
    }
    Ok(text.trim())
}

pub(super) fn zahl_und_beschreibung(zeile: &str) -> Option<(i32, &str)> {
    let (eingabe, beschreibung) = zeile.trim().split_once(char::is_whitespace)?;
    let beschreibung = beschreibung.trim();
    if !eingabe.bytes().all(|c| c.is_ascii_digit())
        || !beschreibung.chars().any(char::is_alphabetic)
    {
        return None;
    }
    Some((eingabe.parse().ok()?, beschreibung))
}

pub(super) fn vereinbarter_preis(wahl: &Merkmalswahl, minimum: u8) -> Result<i32, String> {
    let text = parameter(wahl)?;
    let eingabe = zahl_und_beschreibung(text).filter(|(gp, _)| {
        *gp >= i32::from(minimum) && i16::try_from(*gp).is_ok() && !text.contains(['\n', '\r'])
    });
    eingabe.map(|(gp, _)| gp).ok_or_else(|| {
        format!(
        "Gib einen vereinbarten Wert ab {minimum} GP und die konkrete Ausprägung in einer Zeile an."
    )
    })
}

pub(super) fn vereinbarung(wahl: &Merkmalswahl, gp: i32) -> Option<String> {
    let Katalogreferenz::Aufgeloest { anzeig_name, .. } = &wahl.katalog else {
        return None;
    };
    let (eingabe, art) = zahl_und_beschreibung(parameter(wahl).ok()?)?;
    // Beim Wiederherstellen der Zustimmung müssen Text und gebuchter Wert
    // zur selben Wahl gehören.
    if eingabe != gp || gp < 1 {
        return None;
    }
    Some(format!("Die Spielleitung muss für „{anzeig_name}“ die Ausprägung „{art}“, ihre Auswirkungen und die Bewertung mit {gp} GP bestätigen."))
}

fn werte(text: &str, kontakte: bool) -> Result<Vec<i32>, String> {
    if !kontakte {
        return zahl_und_beschreibung(text)
            .map(|(wert, _)| vec![wert])
            .ok_or_else(|| "Zuerst den GP-Wert, dann die konkreten Grundsätze angeben.".into());
    }
    let mut namen = BTreeSet::new();
    let mut zahlen = Vec::new();
    for (index, zeile) in text.lines().enumerate() {
        let (wert, name) = zahl_und_beschreibung(zeile).ok_or_else(|| {
            format!(
                "Zeile {} benötigt den Sozialstatus und einen Kontaktnamen.",
                index + 1
            )
        })?;
        let schluessel = name
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        if !namen.insert(schluessel) {
            return Err(format!(
                "Den Kontakt in Zeile {} eindeutig benennen. Er ist bereits aufgeführt.",
                index + 1
            ));
        }
        zahlen.push(wert);
    }
    Ok(zahlen)
}

fn mittel(text: &str, formel: &Wertausdruck) -> Result<Merkmalsauspraegung, String> {
    let hinweis = "Ein tabelliertes Mittel oder Giftstufe und Mittel mit Buch und Seite angeben.";
    let zusatz = zahl_und_beschreibung(text);
    let name = match zusatz {
        Some((stufe, angabe)) => {
            let (name, beleg) = angabe.split_once(',').ok_or(hinweis)?;
            let (buch, seite) = beleg.rsplit_once("S.").ok_or(hinweis)?;
            // Stufen wie numerische Paketwerte begrenzen. Auch nach der
            // Multiplikation muss Platz für andere Kontobuchungen bleiben.
            if stufe < 1
                || i16::try_from(stufe).is_err()
                || !name.chars().any(char::is_alphabetic)
                || !buch.chars().any(char::is_alphabetic)
                || !seite.trim().parse::<u32>().is_ok_and(|n| n > 0)
            {
                return Err(hinweis.into());
            }
            name.trim()
        }
        None => text,
    };
    let normal = |s: &str| {
        s.chars()
            .filter(|c| c.is_alphanumeric())
            .collect::<String>()
            .to_lowercase()
    };
    let gesucht = normal(name);
    let mut zweig = formel;
    while let Wertausdruck::Wenn {
        bedingung,
        dann,
        sonst,
    } = zweig
    {
        if let Bedingung::Merkmalsparameter {
            wert,
            gewaehlt: true,
            ..
        } = bedingung.as_ref()
        {
            let bekannt = normal(wert);
            if gesucht == bekannt || (zusatz.is_some() && gesucht.contains(&bekannt)) {
                if let Wertausdruck::Text { wert } = dann.as_ref() {
                    return Err(wert.clone());
                }
                if zusatz.is_some() {
                    return Err("Für ein bereits hinterlegtes Mittel nur dessen Namen ohne abweichende Wertangabe verwenden.".into());
                }
                return Ok(Merkmalsauspraegung::Spezialisierung(wert.clone()));
            }
        }
        zweig = sonst;
    }
    zusatz
        .map(|(stufe, _)| Merkmalsauspraegung::Integer(stufe))
        .ok_or_else(|| hinweis.into())
}

fn preis(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    wahl: &Merkmalswahl,
    definition: &Merkmalseintrag,
    parameter: Vec<Merkmalsauspraegung>,
) -> Result<i32, String> {
    // Wertausdrücke sollen den Wert genau der gerade geprüften Zeile sehen.
    // Auf dem gespeicherten Helden bleibt die vollständige Eingabe erhalten.
    let mut probe = held.clone();
    let gewaehlt = ausgewaehlte_ids(held);
    let status = magiestatus(paket, held);
    let mut summe = 0.0;
    for (index, wert) in parameter.into_iter().enumerate() {
        let eintrag = probe
            .vorteile
            .iter_mut()
            .chain(probe.nachteile.iter_mut())
            .flatten()
            .find(|m| m.instanz_id == wahl.instanz_id && m.katalog == wahl.katalog)
            .ok_or("Die gewählte Spezialisierung fehlt im Entwurf.")?;
        eintrag.auspraegung = wert;
        let kontext = Auswertungskontext {
            held: &probe,
            gewaehlt: gewaehlt.clone(),
            magiestatus: status,
        };
        match werte_ausdruck_aus(&definition.gp_berechnung, &kontext) {
            Ok(Ausdruckswert::Zahl(n)) if n.is_finite() && n > 0.0 => summe += n,
            Ok(Ausdruckswert::Text(grund)) => return Err(format!("Zeile {} – {grund}", index + 1)),
            Err(Ausdrucksfehler::Ausstehend { detail, .. }) => return Err(detail),
            _ => return Err(format!("Kein gültiger GP-Wert für Zeile {}.", index + 1)),
        }
    }
    // Erst die komplette Wahl runden, nicht jeden Kontakt einzeln.
    if summe.round() > f64::from(i32::MAX) {
        return Err("Die Summe überschreitet den darstellbaren GP-Bereich.".into());
    }
    Ok(summe.round() as i32)
}

pub(super) fn pruefe(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    wahl: &Merkmalswahl,
) -> Result<Option<i32>, String> {
    let id = heldenreferenz_id(&wahl.katalog).ok_or("Die Merkmalsreferenz ist offen.")?;
    let definition = paket
        .kataloge
        .merkmal
        .get(id)
        .ok_or("Das gewählte Merkmal fehlt im Paket.")?;
    let parameter = match id.as_str() {
        "verbindungen" | "prinzipientreue" => {
            let kontakte = id.as_str() == "verbindungen";
            if kontakte && held.sozialstatus.is_none() {
                return Err("Vor der Kontaktwahl den eigenen Sozialstatus festlegen.".into());
            }
            werte(parameter(wahl)?, kontakte)?
                .into_iter()
                .map(Merkmalsauspraegung::Integer)
                .collect()
        }
        "gesucht" => {
            let text = parameter(wahl)?;
            let felder = text.split('|').map(str::trim).collect::<Vec<_>>();
            let fehler =
                "Gesucht benötigt Stufe 1, 2 oder 3, Verfolger und Grund, getrennt durch |.";
            let [stufe, verfolger, grund] = felder.as_slice() else {
                return Err(fehler.into());
            };
            if text.lines().count() != 1
                || !matches!(*stufe, "1" | "2" | "3")
                || !verfolger.chars().any(char::is_alphabetic)
                || !grund.chars().any(char::is_alphabetic)
            {
                return Err(fehler.into());
            }
            if held.nachteile.iter().flatten().any(|m| {
                heldenreferenz_id(&m.katalog).is_some_and(|id| id.as_str() == "feind")
                    && parameter(m).is_ok_and(|s| {
                        s.split('|')
                            .any(|teil| teil.trim().to_lowercase() == verfolger.to_lowercase())
                    })
            }) {
                return Err("Derselbe Verfolger darf nicht zusätzlich als Feind zählen.".into());
            }
            vec![Merkmalsauspraegung::Integer(
                stufe.parse().map_err(|_| fehler)?,
            )]
        }
        "sucht" => vec![mittel(parameter(wahl)?, &definition.gp_berechnung)?],
        "feste-gewohnheit" => {
            if !parameter(wahl)?.chars().any(char::is_alphabetic) {
                return Err("Eine konkrete zusätzliche Handlung oder Bedingung angeben.".into());
            }
            let spruch = held.zauber.iter().flatten().any(|(id, z)| {
                z.aktiviert && paket.kataloge.zauber.contains_key(id) &&
                    matches!(&z.katalog, Katalogreferenz::Aufgeloest { katalogart: Katalogart::Zauber, id: ref_id, .. } if id == ref_id)
            });
            if !spruch {
                return Err("Die Gewohnheit setzt nachgewiesene Spruchzauberei voraus.".into());
            }
            return Ok(None);
        }
        _ => return Ok(None),
    };
    preis(held, paket, wahl, definition, parameter).map(Some)
}

pub(super) fn freigabe(held: &Heldenentwurf, wahl: &Merkmalswahl) -> Option<String> {
    let id = heldenreferenz_id(&wahl.katalog)?.as_str();
    if id == "prophezeien" {
        return Some("Die Gabe Prophezeien mit der Spielleitung abstimmen.".into());
    }
    let text = parameter(wahl).ok()?;
    let mut konflikte = BTreeSet::new();
    for andere in held.nachteile.iter().flatten() {
        let Some(anderes) = heldenreferenz_id(&andere.katalog).map(KatalogId::as_str) else {
            continue;
        };
        let pruefen = match id {
            "prinzipientreue" => {
                anderes.starts_with("prinzipientreue-")
                    || anderes.starts_with("moralkodex-")
                    || anderes == "speisegebote"
            }
            "feste-gewohnheit" => anderes == "fluch-der-finsternis",
            _ => false,
        };
        if pruefen {
            if let Katalogreferenz::Aufgeloest { anzeig_name, .. } = &andere.katalog {
                konflikte.insert(anzeig_name.as_str());
            }
        }
    }
    let mut meldung = match id {
        "eigene-vorurteile" if text.lines().any(|z|z.split_whitespace().nth(1)==Some("häufig"))=>format!("Bitte den vollen GP-Wert für die Häufigkeit oder Größe der Gruppe in „{text}“ bestätigen."),
        "sucht" if zahl_und_beschreibung(text).is_some() => format!("Bitte die körperliche Abhängigkeit, die Giftstufe und den Quellenbeleg für „{text}“ prüfen und freigeben."),
        "feste-gewohnheit" => format!("Die Spielleitung muss der zusätzlichen Zauberbedingung „{text}“ zustimmen."),
        "prinzipientreue" if !konflikte.is_empty() => format!("Für den Kodex „{text}“ darf dieselbe Verpflichtung nicht zweimal angerechnet werden."),
        _ => return None,
    };
    if !konflikte.is_empty() {
        meldung.push_str(&format!(
            " Überschneidungen mit {} ausschließen.",
            konflikte.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    Some(meldung)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn testfall(id: &str, text: &str) -> (Regelpaket, Heldenentwurf, Merkmalswahl) {
        let mut paket: Regelpaket =
            serde_json::from_slice(include_bytes!("../tests/fixtures/neutral.rulepack.json"))
                .unwrap();
        let mut held = Heldenentwurf::neu(
            paket.manifest.regelversion.clone(),
            Regelprofil {
                id: RegelprofilId::neu("standard").unwrap(),
                standardregeln_aktiv: true,
                optionale_regeln: Default::default(),
                spielleiterentscheidungen: Default::default(),
            },
        );
        let mut definition = paket.kataloge.merkmal.values().next().unwrap().clone();
        let id = KatalogId::neu(id).unwrap();
        let index = paket.referenzindex.merkmal.values().next().unwrap().clone();
        paket.referenzindex.merkmal.insert(id.clone(), index);
        definition.id = id.clone();
        let wahl = Merkmalswahl {
            katalog: heldenreferenz_aus_index(&paket, Katalogart::Merkmal, &id).unwrap(),
            instanz_id: InstanzId::neu("probe").unwrap(),
            herkunft: Merkmalsherkunft::Gewaehlt,
            auspraegung: Merkmalsauspraegung::Spezialisierung(text.into()),
            gp_formel: Formeltext::neu("probe").unwrap(),
            gp_wert_effektiv: 0,
            auswahlstatus: Auswahlstatus::Standard,
            marker: Default::default(),
            voraussetzungen_erfuellt: false,
            zaehlt_zum_nachteil_limit: false,
            zaehlt_zum_schlechte_eigenschaft_limit: false,
            automatisch: false,
            quelle: definition.quelle.clone(),
        };
        paket.kataloge.merkmal.insert(id, definition);
        held.nachteile = Some(vec![wahl.clone()]);
        (paket, held, wahl)
    }

    #[test]
    fn freigabeanlass_prueft_vereinbarung_mit_dem_gebuchten_wert() {
        let (_, mut held, mut wahl) = testfall("vereinbarung", "2 leuchtende Augen");
        held.auswahlen = Some(Auswahlen {
            rasse: None,
            rassenvarianten: vec![],
            kultur: None,
            kulturvarianten: vec![],
            profession: None,
            professionsvarianten: vec![],
            professionshauptvariante: None,
            weitere_professionen: vec![],
            paketwahlen: vec![],
        });
        wahl.gp_wert_effektiv = 2;
        let ergebnis = Pruefergebnis {
            regel_id: RegelId::neu(MERKMAL_REGEL).unwrap(),
            code: Pruefcode::neu("MERKMAL_FREIGABE_ERFORDERLICH").unwrap(),
            schweregrad: Pruefschweregrad::FreigabeErforderlich,
            pfad: Pruefpfad::neu("/nachteile/0").unwrap(),
            meldung: vereinbarung(&wahl, 2).unwrap(),
            quelle: wahl.quelle.clone(),
        };
        held.nachteile = Some(vec![wahl.clone()]);
        assert_eq!(
            freigabekontext(&held, &ergebnis).unwrap().auswahl,
            vec![wahl.katalog.clone()]
        );
        wahl.gp_wert_effektiv = 3;
        held.nachteile = Some(vec![wahl.clone()]);
        assert!(freigabekontext(&held, &ergebnis).is_none());
        wahl.auspraegung = Merkmalsauspraegung::Spezialisierung("3 leuchtende Augen".into());
        held.nachteile = Some(vec![wahl]);
        assert!(freigabekontext(&held, &ergebnis).is_none());
    }

    #[test]
    fn vereinbarte_gp_binden_beschreibung_und_preis_an_die_zustimmung() {
        let (_, _, mut wahl) = testfall("vereinbarung", "2 leuchtende Augen");
        assert_eq!(vereinbarter_preis(&wahl, 1), Ok(2));
        let erste = vereinbarung(&wahl, 2).unwrap();
        assert!(erste.contains("leuchtende Augen") && erste.contains("2 GP"));
        assert!(vereinbarung(&wahl, 3).is_none());
        wahl.auspraegung = Merkmalsauspraegung::Spezialisierung("2 schimmernde Haut".into());
        assert_ne!(vereinbarung(&wahl, 2).unwrap(), erste);
        assert!(vereinbarter_preis(&wahl, 3).is_err());
        for text in [
            "2",
            "0 Augen",
            "-1 Augen",
            "Augen",
            "1.5 Augen",
            "2 42",
            "1 Auge\n2 Arm",
            "99999999999 Auge",
        ] {
            wahl.auspraegung = Merkmalsauspraegung::Spezialisierung(text.into());
            assert!(vereinbarter_preis(&wahl, 1).is_err(), "{text}");
        }
    }

    #[test]
    fn kontakte_werden_je_zeile_geprueft_und_gemeinsam_gerundet() {
        let (mut paket, mut held, wahl) = testfall("verbindungen", "3 Alex\r\n3 Kim");
        held.sozialstatus = Some(Sozialstatus {
            profession_minimum: 1,
            kultur_maximum: None,
            profession_maximum: 8,
            effektives_maximum: 8,
            gewaehlt: 3,
            gp_kosten: 0,
        });
        held.vorteile = held.nachteile.take();
        let id = heldenreferenz_id(&wahl.katalog).unwrap();
        paket.kataloge.merkmal.get_mut(id).unwrap().gp_berechnung = Wertausdruck::Quotient {
            zaehler: Box::new(Wertausdruck::Merkmalswert {
                merkmal: RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Merkmal,
                    id: id.clone(),
                },
            }),
            nenner: Box::new(Wertausdruck::Ganzzahl { wert: 4 }),
        };
        assert_eq!(pruefe(&held, &paket, &wahl), Ok(Some(2)));
        let mut einzelne = wahl.clone();
        einzelne.auspraegung = Merkmalsauspraegung::Spezialisierung("1 A\n1 B\n1 C".into());
        assert_eq!(pruefe(&held, &paket, &einzelne), Ok(Some(1)));
        assert_eq!(held.vorteile.as_ref().unwrap()[0], wahl);
        for eingabe in ["3 A\n4 a", "4", "0.5 A", "99999999999999 B", "1 A\n\n1 B"] {
            assert!(werte(eingabe, true).is_err(), "{eingabe}");
        }
    }

    #[test]
    fn giftstufe_benoetigt_beleg_und_darf_keinen_tabellenpreis_ersetzen() {
        let (mut paket, held, wahl) = testfall("sucht", "4 Beispiel, Quellenband S. 22");
        let id = heldenreferenz_id(&wahl.katalog).unwrap();
        let formel = Wertausdruck::Wenn {
            bedingung: Box::new(Bedingung::Merkmalsparameter {
                merkmal: id.clone(),
                wert: "probe-a".into(),
                gewaehlt: true,
            }),
            dann: Box::new(Wertausdruck::Ganzzahl { wert: 5 }),
            sonst: Box::new(Wertausdruck::Merkmalswert {
                merkmal: RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Merkmal,
                    id: id.clone(),
                },
            }),
        };
        assert_eq!(
            mittel("Probe A", &formel),
            Ok(Merkmalsauspraegung::Spezialisierung("probe-a".into()))
        );
        for eingabe in [
            "8 Probe-A, Buch S. 1",
            "3 A, S. 6",
            "0 B, Beispiel S. 7",
            "1073741823 B, Beispiel S. 7",
            "4 C",
            "7 D, Buch S. 0",
            "Unbekannt",
        ] {
            assert!(mittel(eingabe, &formel).is_err(), "{eingabe}");
        }
        paket.kataloge.merkmal.get_mut(id).unwrap().gp_berechnung = formel;
        assert_eq!(pruefe(&held, &paket, &wahl), Ok(Some(4)));
        assert!(freigabe(&held, &wahl)
            .unwrap()
            .contains("4 Beispiel, Quellenband S. 22"));
    }

    #[test]
    fn gewohnheit_braucht_spruch_und_inhaltsgebundene_zustimmung() {
        let (paket, held, mut wahl) = testfall("feste-gewohnheit", "Erst singen");
        assert!(pruefe(&held, &paket, &wahl).is_err());
        let vorher = freigabe(&held, &wahl).unwrap();
        wahl.auspraegung = Merkmalsauspraegung::Spezialisierung("Erst sprechen".into());
        assert_ne!(freigabe(&held, &wahl).unwrap(), vorher);
        wahl.auspraegung = Merkmalsauspraegung::Spezialisierung("   ".into());
        assert!(pruefe(&held, &paket, &wahl).is_err());
    }

    #[test]
    fn kodex_mit_weiterer_bindung_braucht_inhaltspruefung() {
        let (_, mut held, wahl) = testfall("prinzipientreue", "4 Ehrenwort halten");
        assert!(freigabe(&held, &wahl).is_none());
        let (_, _, andere) = testfall("moralkodex-probe", "Test");
        held.nachteile.as_mut().unwrap().push(andere);
        assert!(freigabe(&held, &wahl)
            .unwrap()
            .contains("4 Ehrenwort halten"));
        assert!(werte("9", false).is_err());
        assert_eq!(werte("4 Ehrenwort halten", false), Ok(vec![4]));
    }
}
