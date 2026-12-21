//! Zugang zur Ritualkenntnis aus dem aktiven Lehrplan.
use super::*;
use std::collections::BTreeSet;

pub fn ritualunterricht<'a>(
    held: &Heldenentwurf,
    paket: &'a Regelpaket,
) -> Option<(&'a KatalogId, i32)> {
    let (id, leiteigenschaft) = akademie::ritual(held, paket).or_else(|| {
        let u = historische_ausbildung::profil(held, paket)?
            .1
            .konzil
            .as_ref()?
            .ritualunterricht
            .as_ref()?;
        Some((regeldatenreferenz_id(&u.kenntnis)?, u.leiteigenschaft))
    })?;
    let wert = held
        .eigenschaften
        .as_ref()?
        .get(&regel_eigenschaft(leiteigenschaft))?
        .endwert
        .wert();
    Some((id, (wert.floor() as i32).saturating_add(3)))
}
pub const KONZILSMERKMALE: [&str; 9] = [
    "unfaehigkeit-merkmal-daemonisch",
    "begabung-merkmal-daemonisch",
    "soziale-anpassungsfaehigkeit",
    "fettleibig",
    "gesucht",
    "goldgier",
    "hoehenangst",
    "platzangst",
    "unfaehigkeit-merkmal-elementar",
];

pub(super) fn frei(paket: &Regelpaket, id: &str) -> bool {
    MAGIERMERKMALE.contains(&id)
        || merkmale_regulaerer_lehre(paket).any(|m| m == id)
        || (paket.manifest.schema_version.wert() >= 48 && SCHMERZSCHULMERKMALE.contains(&id))
        || (paket.manifest.schema_version.wert() >= 44 && AUSBILDUNGSMERKMALE.contains(&id))
        || (paket.manifest.schema_version.wert() >= 43 && KONZILSMERKMALE.contains(&id))
}

pub fn konzilsmerkmal(held: &Heldenentwurf, paket: &Regelpaket, id: &str) -> Option<Sammlungsziel> {
    if !KONZILSMERKMALE.contains(&id) || paket.manifest.schema_version.wert() < 43 {
        return None;
    }
    let (schule, profil) = historische_ausbildung::profil(held, paket)?;
    profil.konzil.as_ref()?.ritualunterricht.as_ref()?;
    schule.operationen.iter().find_map(|op| match op {
        Paketoperation::ReferenzHinzufuegen {
            ziel: ziel @ (Sammlungsziel::EmpfohleneMerkmale | Sammlungsziel::UngeeigneteMerkmale),
            referenz,
        } if regeldatenreferenz_id(referenz).is_some_and(|k| k.as_str() == id) => Some(*ziel),
        _ => None,
    })
}

pub(super) fn freigabetext(wahl: &Merkmalswahl, allgemein: bool) -> Option<String> {
    let id = heldenreferenz_id(&wahl.katalog)?.as_str();
    if !allgemein && !KONZILSMERKMALE.contains(&id) {
        return None;
    }
    let wert = match &wahl.auspraegung {
        Merkmalsauspraegung::Stufe(n) => format!(" (Stufe {n})"),
        Merkmalsauspraegung::Integer(n) => format!(" ({n} Punkte)"),
        Merkmalsauspraegung::Spezialisierung(s) => format!(" ({s})"),
        Merkmalsauspraegung::Boolean(true) => String::new(),
        _ => return None,
    };
    let Katalogreferenz::Aufgeloest { anzeig_name, .. } = &wahl.katalog else {
        return None;
    };
    let ort = if id == "stubenhocker" {
        "bei dieser Herkunft oder Ausbildung"
    } else if allgemein {
        "in dieser Ausbildung"
    } else {
        "am Konzil"
    };
    Some(format!("„{anzeig_name}“{wert} gilt {ort} als ungeeignet. Die Ausnahme erfordert die Zustimmung der Spielleitung."))
}

