use super::*;
use crate::sprachschriftwahl::{auswahl, gruppe, muttersprache};
use std::collections::BTreeSet;

type Wahlproblem = (&'static str, &'static str);

struct Pflichtwahl {
    gruppe: Wahlgruppe,
    titel: String,
    offen: Option<Wahlproblem>,
}

fn aufgeloeste_id<'a>(
    referenz: &'a Katalogreferenz,
    art: Katalogart,
    index: &BTreeMap<KatalogId, Katalogindexeintrag>,
) -> Option<&'a KatalogId> {
    match referenz {
        Katalogreferenz::Aufgeloest {
            katalogart,
            id,
            anzeig_name,
            katalogversion,
            quelle,
        } if *katalogart == art
            && index.get(id).is_some_and(|eintrag| {
                &eintrag.anzeig_name == anzeig_name
                    && &eintrag.katalogversion == katalogversion
                    && &eintrag.quelle == quelle
            }) =>
        {
            Some(id)
        }
        _ => None,
    }
}

fn basiswahl<'a>(
    held: &'a Heldenentwurf,
    paket: &'a Regelpaket,
) -> Option<(
    &'a Katalogreferenz,
    &'a KatalogId,
    &'a RegionaleSprachSchriftwahl,
)> {
    let referenz = held.auswahlen.as_ref()?.profession.as_ref()?;
    let id = aufgeloeste_id(
        referenz,
        Katalogart::Profession,
        &paket.referenzindex.profession,
    )?;
    paket
        .kataloge
        .profession
        .get(id)?
        .operationen
        .iter()
        .find_map(|op| match op {
            Paketoperation::RegionaleSprachSchriftwahl { definition }
                if regionale_sprachschriftwahl_gueltig(paket, id, definition) =>
            {
                Some((referenz, id, definition.as_ref()))
            }
            _ => None,
        })
}

fn profilzusatz<'a>(
    held: &'a Heldenentwurf,
    paket: &'a Regelpaket,
    basis: &KatalogId,
) -> Option<(&'a Katalogreferenz, &'a RegionalerSprachSchriftzusatz)> {
    let mut profile =
        held.auswahlen
            .as_ref()?
            .professionsvarianten
            .iter()
            .filter_map(|r| {
                let id = aufgeloeste_id(
                    r,
                    Katalogart::Professionsvariante,
                    &paket.referenzindex.professionsvariante,
                )?;
                let variante = paket.kataloge.professionsvariante.get(id)?;
                (variante.paketrolle == Paketrolle::Pflichtprofil
            && matches!(&variante.basisreferenz, Some(RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Profession, id: eltern,
            }) if eltern == basis)).then_some((r, id, variante))
            });
    let (referenz, id, variante) = profile.next()?;
    if profile.any(|(_, weiteres_id, _)| weiteres_id != id) {
        return None;
    }
    variante.operationen.iter().find_map(|op| match op {
        Paketoperation::RegionalerSprachSchriftzusatz { definition }
            if regionaler_sprachschriftzusatz_basis(paket, id, definition) == Some(basis) =>
        {
            Some((referenz, definition.as_ref()))
        }
        _ => None,
    })
}

impl Pflichtwahl {
    fn gewaehlt(
        &self,
        held: &Heldenentwurf,
        ursprung: &Katalogreferenz,
    ) -> Result<Vec<KatalogId>, Wahlproblem> {
        if let Some(grund) = self.offen {
            return Err(grund);
        }
        auswahl(held, ursprung, &self.gruppe)
            .map_err(|code| (code, "Wähle genau eine belegte Option."))
    }

    fn ergaenze_schriftbonus(&mut self, basis: i16, bonus: i16) {
        let gesamt = i32::from(basis) + i32::from(bonus);
        self.gruppe.wert_je_wahl = Wertausdruck::Ganzzahl { wert: gesamt };
        self.titel =
            format!("Schrift der Muttersprache +{gesamt} (+{basis} Basis, +{bonus} Profil)");
        if let Some((_, text)) = self.offen {
            self.titel.push_str(" – ");
            self.titel.push_str(text);
        }
    }
}

