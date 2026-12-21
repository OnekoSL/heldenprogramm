//! Paketbindungen und Lernerschwernisse bei mehrfacher Probeneigenschaft.
use super::*;
use Zauberprobeneigenschaft::{In, Kl, Mu};

pub(super) fn pruefe(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    wahl: &Merkmalswahl,
) -> Result<Option<i32>, String> {
    let id = heldenreferenz_id(&wahl.katalog).ok_or("Das Merkmal ist nicht aufgelöst.")?;
    match (id.as_str(), &wahl.auspraegung) {
        ("artefaktgebunden", _) => {
            return Err("Diese Bindung erfordert eine Vergabe durch ein Paket.".into())
        }
        ("unfrei", Merkmalsauspraegung::Boolean(true)) => (),
        (
            "animalische-magie" | "festgefuegtes-denken" | "zoegerlicher-zauberer",
            Merkmalsauspraegung::Integer(1..=5),
        ) => (),
        ("unfrei", _) => return Err("Dieser Nachteil muss aktiv gewählt sein.".into()),
        ("animalische-magie" | "festgefuegtes-denken" | "zoegerlicher-zauberer", _) => {
            return Err("Der Nachteil benötigt einen Punktwert zwischen 1 und 5.".into())
        }
        _ => return Ok(None),
    }
    let definition = paket
        .kataloge
        .merkmal
        .get(id)
        .ok_or("Die Definition des Nachteils fehlt.")?;
    let kontext = Auswertungskontext {
        held,
        gewaehlt: ausgewaehlte_ids(held),
        magiestatus: magiestatus(paket, held),
    };
    if !definition
        .voraussetzungen
        .iter()
        .all(|b| matches!(pruefe_bedingung(b, &kontext), Ok(true)))
    {
        let text = if id.as_str() == "unfrei" {
            "Der Sozialstatus oder die gewählte Ausbildung lässt diesen Nachteil nicht zu."
        } else {
            "Der Nachteil erfordert einen geeigneten Magiestatus und eine Ausbildung in Spruchzauberei."
        };
        return Err(text.into());
    }
    Ok(None)
}

fn doppelt(probe: &[Zauberprobeneigenschaft; 3], eigenschaft: Zauberprobeneigenschaft) -> bool {
    probe.iter().filter(|&&e| e == eigenschaft).count() >= 2
}

fn lernspalte(
    probe: &[Zauberprobeneigenschaft; 3],
    bisher: Steigerungsspalte,
    kl: bool,
    intuition: bool,
) -> Steigerungsspalte {
    if (kl && doppelt(probe, Kl)) || (intuition && doppelt(probe, In)) {
        sonderfertigkeiten::verschiebe_spalte(bisher, 1)
    } else {
        bisher
    }
}

pub(super) struct Lernspalten<'a> {
    spruchmerkmale: konzil::Spruchmerkmale,
    schule: Option<&'a Wandelschule>,
    lernerschwernis: Option<&'a Lernerschwernis>,
    ausbildung: Option<&'a HistorischeAusbildung>,
    kenntnisse: std::collections::BTreeSet<&'a Zaubermerkmal>,
    harmonisiert: std::collections::BTreeSet<&'a Zaubermerkmal>,
    version: u16,
    gildenmagisch: bool,
    mutprobe: bool,
    kl: bool,
    intuition: bool,
}

impl<'a> Lernspalten<'a> {
    pub(super) fn neu(held: &Heldenentwurf, paket: &'a Regelpaket) -> Self {
        let aktiv = |id: &str| {
            held.nachteile.iter().flatten().any(|w| {
                w.voraussetzungen_erfuellt
                    && matches!(w.auspraegung, Merkmalsauspraegung::Integer(1..=5))
                    && heldenreferenz_id(&w.katalog).is_some_and(|k| k.as_str() == id)
            })
        };
        let kl = aktiv("animalische-magie");
        let intuition = aktiv("festgefuegtes-denken");
        let ausbildung = historische_ausbildung::profil(held, paket).map(|(_, r)| r);
        Self {
            spruchmerkmale: konzil::Spruchmerkmale::neu(held, paket),
            schule: wandelschule::regel(held, paket),
            lernerschwernis: ausbildung
                .and_then(|r| r.regulaere_lehre.as_ref()?.lernerschwernis.as_ref()),
            ausbildung,
            kenntnisse: merkmalskenntnisse::aktive(held, paket),
            harmonisiert: magische_ausbildung::harmonisiert(held, paket),
            version: paket.manifest.schema_version.wert(),
            gildenmagisch: held.sonderfertigkeiten.iter().any(|s| {
                s.erworben
                    && s.einsetzbar
                    && heldenreferenz_id(&s.katalog)
                        .is_some_and(|id| id.as_str() == "repraesentation-gildenmagisch")
            }),
            mutprobe: paket.manifest.schema_version.wert() >= 63 && aktiv("zoegerlicher-zauberer"),
            kl,
            intuition,
        }
    }