pub(super) fn koerperwerte(held: &mut Heldenentwurf, paket: &Regelpaket) {
    if paket.manifest.schema_version.wert() < 43 {
        return;
    }
    let Some(definition) = held
        .nachteile
        .iter()
        .flatten()
        .filter(|w| {
            w.voraussetzungen_erfuellt
                && matches!(w.auspraegung, Merkmalsauspraegung::Boolean(true))
        })
        .filter_map(|w| heldenreferenz_id(&w.katalog))
        .find(|id| id.as_str() == "fettleibig")
        .and_then(|id| paket.kataloge.merkmal.get(id))
    else {
        return;
    };
    if let Some(au) = held
        .abgeleitete_werte
        .as_mut()
        .map(|werte| &mut werte.ausdauer)
    {
        let alt = au.endwert.wert();
        let neu = (alt / 2.0).round();
        au.modifikatoren.push(Wertbeitrag {
            wert: Fachzahl::neu(neu - alt).unwrap(),
            art: Wertbeitragsart::Regel,
            ursprung_id: UrsprungId::neu(definition.id.as_str()).unwrap(),
            quelle: definition.quelle.clone(),
        });
        au.endwert = Fachzahl::neu(neu).unwrap();
    }
    if let Some(a) = held.aussehen.as_mut() {
        a.gewicht_stein = a
            .gewicht_stein
            .as_ref()
            .and_then(|g| Fachzahl::neu(g.wert() * 1.5).ok());
    }
}

/// Eine Kategorie zählt auch bei mehreren zum Spruch passenden Aspekten nur einmal.
#[derive(Default)]
pub(super) struct Spruchmerkmale {
    begabung: BTreeSet<Zaubermerkmalart>,
    unfaehig: BTreeSet<Zaubermerkmalart>,
}
impl Spruchmerkmale {
    pub(super) fn neu(held: &Heldenentwurf, paket: &Regelpaket) -> Self {
        let mut auswahl = Self::default();
        if paket.manifest.schema_version.wert() < 43 {
            return auswahl;
        }
        for w in held
            .vorteile
            .iter()
            .chain(&held.nachteile)
            .flatten()
            .filter(|w| {
                w.voraussetzungen_erfuellt
                    && matches!(w.auspraegung, Merkmalsauspraegung::Boolean(true))
            })
        {
            let Some(m) =
                heldenreferenz_id(&w.katalog).and_then(|id| paket.kataloge.merkmal.get(id))
            else {
                continue;
            };
            for effekt in &m.wirkungen {
                if let Merkmalswirkung::Spruchmerkmal { merkmal } = effekt {
                    if m.art == Merkmalsart::Vorteil {
                        auswahl.begabung.insert(*merkmal);
                    } else {
                        auswahl.unfaehig.insert(*merkmal);
                    }
                }
            }
        }
        auswahl
    }

    pub(super) fn verschiebung(&self, merkmale: &[Zaubermerkmal]) -> i16 {
        let anzahl = |arten: &BTreeSet<Zaubermerkmalart>| {
            arten
                .iter()
                .filter(|a| merkmale.iter().any(|m| m.merkmal == **a))
                .count() as i16
        };
        anzahl(&self.unfaehig) - anzahl(&self.begabung)
    }

    pub(super) fn gesperrt(&self, spruch: &Zaubereintrag, rep: &KatalogId) -> bool {
        !self.unfaehig.is_empty()
            && merkmalskenntnisse::effektive_merkmale(spruch, Some(rep))
                .iter()
                .any(|m| self.unfaehig.contains(&m.merkmal))
    }
}

impl Auswertung {
    /// Der im Katalog hinterlegte Verbundpreis gilt nur mit dem tatsächlich
    /// enthaltenen Grundkreis. Die Lernrabatte folgen erst nach dieser Wahl.
    pub(super) fn kreis_einzelpreis(&self, paket: &Regelpaket, id: &KatalogId) -> Option<i32> {
        let (_, profil) = historische_ausbildung::profil(&self.held, paket)?;
        let w = profil.regulaere_lehre.as_ref()?.kreiswahl.as_ref()?;
        let u = &w.unterricht;
        (regeldatenreferenz_id(&u.sonderfertigkeit)? == id
            && !self
                .enthaltene_rituale
                .contains_key(regeldatenreferenz_id(&u.grundkreis)?))
        .then_some(w.einzelpreis_ap)
    }

