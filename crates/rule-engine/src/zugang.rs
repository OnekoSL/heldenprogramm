use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RkpZugangsstatus {
    Offen,
    FreigabeErforderlich,
    Gesperrt,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RkpZugangshinweis {
    pub status: RkpZugangsstatus,
    pub code: &'static str,
    pub meldung: String,
}

/// Gemeinsame Zugangskontrolle für Optionslisten und tatsächlich gewählte Pakete.
/// Fehlende spätere Eingaben bleiben offen; ein ausdrücklicher Ausschluss ist
/// unabhängig von einer Spielleiterentscheidung wirksam.
pub fn rkp_zugangshinweise(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    art: Katalogart,
    id: &KatalogId,
) -> Vec<RkpZugangshinweis> {
    let mut hinweise = Vec::new();
    let (status, metadaten) = match art {
        Katalogart::Rasse => paket
            .kataloge
            .rasse
            .get(id)
            .map(|p| (p.auswahlstatus, &p.auswahlmetadaten)),
        Katalogart::Kultur => paket
            .kataloge
            .kultur
            .get(id)
            .map(|p| (p.auswahlstatus, &p.auswahlmetadaten)),
        Katalogart::Profession => paket
            .kataloge
            .profession
            .get(id)
            .map(|p| (p.auswahlstatus, &p.auswahlmetadaten)),
        Katalogart::Professionsvariante => paket
            .kataloge
            .professionsvariante
            .get(id)
            .map(|p| (p.auswahlstatus, &p.auswahlmetadaten)),
        Katalogart::Rassenvariante => paket
            .kataloge
            .rassenvariante
            .get(id)
            .map(|p| (Katalogauswahlstatus::Standard, &p.auswahlmetadaten)),
        Katalogart::Kulturvariante => paket
            .kataloge
            .kulturvariante
            .get(id)
            .map(|p| (Katalogauswahlstatus::Standard, &p.auswahlmetadaten)),
        _ => None,
    }
    .unwrap_or((Katalogauswahlstatus::Ausstehend, &None));
    match status {
        Katalogauswahlstatus::Standard => {}
        Katalogauswahlstatus::Spielleiterentscheid | Katalogauswahlstatus::Spielleiterfreigabe => {
            hinweise.push(hinweis(
                RkpZugangsstatus::FreigabeErforderlich,
                if art == Katalogart::Rasse {
                    "RASSENWAHL_SPIELLEITERFREIGABE_FEHLT"
                } else {
                    "RKP_SPIELLEITERFREIGABE"
                },
                "Dieses Paket benötigt eine Spielleiterfreigabe.",
            ))
        }
        Katalogauswahlstatus::Optional | Katalogauswahlstatus::Ausstehend => hinweise
            .push(hinweis(
            RkpZugangsstatus::Gesperrt,
            "RKP_NICHT_FREIGESCHALTET",
            "Für dieses Paket fehlen verbindliche Regeln oder eine zugeordnete optionale Regel.",
        )),
    }
    if let Some(m) = metadaten.as_ref().filter(|m| !m.vollstaendig) {
        let teilpfad_gewaehlt = held.auswahlen.as_ref().is_some_and(|a| {
            a.professionsvarianten
                .iter()
                .filter_map(heldenreferenz_id)
                .any(|id| m.waehlbare_teilpfade.contains(id))
        });
        if !teilpfad_gewaehlt {
            hinweise.push(hinweis(
            if m.waehlbare_teilpfade.is_empty() { RkpZugangsstatus::Gesperrt } else { RkpZugangsstatus::Offen },
            "RKP_DATEN_UNVOLLSTAENDIG",
            if m.waehlbare_teilpfade.is_empty() { "Die Regeldaten dieses Pakets sind noch nicht vollständig geprüft." } else { "Dieses Paket benötigt ein vollständig ausgearbeitetes Berufsprofil; die übrigen Pfade sind noch offen." },
        ));
        }
    }
    let kontext = Auswertungskontext {
        held,
        gewaehlt: ausgewaehlte_ids(held),
        magiestatus: magiestatus(paket, held),
    };
    let auswahlen = held.auswahlen.as_ref();
    match art {
        Katalogart::Kultur => {
            let rasse = auswahlen
                .and_then(|a| a.rasse.as_ref())
                .and_then(heldenreferenz_id)
                .and_then(|r| paket.kataloge.rasse.get(r));
            if let Some(rasse) = rasse {
                let zuordnungen = rasse
                    .uebliche_kulturen
                    .iter()
                    .chain(&rasse.moegliche_kulturen)
                    .collect::<Vec<_>>();
                let passend = zuordnungen
                    .iter()
                    .filter(|z| regeldatenreferenz_id(&z.referenz) == Some(id))
                    .collect::<Vec<_>>();
                if !zuordnungen.is_empty() && passend.is_empty() {
                    hinweise.push(hinweis(
                        RkpZugangsstatus::Gesperrt,
                        "KULTUR_NICHT_MIT_RASSE_KOMPATIBEL",
                        "Die gewählte Kultur ist der Rasse nicht zugeordnet.",
                    ));
                } else if !passend.is_empty()
                    && !passend.iter().any(|z| {
                        z.bedingung
                            .as_ref()
                            .is_none_or(|b| pruefe_bedingung(b, &kontext) == Ok(true))
                    })
                {
                    let bedingungen = passend
                        .iter()
                        .filter_map(|z| z.bedingung.as_ref())
                        .collect::<Vec<_>>();
                    bedingungshinweise(
                        &bedingungen,
                        &kontext,
                        "KULTUR_ZUGANGSBEDINGUNG",
                        &mut hinweise,
                    );
                }
            } else {
                hinweise.push(hinweis(
                    RkpZugangsstatus::Offen,
                    "KULTUR_RASSE_OFFEN",
                    "Zuerst eine Rasse wählen.",
                ));
            }
        }
        Katalogart::Profession | Katalogart::Professionsvariante => {
            let kultur = auswahlen
                .and_then(|a| a.kultur.as_ref())
                .and_then(heldenreferenz_id)
                .and_then(|k| paket.kataloge.kultur.get(k));
            if let Some(kultur) = kultur {
                let pfad = professionspaketpfad(paket, art, id).unwrap_or_default();
                let zugaenge = kultur
                    .professionzugaenge
                    .iter()
                    .filter(|z| {
                        let RegeldatenKatalogreferenz::Aufgeloest { katalogart, id } = &z.referenz
                        else {
                            return false;
                        };
                        pfad.contains(&(*katalogart, id.clone()))
                    })
                    .collect::<Vec<_>>();
                if !kultur.professionzugaenge.is_empty() && zugaenge.is_empty() {
                    hinweise.push(hinweis(
                        RkpZugangsstatus::Gesperrt,
                        "PROFESSION_NICHT_MIT_KULTUR_KOMPATIBEL",
                        "Die gewählte Profession ist der Kultur nicht zugeordnet.",
                    ));
                }
                // Ausdrückliche Ausschlüsse werden vor möglichen Zugängen geprüft.
                if kultur
                    .professionzugaenge
                    .iter()
                    .flat_map(|z| &z.ausschluesse)
                    .any(|a| {
                        let RegeldatenKatalogreferenz::Aufgeloest { katalogart, id } = a else {
                            return false;
                        };
                        pfad.contains(&(*katalogart, id.clone()))
                    })
                {
                    hinweise.push(hinweis(RkpZugangsstatus::Gesperrt, "PROFESSION_KULTUR_AUSSCHLUSS", "Diese Profession oder Variante ist für die Kultur ausdrücklich ausgeschlossen."));
                }
                if !zugaenge.iter().any(|z| {
                    z.bedingungen
                        .iter()
                        .all(|b| pruefe_bedingung(b, &kontext) == Ok(true))
                }) {
                    for z in zugaenge {
                        bedingungshinweise(
                            &z.bedingungen.iter().collect::<Vec<_>>(),
                            &kontext,
                            "PROFESSION_ZUGANGSBEDINGUNG",
                            &mut hinweise,
                        );
                    }
                }
            } else {
                hinweise.push(hinweis(
                    RkpZugangsstatus::Offen,
                    "PROFESSION_KULTUR_OFFEN",
                    "Zuerst eine Kultur wählen.",
                ));
            }
        }
        Katalogart::Kulturvariante => {
            if let Some(v) = paket.kataloge.kulturvariante.get(id) {
                bedingungshinweise(
                    &v.voraussetzungen.iter().collect::<Vec<_>>(),
                    &kontext,
                    "KULTURVARIANTE_VORAUSSETZUNG",
                    &mut hinweise,
                );
                if let Some(a) = auswahlen {
                    if a.kulturvarianten
                        .iter()
                        .filter_map(heldenreferenz_id)
                        .any(|id| v.konflikte.contains(id))
                    {
                        match v.kombinationsstatus {
                            Kombinationsstatus::Erlaubt => {}
                            Kombinationsstatus::Verboten => hinweise.push(hinweis(RkpZugangsstatus::Gesperrt, "KULTURVARIANTE_UNVEREINBAR", "Diese Kulturvarianten dürfen nicht kombiniert werden.")),
                            Kombinationsstatus::Spielleiterentscheid => hinweise.push(hinweis(RkpZugangsstatus::FreigabeErforderlich, "KULTURVARIANTEN_SPIELLEITERENTSCHEID", "Die Kulturvariantenkombination benötigt eine Spielleiterentscheidung.")),
                        }
                    }
                }
            }
        }
        _ => {}
    }
    hinweise
}

fn hinweis(status: RkpZugangsstatus, code: &'static str, meldung: &str) -> RkpZugangshinweis {
    RkpZugangshinweis {
        status,
        code,
        meldung: meldung.into(),
    }
}

fn bedingungshinweise(
    bedingungen: &[&Bedingung],
    kontext: &Auswertungskontext<'_>,
    code: &'static str,
    hinweise: &mut Vec<RkpZugangshinweis>,
) {
    for bedingung in bedingungen {
        let (status, meldung) = match pruefe_bedingung(bedingung, kontext) {
            Ok(true) => continue,
            Ok(false) => (
                if spaeter_erfuellbar(bedingung, kontext) {
                    RkpZugangsstatus::Offen
                } else {
                    RkpZugangsstatus::Gesperrt
                },
                beschreibe_bedingung(bedingung, kontext),
            ),
            Err(Ausdrucksfehler::FehlenderWert(wert)) => (
                RkpZugangsstatus::Offen,
                format!("Zugangsbedingung offen: {wert} noch nicht festgelegt."),
            ),
            Err(fehler) => (
                RkpZugangsstatus::Gesperrt,
                format!("Zugangsbedingung nicht auswertbar: {fehler:?}"),
            ),
        };
        hinweise.push(RkpZugangshinweis {
            status,
            code,
            meldung,
        });
    }
}

fn spaeter_erfuellbar(bedingung: &Bedingung, kontext: &Auswertungskontext<'_>) -> bool {
    match bedingung {
        Bedingung::Alle { bedingungen } => bedingungen
            .iter()
            .all(|b| pruefe_bedingung(b, kontext) == Ok(true) || spaeter_erfuellbar(b, kontext)),
        Bedingung::MindestensEine { bedingungen } => {
            bedingungen.iter().any(|b| spaeter_erfuellbar(b, kontext))
        }
        Bedingung::Nicht { bedingung } => spaeter_erfuellbar(bedingung, kontext),
        Bedingung::Vergleich { links, rechts, .. } => {
            veraenderlicher_wert(links) || veraenderlicher_wert(rechts)
        }
        Bedingung::Katalogauswahl {
            referenz:
                RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Merkmal,
                    ..
                },
            gewaehlt: true,
        } => true,
        _ => false,
    }
}