    pub(super) fn gegenelement(&self, spruch: &Zaubereintrag) -> bool {
        self.kenntnisse.iter().any(|m| {
            !self.harmonisiert.contains(m)
                && merkmalskenntnisse::ist_gegenelement(m, &spruch.merkmale)
        })
    }

    fn aufschlag(&self, z: &Zauberzustand) -> Option<i16> {
        if z.eigene_repraesentation {
            return Some(0);
        }
        let paketformel = self.version >= 36 && z.startwert_aus_paketen.unwrap_or_default() > 0;
        if self.version < 35 || !(self.gildenmagisch || paketformel) {
            return None;
        }
        let rep = heldenreferenz_id(&z.repraesentation)?;
        if self.version >= 36 {
            fremdaufschlag(rep)
        } else {
            matches!(rep.as_str(), "druidisch" | "elfisch").then_some(2)
        }
    }

    pub(super) fn spalte(
        &self,
        z: &Zauberzustand,
        spruch: &Zaubereintrag,
    ) -> Option<Steigerungsspalte> {
        let zuschlag = self.schule.is_some_and(|w| {
            !wandelschule::enthaelt(&w.ausnahmen, &spruch.id)
                && spruch
                    .merkmale
                    .iter()
                    .any(|m| w.erschwerte_merkmale.contains(&m.merkmal))
        }) || historische_ausbildung::selbststudium(self.ausbildung, spruch)
            || self
                .ausbildung
                .and_then(|r| r.regulaere_lehre.as_ref()?.erschwerte_zauber.as_ref())
                .is_some_and(|liste| wandelschule::enthaelt(liste, &spruch.id))
            || self.lernerschwernis.is_some_and(|regel| {
                let merkmale = merkmalskenntnisse::effektive_merkmale(
                    spruch,
                    heldenreferenz_id(&z.repraesentation),
                );
                merkmale.iter().any(|m| regel.merkmale.contains(&m.merkmal))
                    && !merkmale
                        .iter()
                        .any(|m| regel.ausnahmen.contains(&m.merkmal))
            });
        self.mit_modifikator(z, spruch, i16::from(zuschlag))
    }

    pub(super) fn mit_modifikator(
        &self,
        z: &Zauberzustand,
        spruch: &Zaubereintrag,
        modifikator: i16,
    ) -> Option<Steigerungsspalte> {
        let probe = spruch.eigenschaftsprobe;
        if (self.kl || self.intuition || self.mutprobe) && probe.is_none() {
            return None;
        }
        let erschwert = probe.is_some_and(|p| {
            (self.kl && doppelt(&p, Kl))
                || (self.intuition && doppelt(&p, In))
                || (self.mutprobe && doppelt(&p, Mu))
        });
        let delta = if self.version >= 34 {
            merkmalskenntnisse::verschiebung(
                &self.kenntnisse,
                &self.harmonisiert,
                spruch,
                &z.repraesentation,
            )
        } else {
            0
        };
        let delta = delta
            + self
                .spruchmerkmale
                .verschiebung(merkmalskenntnisse::effektive_merkmale(
                    spruch,
                    heldenreferenz_id(&z.repraesentation),
                ));
        let Some(fremd) = self.aufschlag(z) else {
            return (!erschwert && delta == 0).then_some(z.effektive_steigerungsspalte);
        };
        let basis = professionszauber::grundspalte(z.komplexitaet);
        if self.version < 34 {
            return Some(if let Some(p) = probe.filter(|_| erschwert) {
                lernspalte(
                    &p,
                    sonderfertigkeiten::verschiebe_spalte(basis, -i16::from(z.hauszauber)),
                    self.kl,
                    self.intuition,
                )
            } else {
                z.effektive_steigerungsspalte
            });
        }
        // Erst nach allen Zuschlägen und Erleichterungen auf A+ bis H begrenzen.
        Some(sonderfertigkeiten::verschiebe_spalte(
            basis,
            modifikator + delta + fremd - i16::from(z.hauszauber) - i16::from(z.begabung_zauber)
                + i16::from(erschwert),
        ))
    }
}