fn zweite_fremdsprachen(
    paket: &Regelpaket,
    mutter: &KatalogId,
    basiswahl: Result<Vec<KatalogId>, Wahlproblem>,
) -> Result<BTreeSet<KatalogId>, Wahlproblem> {
    let erste = basiswahl.map_err(|_| {
        (
            "REGIONALER_SPRACHZUSATZ_BASISWAHL_FEHLT",
            "Wähle zuerst eine gültige regional übliche Fremdsprache.",
        )
    })?;
    Ok(paket
        .kataloge
        .fertigkeit
        .iter()
        .filter_map(|(id, eintrag)| {
            (id != mutter
                && !erste.contains(id)
                && paket.referenzindex.fertigkeit.contains_key(id)
                && matches!(
                    eintrag,
                    Fertigkeitseintrag::Talent {
                        gruppe: Talentgruppe::Sprache,
                        ..
                    }
                ))
            .then_some(id.clone())
        })
        .collect())
}

fn regionalsprache(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    d: &RegionaleSprachSchriftwahl,
    mutter: &KatalogId,
) -> Result<BTreeSet<KatalogId>, Wahlproblem> {
    let offen = (
        "REGIONALE_SPRACHWAHL_REGION_OFFEN",
        "Für diese Kultur und Heimatregion ist keine regionale Fremdsprache belegt.",
    );
    let auswahlen = held.auswahlen.as_ref().ok_or(offen)?;
    let kultur = auswahlen
        .kultur
        .as_ref()
        .and_then(heldenreferenz_id)
        .ok_or(offen)?;
    let anwendbar = |region: &RegionaleSprachbindung| {
        &region.kultur == kultur
            && !auswahlen
                .kulturvarianten
                .iter()
                .filter_map(heldenreferenz_id)
                .any(|id| region.ausgeschlossene_kulturvarianten.contains(id))
    };
    if !d.regionen.values().any(anwendbar) {
        return Err(offen);
    }
    // Die Kultur wird vor der Profession neu gewertet. Damit gelten beim
    // Rücksprung die aktuelle Auswahl und ihre Kulturkunde.
    let vorher =
        voraussetzungen::zustand_vor_profession_geprueft(held, paket).map_err(|_| offen)?;
    let mut regionen = d.regionen.iter().filter(|(id, region)| {
        anwendbar(region)
            && vorher.sonderfertigkeiten.iter().any(|sf| {
                sf.herkunft == Sonderfertigkeitsherkunft::Kultur
                    && sf.erworben
                    && matches!(&sf.katalog, Katalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Sonderfertigkeit,
                    id: sf_id,
                    ..
                } if sf_id == *id)
            })
    });
    let (_, region) = regionen.next().ok_or(offen)?;
    if regionen.next().is_some() {
        return Err((
            "REGIONALE_SPRACHWAHL_REGION_MEHRDEUTIG",
            "Mehrere belegte Heimatregionen sind aktiv. Die Fremdsprachenwahl bleibt offen.",
        ));
    }
    let sprachen: BTreeSet<_> = region
        .sprachen
        .iter()
        .filter(|id| *id != mutter)
        .cloned()
        .collect();
    if sprachen.is_empty() {
        return Err(offen);
    }
    Ok(sprachen)
}

fn mutterschriften(
    d: &RegionaleSprachSchriftwahl,
    mutter: &KatalogId,
) -> Result<BTreeSet<KatalogId>, Wahlproblem> {
    match d.schriftbindungen.get(mutter) {
        Some(b) if b.status == Schriftbindungsstatus::Belegt => Ok(b.schriften.clone()),
        Some(b) if b.status == Schriftbindungsstatus::Schriftlos => Err((
            "SPRACHSCHRIFTWAHL_MUTTERSPRACHE_SCHRIFTLOS",
            "Die Muttersprache ist schriftlos. Eine Ersatzschrift ist hier nicht belegt.",
        )),
        _ => Err((
            "SPRACHSCHRIFTWAHL_SCHRIFTBINDUNG_UNGEKLAERT",
            "Für die Muttersprache ist keine Schrift belegt.",
        )),
    }
}

