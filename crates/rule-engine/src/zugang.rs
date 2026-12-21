use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RkpZugangsstatus {
    Passend,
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
    let varianten = held
        .auswahlen
        .as_ref()
        .map_or(&[][..], |a| &a.professionsvarianten);
    rkp_zugangshinweise_fuer_pfad(held, paket, art, id, varianten)
}

/// Grundstatus und Suchmetadaten für dasselbe Paket in Regelprüfung und Wizard.
pub fn rkp_auswahlprofil<'a>(
    paket: &'a Regelpaket,
    art: Katalogart,
    id: &KatalogId,
) -> (Katalogauswahlstatus, Option<&'a RkpAuswahlmetadaten>) {
    match art {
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
    .map_or(
        (Katalogauswahlstatus::Ausstehend, None),
        |(status, daten)| (status, daten.as_ref()),
    )
}

fn rkp_zugangshinweise_fuer_pfad(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    art: Katalogart,
    id: &KatalogId,
    berufsvarianten: &[Katalogreferenz],
) -> Vec<RkpZugangshinweis> {
    let mut hinweise = Vec::new();
    let (status, metadaten) = rkp_auswahlprofil(paket, art, id);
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
                // Der Wortlaut gehört zum gespeicherten Freigabekontext.
                if art == Katalogart::Rasse && status == Katalogauswahlstatus::Spielleiterfreigabe {
                    "Diese Rassenwahl benötigt eine Spielleiterfreigabe."
                } else {
                    "Dieses Paket benötigt eine Spielleiterfreigabe."
                },
            ))
        }
        Katalogauswahlstatus::Optional | Katalogauswahlstatus::Ausstehend => hinweise
            .push(hinweis(
            RkpZugangsstatus::Gesperrt,
            "RKP_NICHT_FREIGESCHALTET",
            "Für dieses Paket fehlen verbindliche Regeln oder eine zugeordnete optionale Regel.",
        )),
    }
    if let Some(m) = metadaten.filter(|m| !m.vollstaendig) {
        let teilpfad_gewaehlt = berufsvarianten
            .iter()
            .filter_map(heldenreferenz_id)
            .any(|id| m.waehlbare_teilpfade.contains(id));
        if !teilpfad_gewaehlt {
            hinweise.push(hinweis(
            if m.waehlbare_teilpfade.is_empty() { RkpZugangsstatus::Gesperrt } else { RkpZugangsstatus::Offen },
            "RKP_DATEN_UNVOLLSTAENDIG",
            if m.waehlbare_teilpfade.is_empty() { "Die Regeldaten dieses Pakets sind noch nicht vollständig geprüft." } else { "Dieses Paket benötigt ein vollständig ausgearbeitetes Berufsprofil; die übrigen Pfade sind noch offen." },
        ));
        }
    }
    let kontext = zugangskontext(held, paket);
    let auswahlen = held.auswahlen.as_ref();
    match art {
        Katalogart::Kultur => {
            let rasse = auswahlen
                .and_then(|a| a.rasse.as_ref())
                .and_then(heldenreferenz_id)
                .and_then(|r| paket.kataloge.rasse.get(r));
            if let Some(rasse) = rasse {
                let mut ersatz = auswahlen
                    .into_iter()
                    .flat_map(|a| &a.rassenvarianten)
                    .filter_map(heldenreferenz_id)
                    .filter_map(|id| paket.kataloge.rassenvariante.get(id))
                    .filter(|v| v.basis_id == rasse.id)
                    .filter_map(|v| v.kulturzugaenge.as_ref());
                let erste = ersatz.next();
                if ersatz.next().is_some() {
                    return vec![hinweis(
                        RkpZugangsstatus::Gesperrt,
                        "RASSEN_KULTURZUGANG_MEHRDEUTIG",
                        "Mehrere gewählte Rassenvarianten ersetzen die Kulturzugänge.",
                    )];
                }
                let (ueblich, moeglich) = erste
                    .map_or((&rasse.uebliche_kulturen, &rasse.moegliche_kulturen), |z| {
                        (&z.ueblich, &z.moeglich)
                    });
                let passend = ueblich
                    .iter()
                    .chain(moeglich)
                    .filter(|z| regeldatenreferenz_id(&z.referenz) == Some(id))
                    .collect::<Vec<_>>();
                if (!ueblich.is_empty() || !moeglich.is_empty()) && passend.is_empty() {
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
                    // Die Unterauswahl erscheint erst nach Wahl ihrer Grundkultur.
                    // Eine solche noch offene Bedingung verhindert weiterhin den Abschluss.
                    if let Some(bedingung) = bedingungen.iter().find(|bedingung| {
                        matches!(bedingung, Bedingung::Katalogauswahl {
                            gewaehlt: true,
                            referenz: RegeldatenKatalogreferenz::Aufgeloest {
                                katalogart: Katalogart::Kulturvariante, id: variante,
                            },
                        } if paket.kataloge.kulturvariante.get(variante).is_some_and(|v| &v.basis_id == id)
                            && paket.kataloge.kultur.get(id).is_some_and(|k| k.varianten.contains(variante)))
                    }) {
                        hinweise.push(hinweis(
                            RkpZugangsstatus::Offen,
                            "KULTUR_ZUGANGSBEDINGUNG",
                            &beschreibe_bedingung(bedingung, &kontext, paket),
                        ));
                    } else {
                        bedingungshinweise(
                            &bedingungen,
                            &kontext,
                            paket,
                            "KULTUR_ZUGANGSBEDINGUNG",
                            &mut hinweise,
                        );
                    }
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
            if let Some(kultur) = gewaehlte_kultur(held, paket) {
                hinweise.extend(professionskulturhinweise(
                    kultur,
                    art,
                    id,
                    &kontext,
                    paket,
                    true,
                    berufsvarianten,
                ));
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
                    paket,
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

pub(super) fn zusatzprofessionszugangshinweise(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    art: Katalogart,
    id: &KatalogId,
    berufsvarianten: &[Katalogreferenz],
) -> Vec<RkpZugangshinweis> {
    let Some(kultur) =
        gewaehlte_kultur(held, paket).filter(|kultur| !kultur.professionzugaenge.is_empty())
    else {
        return Vec::new();
    };
    if kultur_hat_offene_professionsgruppen(kultur) {
        return rkp_zugangshinweise_fuer_pfad(held, paket, art, id, berufsvarianten);
    }

    // Historische Kulturpakete können einzelne Zugänge enthalten. Eine
    // fehlende Zuordnung in dieser Liste war bei Zusatzberufen zulässig.
    // Ausdrückliche Ausschlüsse und eingetragene Bedingungen gelten auch
    // ohne offene Professionsgruppe.
    let kontext = zugangskontext(held, paket);
    professionskulturhinweise(
        kultur,
        art,
        id,
        &kontext,
        paket,
        kulturvarianten::gepruefter_kulturursprung(paket, Katalogart::Kultur, &kultur.id),
        berufsvarianten,
    )
}

/// Ob die Kultur genau diesen Berufsunterpfad freigibt, ohne seinen Grundberuf
/// oder andere Profile freizugeben.
pub fn ausdruecklicher_kulturunterpfad(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    id: &KatalogId,
) -> bool {
    let Some(kultur) = gewaehlte_kultur(held, paket) else {
        return false;
    };
    let kontext = zugangskontext(held, paket);
    let pfad = professionspaketpfad(paket, Katalogart::Professionsvariante, id).unwrap_or_default();
    kulturvarianten::gepruefter_kulturursprung(paket, Katalogart::Kultur, &kultur.id)
        && !pfad.is_empty()
        && kultur.professionzugaenge.iter().any(|zugang| {
            passt_zugang(zugang, &kontext)
                && referenz_passend(&zugang.referenz, Katalogart::Professionsvariante, id)
        })
        && !kultur
            .professionzugaenge
            .iter()
            .flat_map(|z| &z.ausschluesse)
            .any(|r| pfad.iter().any(|(art, id)| referenz_passend(r, *art, id)))
}

pub(super) fn kulturell_seltener_professionspfad(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    art: Katalogart,
    id: &KatalogId,
) -> bool {
    let Some(kultur) = gewaehlte_kultur(held, paket) else {
        return false;
    };
    let kontext = zugangskontext(held, paket);
    let Some(pfad) = professionspaketpfad(paket, art, id) else {
        return false;
    };
    for (art, id) in pfad.into_iter().rev() {
        let mut zugaenge = kultur
            .professionzugaenge
            .iter()
            .filter(|z| passt_zugang(z, &kontext) && referenz_passend(&z.referenz, art, &id))
            .peekable();
        if zugaenge.peek().is_some() {
            return zugaenge.all(|z| z.haeufigkeit == Haeufigkeit::Selten);
        }
    }
    false
}

fn referenz_passend(referenz: &RegeldatenKatalogreferenz, art: Katalogart, id: &KatalogId) -> bool {
    matches!(referenz, RegeldatenKatalogreferenz::Aufgeloest { katalogart, id: ziel }
        if *katalogart == art && ziel == id)
}

fn passt_zugang(zugang: &Professionzugang, kontext: &Auswertungskontext<'_>) -> bool {
    zugang
        .bedingungen
        .iter()
        .all(|b| pruefe_bedingung(b, kontext) == Ok(true))
}

fn gewaehlte_kultur<'a>(held: &Heldenentwurf, paket: &'a Regelpaket) -> Option<&'a Kultureintrag> {
    held.auswahlen
        .as_ref()
        .and_then(|a| a.kultur.as_ref())
        .and_then(heldenreferenz_id)
        .and_then(|id| paket.kataloge.kultur.get(id))
}

fn zugangskontext<'a>(held: &'a Heldenentwurf, paket: &Regelpaket) -> Auswertungskontext<'a> {
    Auswertungskontext {
        held,
        gewaehlt: kulturvarianten::wirksame_auswahl(held, paket),
        magiestatus: magiestatus(paket, held),
    }
}

fn professionskulturhinweise(
    kultur: &Kultureintrag,
    art: Katalogart,
    id: &KatalogId,
    kontext: &Auswertungskontext<'_>,
    paket: &Regelpaket,
    nicht_zugeordnet_pruefen: bool,
    berufsvarianten: &[Katalogreferenz],
) -> Vec<RkpZugangshinweis> {
    let pfad = professionspaketpfad(paket, art, id).unwrap_or_default();
    let liegt_im_pfad = |referenz: &RegeldatenKatalogreferenz| match referenz {
        RegeldatenKatalogreferenz::Aufgeloest { katalogart, id } => pfad
            .iter()
            .any(|(art, pfad_id)| art == katalogart && pfad_id == id),
        RegeldatenKatalogreferenz::Ausstehend { .. } => false,
    };
    if kultur
        .professionzugaenge
        .iter()
        .flat_map(|zugang| &zugang.ausschluesse)
        .any(liegt_im_pfad)
    {
        return vec![hinweis(
            RkpZugangsstatus::Gesperrt,
            "PROFESSION_KULTUR_AUSSCHLUSS",
            "Diese Profession oder Variante ist für die Kultur ausdrücklich ausgeschlossen.",
        )];
    }

    let zugaenge = kultur
        .professionzugaenge
        .iter()
        .filter(|zugang| liegt_im_pfad(&zugang.referenz))
        .collect::<Vec<_>>();
    let zugang_erfuellt = zugaenge.iter().any(|z| passt_zugang(z, kontext));
    if !zugang_erfuellt
        && kulturvarianten::gepruefter_kulturursprung(paket, Katalogart::Kultur, &kultur.id)
    {
        let erlaubte_unterpfade = kultur
            .professionzugaenge
            .iter()
            .filter_map(|zugang| {
                let RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Professionsvariante,
                    id: ziel,
                } = &zugang.referenz
                else {
                    return None;
                };
                let kette = professionspaketpfad(paket, Katalogart::Professionsvariante, ziel)?;
                (kette[..kette.len() - 1]
                    .iter()
                    .any(|(art_im_pfad, id_im_pfad)| *art_im_pfad == art && id_im_pfad == id)
                    && ausdruecklicher_kulturunterpfad(kontext.held, paket, ziel))
                .then_some(ziel)
            })
            .collect::<Vec<_>>();
        if !erlaubte_unterpfade.is_empty() {
            let unterpfad_gewaehlt = berufsvarianten
                .iter()
                .filter_map(heldenreferenz_id)
                .any(|id| erlaubte_unterpfade.contains(&id));
            if unterpfad_gewaehlt {
                return vec![hinweis(
                    RkpZugangsstatus::Passend,
                    "PROFESSION_KULTURZUGANG_BESTAETIGT",
                    "Kultureller Zugang über ein zulässiges Berufsprofil bestätigt.",
                )];
            }
            return vec![hinweis(
                RkpZugangsstatus::Offen,
                "PROFESSION_KULTURUNTERPFAD_FEHLT",
                "Wähle ein für diese Kultur zugelassenes Berufsprofil.",
            )];
        }
    }
    if zugaenge.is_empty() {
        if !nicht_zugeordnet_pruefen || kultur.professionzugaenge.is_empty() {
            return Vec::new();
        }
        return vec![if kultur_hat_offene_professionsgruppen(kultur) {
            hinweis(
                RkpZugangsstatus::Offen,
                "PROFESSION_KULTURZUGANG_AUSSTEHEND",
                "Der kulturelle Zugang für diese Profession ist noch offen.",
            )
        } else {
            hinweis(
                RkpZugangsstatus::Gesperrt,
                "PROFESSION_NICHT_MIT_KULTUR_KOMPATIBEL",
                "Die gewählte Profession ist der Kultur nicht zugeordnet.",
            )
        }];
    }
    if zugang_erfuellt {
        if kulturell_seltener_professionspfad(kontext.held, paket, art, id) {
            return vec![hinweis(
                RkpZugangsstatus::Passend,
                "PROFESSION_KULTURZUGANG_SELTEN",
                "Dieser Beruf ist in der Kultur nur selten üblich.",
            )];
        }
        return vec![hinweis(
            RkpZugangsstatus::Passend,
            "PROFESSION_KULTURZUGANG_BESTAETIGT",
            "Kultureller Zugang bestätigt.",
        )];
    }

    let mut hinweise = Vec::new();
    for z in zugaenge {
        bedingungshinweise(
            &z.bedingungen.iter().collect::<Vec<_>>(),
            kontext,
            paket,
            "PROFESSION_ZUGANGSBEDINGUNG",
            &mut hinweise,
        );
    }
    hinweise
}