impl Auswertung {
    pub(super) fn werte_merkmalbindungen_aus(&mut self, paket: &Regelpaket) {
        let mit_kenntnissen = paket.manifest.schema_version.wert() >= 34;
        if !mit_kenntnissen && !magiermerkmale_aktiv(paket) {
            return;
        }
        // Schema 32 bildet noch keine konkrete Gegenstandsbindung ab.
        // Auch eine zukünftige automatische Vergabe darf sie nicht erfinden.
        let bindung = self
            .held
            .nachteile
            .iter_mut()
            .flatten()
            .enumerate()
            .find(|(_, w)| {
                w.automatisch
                    && heldenreferenz_id(&w.katalog)
                        .is_some_and(|id| id.as_str() == "artefaktgebunden")
            });
        if let Some((index, w)) = bindung {
            w.voraussetzungen_erfuellt = false;
            w.gp_wert_effektiv = 0;
            let quelle = w.quelle.clone();
            self.blocker_mit_quelle(
                MERKMAL_REGEL,
                "ARTEFAKTBINDUNG_UNKLAR",
                &format!("/nachteile/{index}"),
                "Die automatische Vergabe erfordert einen Nachweis der konkreten Bindung.",
                quelle,
            );
        }
        let regeln = Lernspalten::neu(&self.held, paket);
        if !regeln.kl && !regeln.intuition && !mit_kenntnissen {
            return;
        }
        let mut unklar = Vec::new();
        for (id, z) in self
            .held
            .zauber
            .iter_mut()
            .flatten()
            .filter(|(_, z)| z.aktiviert)
        {
            match paket
                .kataloge
                .zauber
                .get(id)
                .and_then(|spruch| regeln.spalte(z, spruch))
            {
                Some(spalte) => z.effektive_steigerungsspalte = spalte,
                None => unklar.push(id.clone()),
            }
        }
        for id in unklar {
            self.blocker_mit_quelle(MERKMAL_REGEL,"ZAUBER_LERNERSCHWERNIS_UNKLAR",
                &format!("/zauber/{}",id.as_str()),
                "Für die Lernerschwernis fehlen eine eindeutige Probe oder die Regeln der fremden Repräsentation.",
                quelle_fuer(MERKMAL_REGEL));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Steigerungsspalte::{APlus, A, B, C, D, H};
    use Zauberprobeneigenschaft::Mu;
    #[test]
    fn eine_erschwernis_nur_bei_passender_doppelung() {
        assert_eq!(lernspalte(&[Kl, In, Mu], C, true, true), C);
        assert_eq!(lernspalte(&[In, Kl, Kl], C, true, false), D);
        assert_eq!(lernspalte(&[Kl, In, Kl], C, false, true), C);
        assert_eq!(lernspalte(&[In, Kl, In], C, true, false), C);
        assert_eq!(lernspalte(&[In, In, Mu], C, false, true), D);
        assert_eq!(lernspalte(&[In, In, Mu], C, true, true), D);
    }
    #[test]
    fn hauszauberrabatt_grundspalte_und_grenzen() {
        assert_eq!(lernspalte(&[Kl, Kl, Mu], APlus, true, false), A);
        assert_eq!(lernspalte(&[Kl, Kl, Mu], B, true, true), C);
        assert_eq!(lernspalte(&[Kl, Kl, Mu], H, true, true), H);
        assert_eq!(lernspalte(&[Kl, Kl, Mu], B, false, false), B);
    }
}
