use super::*;
use std::collections::BTreeSet;

fn gleiche_referenz(r: &Katalogreferenz, art: Katalogart, id: &KatalogId) -> bool {
    matches!(r, Katalogreferenz::Aufgeloest {katalogart, id: rid, ..} if *katalogart == art && rid == id)
}

pub(super) fn angebote(held: &Heldenentwurf, paket: &Regelpaket) -> Vec<Paketwahlangebot> {
    let Some(a) = &held.auswahlen else {
        return vec![];
    };
    let kontext = Auswertungskontext {
        held,
        gewaehlt: kulturvarianten::wirksame_auswahl(held, paket),
        magiestatus: magiestatus(paket, held),
    };
    let mut ergebnis = Vec::new();
    for ursprung in a
        .rasse
        .iter()
        .chain(&a.rassenvarianten)
        .chain(a.kultur.iter())
        .chain(&a.kulturvarianten)
        .chain(a.profession.iter())
        .chain(&a.professionsvarianten)
    {
        let Katalogreferenz::Aufgeloest {
            katalogart: art,
            id,
            ..
        } = ursprung
        else {
            continue;
        };
        if *art == Katalogart::Kulturvariante && !kontext.gewaehlt.contains(&(*art, id.clone())) {
            continue;
        }
        if *art == Katalogart::Professionsvariante
            && !professionspaketpfad(paket, *art, id).is_some_and(|pfad| {
                pfad.first().is_some_and(|(art, id)| {
                    a.profession
                        .as_ref()
                        .is_some_and(|r| gleiche_referenz(r, *art, id))
                }) && pfad.iter().skip(1).all(|(art, id)| {
                    a.professionsvarianten
                        .iter()
                        .any(|r| gleiche_referenz(r, *art, id))
                })
            })
        {
            continue;
        }
        let mut ops: Vec<&Paketoperation> = vec![];
        let mut kontextregeln: Vec<&BedingteRegel> = vec![];
        match art {
            Katalogart::Rasse => {
                if let Some(p) = paket.kataloge.rasse.get(id) {
                    kontextregeln.extend(&p.besonderheiten);
                }
            }
            Katalogart::Rassenvariante => {
                if let Some(p) = paket.kataloge.rassenvariante.get(id) {
                    ops.extend(&p.operationen);
                }
            }
            Katalogart::Kultur => {
                if let Some(p) = paket.kataloge.kultur.get(id) {
                    ops.extend(&p.modifikationen);
                    kontextregeln.extend(&p.kontextregeln);
                }
            }
            Katalogart::Kulturvariante => {
                if let Some(p) = paket.kataloge.kulturvariante.get(id) {
                    ops.extend(&p.operationen);
                }
            }
            Katalogart::Profession | Katalogart::Professionsvariante => {
                let p = if *art == Katalogart::Profession {
                    paket.kataloge.profession.get(id)
                } else {
                    paket.kataloge.professionsvariante.get(id)
                };
                if let Some(p) = p {
                    ops.extend(&p.operationen);
                    kontextregeln.extend(&p.kontextregeln);
                }
            }
            _ => {}
        }
        for r in kontextregeln {
            if r.status == Katalogauswahlstatus::Standard
                && matches!(r.regel, Regelreferenz::Aufgeloest { .. })
            {
                match pruefe_bedingung(&r.wenn, &kontext) {
                    Ok(true) => ops.extend(&r.dann),
                    Ok(false) => ops.extend(&r.sonst),
                    _ => {}
                }
            }
        }
        for op in ops {
            let Paketoperation::MerkmalVergeben { definition: d } = op else {
                continue;
            };
            let Merkmalsauswahl::Wahl { optionen } = &d.auswahl else {
                continue;
            };
            if !merkmalsvergabe_gueltig(paket, *art, id, d) {
                continue;
            }
            ergebnis.push(Paketwahlangebot {
                ursprung: ursprung.clone(),
                titel: Some(format!(
                    "{} (automatisch {} Punkte)",
                    d.beschreibung, d.wert
                )),
                gruppe: Wahlgruppe {
                    id: d.id.clone(),
                    minimum: 1,
                    maximum: 1,
                    verschieden: true,
                    ausschluss_wahlgruppen: BTreeSet::new(),
                    ausgeschlossene_optionen: BTreeSet::new(),
                    optionen: optionen.clone(),
                    wert_je_wahl: Wertausdruck::Ganzzahl { wert: 0 },
                    punktebudget: None,
                    maximum_pro_option: None,
                    ziel_muss_aktiv_sein: false,
                },
            });
        }
    }
    ergebnis
}