fn kultur_hat_offene_professionsgruppen(kultur: &Kultureintrag) -> bool {
    kultur.professionzugaenge.iter().any(|zugang| {
        matches!(
            zugang.referenz,
            RegeldatenKatalogreferenz::Ausstehend {
                katalogart: Katalogart::Professionsgruppe,
                ..
            }
        )
    })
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
    paket: &Regelpaket,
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
                beschreibe_bedingung(bedingung, kontext, paket),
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
        | Wertausdruck::Zauberwert { .. }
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

pub(super) fn beschreibe_bedingung(
    bedingung: &Bedingung,
    kontext: &Auswertungskontext<'_>,
    paket: &Regelpaket,
) -> String {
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
        Bedingung::Katalogauswahl {
            referenz:
                RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Kulturvariante,
                    id,
                },
            gewaehlt: true,
        } => {
            let name = indexeintrag(paket, Katalogart::Kulturvariante, id)
                .map_or(id.as_str(), |eintrag| eintrag.anzeig_name.as_str());
            format!("Im Kulturschritt „{name}“ wählen.")
        }
        Bedingung::Katalogauswahl {
            referenz:
                RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Kultur,
                    id,
                },
            gewaehlt: true,
        } => {
            let name = indexeintrag(paket, Katalogart::Kultur, id)
                .map_or(id.as_str(), |eintrag| eintrag.anzeig_name.as_str());
            format!("Kultur „{name}“ wählen.")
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
            .map(|b| beschreibe_bedingung(b, kontext, paket))
            .collect::<Vec<_>>()
            .join(" UND "),
        Bedingung::MindestensEine { bedingungen } => bedingungen
            .iter()
            .map(|b| beschreibe_bedingung(b, kontext, paket))
            .collect::<Vec<_>>()
            .join(" ODER "),
        Bedingung::Nicht { bedingung } => format!(
            "Nicht zulässig: {}",
            beschreibe_bedingung(bedingung, kontext, paket)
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