fn veraenderlicher_wert(wert: &Wertausdruck) -> bool {
    match wert {
        Wertausdruck::Eigenschaft { .. }
        | Wertausdruck::Sozialstatus
        | Wertausdruck::Magiestatus
        | Wertausdruck::Merkmalswert { .. }
        | Wertausdruck::Fertigkeitswert { .. } => true,
        Wertausdruck::Summe { werte }
        | Wertausdruck::Produkt { werte }
        | Wertausdruck::Minimum { werte }
        | Wertausdruck::Maximum { werte } => werte.iter().any(veraenderlicher_wert),
        Wertausdruck::Differenz { links, rechts } => {
            veraenderlicher_wert(links) || veraenderlicher_wert(rechts)
        }
        Wertausdruck::Quotient { zaehler, nenner } => {
            veraenderlicher_wert(zaehler) || veraenderlicher_wert(nenner)
        }
        Wertausdruck::Rundung { wert, .. } => veraenderlicher_wert(wert),
        _ => false,
    }
}

fn beschreibe_bedingung(bedingung: &Bedingung, kontext: &Auswertungskontext<'_>) -> String {
    match bedingung {
        Bedingung::Vergleich {
            links,
            operator,
            rechts,
        } => {
            let operator = match operator {
                Vergleichsoperator::Gleich => "gleich",
                Vergleichsoperator::Ungleich => "ungleich",
                Vergleichsoperator::Mindestens => "mindestens",
                Vergleichsoperator::Hoechstens => "höchstens",
                Vergleichsoperator::Groesser => "größer als",
                Vergleichsoperator::Kleiner => "kleiner als",
                Vergleichsoperator::Enthaelt => "enthält",
                Vergleichsoperator::EnthaeltNicht => "enthält nicht",
            };
            let titel = match links {
                Wertausdruck::Eigenschaft { eigenschaft } => {
                    format!("{eigenschaft:?}").to_uppercase()
                }
                Wertausdruck::Geschlecht => "Geschlecht".into(),
                Wertausdruck::Sozialstatus => "Sozialstatus".into(),
                Wertausdruck::Magiestatus => "Magiestatus".into(),
                _ => "Benötigter Wert".into(),
            };
            let text = |ausdruck| match werte_ausdruck_aus(ausdruck, kontext) {
                Ok(Ausdruckswert::Zahl(w)) => w.to_string(),
                Ok(Ausdruckswert::Text(w)) => w,
                Ok(Ausdruckswert::Wahrheitswert(w)) => w.to_string(),
                Err(_) => "noch offen".into(),
            };
            format!(
                "{titel}: {operator} {} (aktuell {}).",
                text(rechts),
                text(links)
            )
        }
        Bedingung::Katalogauswahl { referenz, gewaehlt } => format!(
            "Paket {} {}.",
            regeldatenreferenz_id(referenz).map_or("unbekannt", KatalogId::as_str),
            if *gewaehlt {
                "muss gewählt sein"
            } else {
                "darf nicht gewählt sein"
            }
        ),
        Bedingung::Alle { bedingungen } => bedingungen
            .iter()
            .map(|b| beschreibe_bedingung(b, kontext))
            .collect::<Vec<_>>()
            .join(" UND "),
        Bedingung::MindestensEine { bedingungen } => bedingungen
            .iter()
            .map(|b| beschreibe_bedingung(b, kontext))
            .collect::<Vec<_>>()
            .join(" ODER "),
        Bedingung::Nicht { bedingung } => format!(
            "Nicht zulässig: {}",
            beschreibe_bedingung(bedingung, kontext)
        ),
        Bedingung::Ausstehend { detail, .. } => detail.clone(),
        Bedingung::Sonderfertigkeitsbesitz { .. } => {
            "Ein entsprechender Sonderfertigkeitsbesitz ist erforderlich.".into()
        }
        Bedingung::Merkmalsbesitz { .. } => {
            "Ein entsprechender Merkmalsbesitz ist erforderlich.".into()
        }
        Bedingung::Merkmalsparameter { wert, .. } => {
            format!("Die Merkmalsausprägung {wert} ist ausgeschlossen oder erforderlich.")
        }
    }
}