impl Auswertung {
    pub(super) fn vergebe_punktmerkmale(
        &mut self,
        ops: &[(Paketoperation, String, Quellenreferenz, Katalogart)],
        paket: &Regelpaket,
    ) {
        let mut slots = BTreeSet::new();
        for (op, ursprung, _, art) in ops {
            let Paketoperation::MerkmalVergeben { definition: d } = op else {
                continue;
            };
            let uid = KatalogId::neu(ursprung.clone()).expect("Paket-ID");
            let pruefpfad = match art {
                Katalogart::Rasse | Katalogart::Rassenvariante => "/auswahlen/rasse",
                Katalogart::Kultur | Katalogart::Kulturvariante => "/auswahlen/kultur",
                _ => "/auswahlen/profession",
            };
            if !merkmalsvergabe_gueltig(paket, *art, &uid, d) {
                self.fehler(
                    MERKMAL_REGEL,
                    "MERKMALSVERGABE_UNGUELTIG",
                    pruefpfad,
                    "Die automatische Punktevergabe ist nicht ausführbar.",
                );
                continue;
            }
            let herkunftsart = match art {
                Katalogart::Rasse => "rasse",
                Katalogart::Rassenvariante => "rassenvariante",
                Katalogart::Kultur => "kultur",
                Katalogart::Kulturvariante => "kulturvariante",
                Katalogart::Profession => "profession",
                Katalogart::Professionsvariante => "professionsvariante",
                _ => continue,
            };
            let instanz = format!("auto-punkte:{herkunftsart}:{ursprung}:{}", d.id.as_str());
            if !slots.insert(instanz.clone()) {
                continue;
            }
            let id = match &d.auswahl {
                Merkmalsauswahl::Fest { merkmal } => regeldatenreferenz_id(merkmal).cloned(),
                Merkmalsauswahl::Wahl { optionen } => {
                    let wahlen = self
                        .held
                        .auswahlen
                        .iter()
                        .flat_map(|a| &a.paketwahlen)
                        .filter(|w| {
                            gleiche_referenz(&w.ursprung, *art, &uid) && w.wahlgruppen_id == d.id
                        })
                        .collect::<Vec<_>>();
                    if wahlen.len() == 1
                        && wahlen[0].gewaehlt.len() == 1
                        && wahlen[0].punkteverteilung.is_none()
                    {
                        let r = &wahlen[0].gewaehlt[0];
                        optionen.iter().find_map(|o| match o {
                            RegeldatenKatalogreferenz::Aufgeloest { katalogart, id }
                                if gleiche_referenz(r, *katalogart, id) =>
                            {
                                Some(id.clone())
                            }
                            _ => None,
                        })
                    } else {
                        None
                    }
                }
            };
            let Some(id) = id else {
                self.fehler(MERKMAL_REGEL, "MERKMALSWAHL_UNGUELTIG", pruefpfad, "Genau eine zulässige schlechte Eigenschaft muss gewählt werden; die Paketpunkte sind fest vorgegeben.");
                continue;
            };
            self.buche_punktmerkmal(paket, *art, id, instanz, i32::from(d.wert), &d.quelle);
        }
    }

    pub(super) fn buche_punktmerkmal(
        &mut self,
        paket: &Regelpaket,
        art: Katalogart,
        id: KatalogId,
        instanz: String,
        wert: i32,
        quelle: &Quellenreferenz,
    ) {
        let m = &paket.kataloge.merkmal[&id];
        let i = &paket.referenzindex.merkmal[&id];
        self.held
            .nachteile
            .get_or_insert_with(Vec::new)
            .push(Merkmalswahl {
                katalog: Katalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Merkmal,
                    id: id.clone(),
                    anzeig_name: i.anzeig_name.clone(),
                    katalogversion: i.katalogversion.clone(),
                    quelle: i.quelle.clone(),
                },
                instanz_id: InstanzId::neu(instanz).expect("Paketinstanz"),
                herkunft: match art {
                    Katalogart::Rasse | Katalogart::Rassenvariante => Merkmalsherkunft::Rasse,
                    Katalogart::Kultur | Katalogart::Kulturvariante => Merkmalsherkunft::Kultur,
                    _ => Merkmalsherkunft::Profession,
                },
                auspraegung: Merkmalsauspraegung::Integer(wert),
                gp_formel: Formeltext::neu(format!("katalog:{}", id.as_str())).expect("Formel"),
                gp_wert_effektiv: 0,
                auswahlstatus: Auswahlstatus::Paketgebunden,
                marker: merkmalsmarker(&m.marker),
                voraussetzungen_erfuellt: true,
                zaehlt_zum_nachteil_limit: false,
                zaehlt_zum_schlechte_eigenschaft_limit: false,
                automatisch: true,
                quelle: quelle.clone(),
            });
    }
}

/// Freiwillige Integer-Werte sind zusätzliche Punkte. Automatische Anteile
/// werden ausschließlich aus dem aktiven Paket rekonstruiert.
pub(super) fn freiwilliger_beitrag_gueltig(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    w: &Merkmalswahl,
    d: &Merkmalseintrag,
) -> bool {
    if !punktmerkmal_gueltig(paket, d) {
        return false;
    }
    let Merkmalsauspraegung::Integer(eigen) = w.auspraegung else {
        return false;
    };
    if w.automatisch {
        return eigen > 0;
    }
    let passend = held
        .nachteile
        .iter()
        .flatten()
        .filter(|m| heldenreferenz_id(&m.katalog) == Some(&d.id))
        .collect::<Vec<_>>();
    let automatisch: i64 = passend
        .iter()
        .filter(|m| m.automatisch)
        .filter_map(|m| match m.auspraegung {
            Merkmalsauspraegung::Integer(n) => Some(i64::from(n)),
            _ => None,
        })
        .sum();
    let b = d.punktebereich.as_ref().expect("geprüft");
    passend.iter().filter(|m| !m.automatisch).count() == 1
        && eigen > 0
        && automatisch + i64::from(eigen) >= i64::from(b.minimum)
        && automatisch + i64::from(eigen) <= i64::from(b.maximum)
}
