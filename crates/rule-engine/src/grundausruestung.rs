use super::*;

fn basis<'a>(held: &Heldenentwurf, paket: &'a Regelpaket) -> Option<&'a Professionseintrag> {
    let Katalogreferenz::Aufgeloest {
        katalogart: Katalogart::Profession,
        id,
        ..
    } = held.auswahlen.as_ref()?.profession.as_ref()?
    else {
        return None;
    };
    paket.kataloge.profession.get(id)
}

fn definition(profession: &Professionseintrag) -> Option<&Grundausruestung> {
    profession.operationen.iter().find_map(|operation| {
        if let Paketoperation::Grundausruestung { definition } = operation {
            Some(definition)
        } else {
            None
        }
    })
}

fn einzelwahl<'a>(
    held: &'a Heldenentwurf,
    profession: &KatalogId,
    gruppe: &KatalogId,
    zielart: Katalogart,
) -> Result<Option<&'a KatalogId>, ()> {
    let mut wahlen = held
        .auswahlen
        .iter()
        .flat_map(|a| &a.paketwahlen)
        .filter(|w| {
            &w.wahlgruppen_id == gruppe
                && matches!(
                    &w.ursprung,
                    Katalogreferenz::Aufgeloest { katalogart: Katalogart::Profession, id, .. }
                        if id == profession
                )
        });
    let Some(wahl) = wahlen.next() else {
        return Ok(None);
    };
    if wahl.punkteverteilung.is_some() || wahlen.next().is_some() {
        return Err(());
    }
    match wahl.gewaehlt.as_slice() {
        [] => Ok(None),
        [Katalogreferenz::Aufgeloest { katalogart, id, .. }] if *katalogart == zielart => {
            Ok(Some(id))
        }
        _ => Err(()),
    }
}

fn optionen<'a>(
    held: &Heldenentwurf,
    profession: &KatalogId,
    wahl: &'a Grundausruestungswahl,
) -> impl Iterator<Item = &'a RegeldatenKatalogreferenz> {
    let talent = wahl
        .talentwahl
        .as_ref()
        .and_then(|gruppe| {
            einzelwahl(held, profession, gruppe, Katalogart::Fertigkeit)
                .ok()
                .flatten()
        })
        .cloned();
    wahl.optionen
        .iter()
        .filter(move |option| {
            wahl.talentwahl.is_none() || (talent.is_some() && option.kampftalent == talent)
        })
        .map(|option| &option.gegenstand)
}

pub(super) fn angebote(held: &Heldenentwurf, paket: &Regelpaket) -> Vec<Paketwahlangebot> {
    let Some(profession) = basis(held, paket) else {
        return Vec::new();
    };
    let Some(definition) = definition(profession) else {
        return Vec::new();
    };
    let ursprung = heldenreferenz_aus_index(paket, Katalogart::Profession, &profession.id);
    let Some(ursprung) = ursprung else {
        return Vec::new();
    };
    definition
        .wahlen
        .iter()
        .map(|wahl| {
            let optionen = optionen(held, &profession.id, wahl)
                .cloned()
                .collect::<Vec<_>>();
            let titel = if optionen.is_empty() {
                format!("{} – zuerst das zugehörige Kampftalent wählen", wahl.titel)
            } else {
                wahl.titel.clone()
            };
            Paketwahlangebot {
                ursprung: ursprung.clone(),
                titel: Some(titel),
                gruppe: Wahlgruppe {
                    id: wahl.id.clone(),
                    minimum: u16::from(!wahl.optional),
                    maximum: 1,
                    verschieden: true,
                    ausschluss_wahlgruppen: Default::default(),
                    ausgeschlossene_optionen: Default::default(),
                    optionen,
                    wert_je_wahl: Wertausdruck::Ganzzahl { wert: 0 },
                    punktebudget: None,
                    maximum_pro_option: None,
                    ziel_muss_aktiv_sein: false,
                },
            }
        })
        .collect()
}

impl Auswertung {
    pub(super) fn werte_grundausruestung_aus(&mut self, paket: &Regelpaket) {
        let Some(profession) = basis(&self.held, paket) else {
            return;
        };
        let Some(definition) = definition(profession) else {
            return;
        };
        let kleidung = historische_ausbildung::reisekleidung(&self.held, paket);
        for position in &definition.gegenstaende {
            let aktiv = position
                .voraussetzungen
                .iter()
                .try_fold(true, |aktiv, bedingung| {
                    if aktiv {
                        pruefe_bedingung(bedingung, &self.kontext(paket))
                    } else {
                        Ok(false)
                    }
                });
            match aktiv {
                Ok(true) => {
                    let gegenstand = match kleidung {
                        Some((allgemein, konkret)) if allgemein == &position.gegenstand => konkret,
                        _ => &position.gegenstand,
                    };
                    if let Some(id) = regeldatenreferenz_id(gegenstand) {
                        self.fuege_ausruestung_hinzu(id, paket, false, position.anzahl);
                    }
                }
                Ok(false) => {}
                Err(fehler) => self.ausdrucksfehler(PROFESSION_REGEL, "/ausruestung", fehler),
            }
        }
        for wahl in &definition.wahlen {
            let gewaehlt = einzelwahl(
                &self.held,
                &profession.id,
                &wahl.id,
                Katalogart::Ausruestung,
            );
            if wahl.optional && matches!(gewaehlt, Ok(None)) {
                continue;
            }
            if let Ok(Some(id)) = gewaehlt {
                if optionen(&self.held, &profession.id, wahl)
                    .any(|option| regeldatenreferenz_id(option) == Some(id))
                {
                    let id = id.clone();
                    self.fuege_ausruestung_hinzu(&id, paket, false, 1);
                    continue;
                }
            }
            let (code, text) = if matches!(gewaehlt, Ok(None)) {
                (
                    "GRUNDAUSRUESTUNG_WAHL_FEHLT",
                    "Wähle einen der angebotenen Gegenstände.",
                )
            } else {
                (
                    "GRUNDAUSRUESTUNG_WAHL_UNGUELTIG",
                    "Die gespeicherte Wahl passt nicht zum aktuellen Angebot.",
                )
            };
            self.meldung(
                PROFESSION_REGEL,
                code,
                Pruefschweregrad::Fehler,
                "/auswahlen/paketwahlen",
                &format!("{}: {text}", wahl.titel),
                definition.quelle.clone(),
            );
        }
    }
}