fn pflichtwahl(
    definition: &Schriftwahlbonus,
    name: &str,
    optionen: Result<BTreeSet<KatalogId>, Wahlproblem>,
) -> Pflichtwahl {
    let titel = format!("{name} +{}", definition.bonus);
    let (optionen, offen, titel) = match optionen {
        Ok(optionen) => (optionen, None, titel),
        Err(grund) => (
            BTreeSet::new(),
            Some(grund),
            format!("{titel} – {}", grund.1),
        ),
    };
    Pflichtwahl {
        gruppe: gruppe(&definition.id, 1, definition.bonus, optionen),
        titel,
        offen,
    }
}

fn pflichtwahlen<'a>(
    held: &'a Heldenentwurf,
    paket: &'a Regelpaket,
) -> Vec<(&'a Katalogreferenz, Pflichtwahl)> {
    let Some((ursprung, basis, d)) = basiswahl(held, paket) else {
        return Vec::new();
    };
    let mutter = muttersprache(held, paket).map_err(|code| {
        (
            code,
            "Die Kultur legt keine eindeutige aufgelöste Muttersprache fest.",
        )
    });
    let fremdsprache = pflichtwahl(
        &d.fremdsprache,
        "Regional übliche Fremdsprache",
        mutter.and_then(|m| regionalsprache(held, paket, d, m)),
    );
    let mut schrift = pflichtwahl(
        &d.mutterschrift,
        "Schrift der Muttersprache",
        mutter.and_then(|m| mutterschriften(d, m)),
    );
    let zweite = profilzusatz(held, paket, basis).map(|(profil, zusatz)| {
        let zweite = pflichtwahl(
            &zusatz.fremdsprache,
            "Zweite Fremdsprache",
            mutter.and_then(|m| {
                zweite_fremdsprachen(paket, m, fremdsprache.gewaehlt(held, ursprung))
            }),
        );
        schrift.ergaenze_schriftbonus(d.mutterschrift.bonus, zusatz.mutterschrift_bonus);
        (profil, zweite)
    });
    let mut wahlen = Vec::with_capacity(3);
    wahlen.push((ursprung, fremdsprache));
    wahlen.push((ursprung, schrift));
    wahlen.extend(zweite);
    wahlen
}

pub(super) fn angebote(held: &Heldenentwurf, paket: &Regelpaket) -> Vec<Paketwahlangebot> {
    pflichtwahlen(held, paket)
        .into_iter()
        .map(|(ursprung, wahl)| Paketwahlangebot {
            ursprung: ursprung.clone(),
            gruppe: wahl.gruppe,
            titel: Some(wahl.titel),
        })
        .collect()
}

impl Auswertung {
    pub(super) fn werte_regionale_sprachschriftwahlen_aus(&mut self, paket: &Regelpaket) {
        let eingabe = self.held.clone();
        for (ursprung, wahl) in pflichtwahlen(&eingabe, paket) {
            let wert = match wahl.gruppe.wert_je_wahl {
                Wertausdruck::Ganzzahl { wert } => wert,
                _ => unreachable!(),
            };
            match wahl.gewaehlt(&eingabe, ursprung) {
                Ok(ids) => {
                    for id in ids {
                        self.fuege_fertigkeitswert_hinzu(&id, wert, false, paket);
                        self.regionaler_sprachschriftbonus.insert(id);
                    }
                }
                Err((code, detail)) => self.fehler(
                    PROFESSION_REGEL,
                    code,
                    "/auswahlen/profession",
                    &format!("{}: {detail}", wahl.gruppe.id.as_str()),
                ),
            }
        }
    }

    pub(super) fn pruefe_regionale_sprachschriftmaxima(&mut self, paket: &Regelpaket) {
        for id in std::mem::take(&mut self.regionaler_sprachschriftbonus) {
            self.pruefe_sprachschriftmaximum(paket, &id);
        }
    }
}
