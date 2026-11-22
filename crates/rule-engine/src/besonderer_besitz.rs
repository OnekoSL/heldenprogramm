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
    let [ReferenzOderWahlgruppe::Wahl { gruppe }] = basis.besonderer_besitz.as_slice() else {
        return None;
    };
    let mut gruppe = gruppe.clone();
    let mut gesehen: BTreeSet<KatalogId> = gruppe
        .optionen
        .iter()
        .filter_map(regeldatenreferenz_id)
        .cloned()
        .collect();
    for referenz in &held.auswahlen.as_ref()?.professionsvarianten {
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
        for option in &variante.besonderer_besitz {
            if let ReferenzOderWahlgruppe::Referenz { referenz } = option {
                if regeldatenreferenz_id(referenz).is_some_and(|id| gesehen.insert(id.clone())) {
                    gruppe.optionen.push(referenz.clone());
                }
            }
        }
    }
    Some(Paketwahlangebot {
        ursprung: heldenreferenz_aus_index(paket, Katalogart::Profession, &basis.id)?,
        gruppe,
        titel: None,
    })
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
        let wahl = entscheidung(&self.held);
        let Some(angebot) = besitzwahl_angebot(&self.held, paket) else {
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
        let gegenstand = wahl
            .ok()
            .flatten()
            .and_then(heldenreferenz_id)
            .filter(|id| {
                angebot
                    .gruppe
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
                basis.quelle.clone(),
            );
            return;
        };
        let stufe = besitzstufe(&self.held).expect("Angebot setzt den Vorteil voraus");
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
