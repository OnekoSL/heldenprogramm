use std::collections::BTreeSet;

use super::*;

const REGEL: &str = "val-profession-ausruestung-001";
pub(super) const PFAD: &str = "/ausruestung/besonderer_besitz";
pub(super) const STUFE_FREIGABE: &str = "BESONDERER_BESITZ_STUFE_FREIGABE";

pub fn besitzstufe(held: &Heldenentwurf) -> Option<i32> {
    let ist_besitzmerkmal = |m: &Merkmalswahl| {
        matches!(&m.katalog, Katalogreferenz::Aufgeloest {
            katalogart: Katalogart::Merkmal, id, ..
        } if id.as_str() == BESITZVORTEIL_ID)
    };
    if held.nachteile.iter().flatten().any(ist_besitzmerkmal) {
        return None;
    }
    let mut vorteile = held
        .vorteile
        .iter()
        .flatten()
        .filter(|m| ist_besitzmerkmal(m));
    let vorteil = vorteile.next()?;
    let stufe = match vorteil.auspraegung {
        Merkmalsauspraegung::Stufe(wert) | Merkmalsauspraegung::Integer(wert) => wert,
        _ => return None,
    };
    (vorteile.next().is_none() && (1..=BESITZSTUFE_MAXIMUM).contains(&stufe)).then_some(stufe)
}

pub fn ist_besitzwahl(wahl: &Paketwahl) -> bool {
    matches!(&wahl.ursprung, Katalogreferenz::Aufgeloest {
        katalogart: Katalogart::Profession, id, ..
    } if wahl.wahlgruppen_id == besitzwahl_id(id))
}

pub fn besitzwahl_basis<'a>(
    held: &Heldenentwurf,
    paket: &'a Regelpaket,
) -> Option<&'a Professionseintrag> {
    let Katalogreferenz::Aufgeloest {
        katalogart: Katalogart::Profession,
        id,
        ..
    } = held.auswahlen.as_ref()?.profession.as_ref()?
    else {
        return None;
    };
    let basis = paket.kataloge.profession.get(id)?;
    (besitzwahl_ursprung(paket, Katalogart::Profession, id)
        && matches!(
            basis.besonderer_besitz.as_slice(),
            [ReferenzOderWahlgruppe::Wahl { .. }]
        ))
    .then_some(basis)
}

pub fn besitzwahl_angebot(held: &Heldenentwurf, paket: &Regelpaket) -> Option<Paketwahlangebot> {
    besitzstufe(held)?;
    let basis = besitzwahl_basis(held, paket)?;
    let (gruppe, _) = besitzgruppe(held, paket, basis).ok()?;
    if gruppe.optionen.is_empty() {
        return None;
    }
    Some(Paketwahlangebot {
        ursprung: heldenreferenz_aus_index(paket, Katalogart::Profession, &basis.id)?,
        gruppe,
        titel: None,
    })
}

pub fn besitzwahl_verfuegbar(held: &Heldenentwurf, paket: &Regelpaket) -> bool {
    besitzwahl_basis(held, paket).is_some_and(|basis| {
        besitzgruppe(held, paket, basis).is_ok_and(|(gruppe, _)| !gruppe.optionen.is_empty())
    })
}

fn besitzgruppe<'a>(
    held: &Heldenentwurf,
    paket: &'a Regelpaket,
    basis: &'a Professionseintrag,
) -> Result<(Wahlgruppe, &'a Quellenreferenz), &'a Quellenreferenz> {
    let [ReferenzOderWahlgruppe::Wahl { gruppe }] = basis.besonderer_besitz.as_slice() else {
        unreachable!("geprüfte Besitzwahl");
    };
    let mut gruppe = gruppe.clone();
    let mut ersatz = None;
    let mut gesehen: BTreeSet<KatalogId> = gruppe
        .optionen
        .iter()
        .filter_map(regeldatenreferenz_id)
        .cloned()
        .collect();
    for referenz in held.auswahlen.iter().flat_map(|a| &a.professionsvarianten) {
        let Katalogreferenz::Aufgeloest {
            katalogart: Katalogart::Professionsvariante,
            id,
            ..
        } = referenz
        else {
            continue;
        };
        let Some(variante) = paket.kataloge.professionsvariante.get(id).filter(|v| {
            besitzwahl_ursprung(paket, Katalogart::Professionsvariante, id)
                && matches!(&v.basisreferenz, Some(RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Profession, id
                }) if id == &basis.id)
        }) else {
            continue;
        };
        for operation in &variante.operationen {
            if let Paketoperation::BesondererBesitzErsetzen { optionen, quelle } = operation {
                if ersatz.replace((optionen, quelle)).is_some() {
                    return Err(quelle);
                }
            }
        }
        for option in &variante.besonderer_besitz {
            if let ReferenzOderWahlgruppe::Referenz { referenz } = option {
                if regeldatenreferenz_id(referenz).is_some_and(|id| gesehen.insert(id.clone())) {
                    gruppe.optionen.push(referenz.clone());
                }
            }
        }
    }
    if let Some((optionen, quelle)) = ersatz {
        gruppe.optionen.clone_from(optionen);
        return Ok((gruppe, quelle));
    }
    Ok((gruppe, &basis.quelle))
}