    pub(super) fn entferne_genutzten_ritualrabatt(&mut self, paket: &Regelpaket) {
        let Some((_, profil)) = historische_ausbildung::profil(&self.held, paket) else {
            return;
        };
        let (sf, ritual) = if let Some(kreis) = profil
            .gemeinsame_lehre
            .as_ref()
            .and_then(|g| g.kreisunterricht.as_ref())
            .or_else(|| {
                Some(
                    &profil
                        .regulaere_lehre
                        .as_ref()?
                        .kreiswahl
                        .as_ref()?
                        .unterricht,
                )
            }) {
            (&kreis.sonderfertigkeit, &kreis.ritual)
        } else if let Some(r) = profil
            .schulordnung
            .as_ref()
            .map(|s| &s.ritualunterricht)
            .or_else(|| profil.regulaere_lehre.as_ref()?.ritualunterricht.as_ref())
            .or_else(|| profil.konzil.as_ref()?.ritualunterricht.as_ref())
        {
            (&r.sonderfertigkeit, &r.ritual)
        } else {
            return;
        };
        let (Some(sf), Some(ritual)) = (regeldatenreferenz_id(sf), regeldatenreferenz_id(ritual))
        else {
            return;
        };
        if self
            .held
            .sonderfertigkeiten
            .iter()
            .any(|s| s.erworben && heldenreferenz_id(&s.katalog) == Some(sf))
        {
            self.verbilligte_rituale.remove(ritual);
        }
    }

    pub(super) fn pruefe_spruchmerkmale(&mut self, paket: &Regelpaket) {
        let wahl = Spruchmerkmale::neu(&self.held, paket);
        if wahl.unfaehig.is_empty() && wahl.begabung.is_empty() {
            return;
        }
        if wahl.unfaehig.len() > 2 {
            self.fehler(
                MERKMAL_REGEL,
                "MERKMAL_UNFAEHIGKEIT_LIMIT",
                "/nachteile",
                "Höchstens zwei Merkmalsunfähigkeiten sind zulässig.",
            );
        }
        let mut fehler = vec![];
        for (id, z) in self
            .held
            .zauber
            .iter()
            .flatten()
            .filter(|(_, z)| z.aktiviert)
        {
            let Some(spruch) = paket.kataloge.zauber.get(id) else {
                continue;
            };
            let merkmale = merkmalskenntnisse::effektive_merkmale(
                spruch,
                heldenreferenz_id(&z.repraesentation),
            );
            let pfad = format!("/zauber/{}", id.as_str());
            if z.begabung_zauber && merkmale.iter().any(|m| wahl.begabung.contains(&m.merkmal)) {
                fehler.push((pfad,"BEGABUNG_ZAUBER_DOPPELT","Eine Merkmalsbegabung lässt sich nicht mit der Begabung für denselben Einzelzauber kombinieren."));
                continue;
            }
            if !merkmale.iter().any(|m| wahl.unfaehig.contains(&m.merkmal)) {
                continue;
            }
            if z.steigerungen
                .iter()
                .any(|s| s.grund != Steigerungsgrund::Aktivierung)
            {
                fehler.push((pfad,"UNFAEHIGKEIT_ZAUBER_STEIGERUNG","Mit dieser Unfähigkeit darf der Zauber vor Spielbeginn nicht gesteigert werden."));
            } else if magische_ausbildung::probengrenzen(
                paket,
                self.held.eigenschaften.as_ref(),
                id,
            )
            .is_some_and(|(min, _)| z.endwert > min)
            {
                fehler.push((pfad,"UNFAEHIGKEIT_ZAUBER_MAXIMUM","Bei einer Merkmalsunfähigkeit begrenzt die niedrigste Probeneigenschaft den Zauberwert."));
            }
        }
        for (pfad, code, text) in fehler {
            self.fehler(MERKMAL_REGEL, code, &pfad, text);
        }
    }
}