/// Liefert den gültig gewählten Gegenstand unabhängig von einer nötigen Freigabe.
pub fn gewaehlter_besitzgegenstand(held: &Heldenentwurf) -> Option<&Katalogreferenz> {
    entscheidung(held).ok().flatten()
}

/// Liefert eine einzelne typisierte Entscheidung, einschließlich einer noch offenen Wahl.
pub(super) fn entscheidung(held: &Heldenentwurf) -> Result<Option<&Katalogreferenz>, ()> {
    let mut wahlen = held
        .auswahlen
        .iter()
        .flat_map(|a| &a.paketwahlen)
        .filter(|w| {
            ist_besitzwahl(w)
                && heldenreferenz_id(&w.ursprung)
                    == held
                        .auswahlen
                        .as_ref()
                        .and_then(|a| a.profession.as_ref())
                        .and_then(heldenreferenz_id)
        });
    let Some(wahl) = wahlen.next() else {
        return Ok(None);
    };
    if wahlen.next().is_some() || wahl.punkteverteilung.is_some() {
        return Err(());
    }
    match wahl.gewaehlt.as_slice() {
        [] => Ok(None),
        [gegenstand @ Katalogreferenz::Aufgeloest {
            katalogart: Katalogart::Ausruestung,
            ..
        }] => Ok(Some(gegenstand)),
        _ => Err(()),
    }
}

impl Auswertung {
    pub(super) fn werte_besonderen_besitz_aus(&mut self, paket: &Regelpaket) {
        if let Some(ausruestung) = &mut self.held.ausruestung {
            ausruestung.besonderer_besitz.retain(|wert| {
                let BesondererBesitz::Gegenstand { katalog } = wert else {
                    return true;
                };
                !heldenreferenz_id(katalog).is_some_and(|id| besitzgegenstand(paket, id))
            });
        }
        let Some(basis) = besitzwahl_basis(&self.held, paket) else {
            return;
        };
        let (gruppe, quelle) = match besitzgruppe(&self.held, paket, basis) {
            Ok(angebot) => angebot,
            Err(quelle) => {
                self.meldung(
                    REGEL,
                    "BESONDERER_BESITZ_PROFILKONFLIKT",
                    Pruefschweregrad::Fehler,
                    PFAD,
                    "Mehrere aktive Professionsprofile ersetzen das Angebot für Besonderen Besitz.",
                    quelle.clone(),
                );
                return;
            }
        };
        let wahl = entscheidung(&self.held);
        let Some(stufe) = besitzstufe(&self.held) else {
            if !matches!(wahl, Ok(None)) {
                self.meldung(
                    REGEL,
                    "BESONDERER_BESITZ_VORTEIL_FEHLT",
                    Pruefschweregrad::Fehler,
                    PFAD,
                    "Für eine Besitzwahl benötigst du den Vorteil Besonderer Besitz.",
                    basis.quelle.clone(),
                );
            }
            return;
        };
        if gruppe.optionen.is_empty() {
            self.meldung(
                REGEL,
                "BESONDERER_BESITZ_ANGEBOT_FEHLT",
                Pruefschweregrad::Fehler,
                PFAD,
                "Das aktive Professionsprofil bietet keinen Besonderen Besitz an.",
                quelle.clone(),
            );
            return;
        }
        let gegenstand = wahl
            .ok()
            .flatten()
            .and_then(heldenreferenz_id)
            .filter(|id| {
                gruppe
                    .optionen
                    .iter()
                    .any(|r| regeldatenreferenz_id(r) == Some(*id))
            });
        let Some(id) = gegenstand.cloned() else {
            let code = if matches!(wahl, Ok(None)) {
                "BESONDERER_BESITZ_WAHL_FEHLT"
            } else {
                "BESONDERER_BESITZ_WAHL_UNGUELTIG"
            };
            self.meldung(
                REGEL,
                code,
                Pruefschweregrad::Fehler,
                PFAD,
                "Wähle genau einen Gegenstand aus dem Angebot für Besonderen Besitz.",
                quelle.clone(),
            );
            return;
        };
        if stufe > 1 {
            self.meldung(
                REGEL, STUFE_FREIGABE, Pruefschweregrad::FreigabeErforderlich, PFAD,
                &format!("Besonderer Besitz „{}“ auf Stufe {stufe} benötigt die Zustimmung des Spielleiters.",
                    paket.kataloge.ausruestung[&id].anzeig_name),
                besitzvorteil(paket).expect("geprüfte Vorteilsdefinition").quelle.clone(),
            );
            let ergebnis = self.held.pruefergebnisse.last().expect("Freigabeanlass");
            if !self
                .held
                .entscheidungen
                .iter()
                .any(|e| entscheidung_gilt(&self.held, e, ergebnis))
            {
                return;
            }
        }
        self.fuege_ausruestung_hinzu(&id, paket, true, 1);
    }
}
