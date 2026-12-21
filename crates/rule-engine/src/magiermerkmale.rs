use super::*;

/// Die Punktmerkmale der alten Pakete enthalten noch ausstehende Wirkungen.
pub fn magiermerkmale_aktiv(paket: &Regelpaket) -> bool {
    paket.manifest.schema_version.wert() >= 32
        && paket
            .kataloge
            .merkmal
            .get(&KatalogId::neu("astralmacht").unwrap())
            .is_some_and(|m| {
                m.auspraegung == Merkmalsdefinitionauspraegung::Punkte
                    && !m
                        .wirkungen
                        .iter()
                        .any(|w| matches!(w, Merkmalswirkung::Ausstehend { .. }))
            })
}

pub(super) fn status_belegt(paket: &Regelpaket, m: &Merkmalswahl) -> bool {
    m.automatisch
        || !heldenreferenz_id(&m.katalog)
            .filter(|id| matches!(id.as_str(), "halbzauberer" | "vollzauberer"))
            .and_then(|id| paket.kataloge.merkmal.get(id))
            .is_some_and(|definition| {
                weihe::paketmerkmal_ist_nicht_frei_waehlbar(paket, definition)
            })
}

pub const MAGIERMERKMALE: [&str; 13] = [
    "astralmacht",
    "hohe-magieresistenz",
    "niedrige-magieresistenz",
    "gutes-gedaechtnis",
    "thesisgebunden",
    "unfrei",
    "artefaktgebunden",
    "animalische-magie",
    "festgefuegtes-denken",
    "verbindungen",
    "feste-gewohnheit",
    "prinzipientreue",
    "sucht",
];

impl Auswertung {
    pub(super) fn werte_magierbasis_aus(&mut self, paket: &Regelpaket) {
        if !magiermerkmale_aktiv(paket) {
            return;
        }
        let Some(werte) = self.held.abgeleitete_werte.as_mut() else {
            return;
        };
        for m in self
            .held
            .vorteile
            .iter()
            .chain(&self.held.nachteile)
            .flatten()
        {
            if m.automatisch || !m.voraussetzungen_erfuellt {
                continue;
            }
            let Merkmalsauspraegung::Integer(punkte) = m.auspraegung else {
                continue;
            };
            let Some(id) = heldenreferenz_id(&m.katalog) else {
                continue;
            };
            let (ziel, delta) = match id.as_str() {
                "astralmacht" => (werte.astralenergie.as_mut(), punkte),
                "hohe-magieresistenz" => (Some(&mut werte.magieresistenz), punkte),
                "niedrige-magieresistenz" => (Some(&mut werte.magieresistenz), -punkte),
                _ => continue,
            };
            if let Some(ziel) = ziel {
                // Kein Zukauf. Die Werte werden bei jedem Durchlauf frisch ermittelt.
                ziel.basiswert =
                    Fachzahl::neu(ziel.basiswert.wert() + f64::from(delta)).expect("endlich");
                ziel.endwert =
                    Fachzahl::neu(ziel.endwert.wert() + f64::from(delta)).expect("endlich");
            }
        }
    }

    pub(super) fn pruefe_magiermerkmal(
        &self,
        held: &Heldenentwurf,
        paket: &Regelpaket,
        wahl: &Merkmalswahl,
        definition: &Merkmalseintrag,
        vorteil: bool,
    ) -> Result<Option<i32>, String> {
        let id = &definition.id;
        // Bei allgemeinen Vorteilen wie Tierfreund steuern Schule und Kultur
        // das Angebot. Eine fehlende Empfehlung verbietet den Vorteil nicht.
        if (KONZILSMERKMALE.contains(&id.as_str())
            || AUSBILDUNGSMERKMALE.contains(&id.as_str())
            || akademie::SCHULGEBUNDENE_MERKMALE.contains(&id.as_str())
            || matches!(id.as_str(), "meeresangst" | "hitzeresistenz")
            || akademie::WAHLEN_MIT_SINNEN.contains(&id.as_str())
            || akademie::WEITERE_SCHULMERKMALE.contains(&id.as_str())
            || akademie::GLUECKSVORTEILE.contains(&id.as_str())
            || id.as_str() == akademie::TOLLPATSCH
            || akademie::EMPFOHLENE_UNFAEHIGKEITEN.contains(&id.as_str())
            || (paket.manifest.schema_version.wert() >= 69
                && id.as_str() == "unfaehigkeit-gesellschaftliche-talente")
            || SCHMERZSCHULMERKMALE.contains(&id.as_str()))
            && ausbildungsmerkmal(held, paket, id.as_str()).is_none()
        {
            return Err("Diese freie Wahl ist im aktuellen Ausbildungsprofil nicht hinterlegt. Bitte die Wahl zurücknehmen.".into());
        }
        let alle = || held.vorteile.iter().chain(&held.nachteile).flatten();
        if (definition.art == Merkmalsart::Vorteil) != vorteil
            || !matches!(
                &wahl.katalog,
                Katalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Merkmal,
                    ..
                }
            )
        {
            return Err("Diese Wahl steht in der falschen Merkmalsliste.".into());
        }
        if alle()
            .filter(|m| heldenreferenz_id(&m.katalog) == Some(id))
            .count()
            != 1
        {
            return Err("Bitte dieses Merkmal nur einmal angeben. Mehrere Angaben gehören in dieselbe Wahl.".into());
        }
        if alle()
            .filter_map(|m| heldenreferenz_id(&m.katalog))
            .any(|anderes| {
                definition.unvereinbar_mit.contains(anderes)
                    || paket
                        .kataloge
                        .merkmal
                        .get(anderes)
                        .is_some_and(|gegner| gegner.unvereinbar_mit.contains(id))
            })
        {
            return Err("Dieses Merkmal ist mit einer anderen Wahl unvereinbar.".into());
        }
        match (&definition.auspraegung, &wahl.auspraegung) {
            (Merkmalsdefinitionauspraegung::Binaer, Merkmalsauspraegung::Boolean(true)) => (),
            (Merkmalsdefinitionauspraegung::Punkte, Merkmalsauspraegung::Integer(n)) if *n > 0 => {}
            (Merkmalsdefinitionauspraegung::Stufen, Merkmalsauspraegung::Stufe(n))
                if (1..=3).contains(n) => {}
            (
                Merkmalsdefinitionauspraegung::Spezialisiert,
                Merkmalsauspraegung::Spezialisierung(s),
            ) if !s.trim().is_empty() => (),
            _ => return Err("Die Eingabe passt nicht zum gewählten Merkmal.".into()),
        }
        if let Some(minimum) = definition.vereinbarte_gp() {
            return merkmalsdetails::vereinbarter_preis(wahl, minimum).map(Some);
        }
        match id.as_str() {
            "gesucht" | "verbindungen" | "prinzipientreue" | "sucht" | "feste-gewohnheit" => {
                merkmalsdetails::pruefe(held, paket, wahl)
            }
            "thesisgebunden" | "gutes-gedaechtnis" => gedaechtnis::pruefe(held, paket, wahl),
            "artefaktgebunden"
            | "unfrei"
            | "animalische-magie"
            | "festgefuegtes-denken"
            | "zoegerlicher-zauberer" => merkmalbindungen::pruefe(held, paket, wahl),
            "niedrige-magieresistenz" => {
                let Merkmalsauspraegung::Integer(abzug) = wahl.auspraegung else {
                    unreachable!()
                };
                let eig = |e| {
                    self.eigenschaftswert(e)
                        .ok_or("Bitte zuerst die Eigenschaften für die Magieresistenz festlegen.")
                };
                let mr = magieresistenz_basis(
                    eig(Eigenschaft::Mut)?,
                    eig(Eigenschaft::Klugheit)?,
                    eig(Eigenschaft::Konstitution)?,
                ) + f64::from(
                    *self
                        .grundwert_modifikatoren
                        .get("magieresistenz")
                        .unwrap_or(&0),
                );
                if mr < f64::from(abzug) {
                    return Err("Der Abzug würde die Magieresistenz unter null senken.".into());
                }
                Ok(None)
            }
            "herausragender-sinn" => {
                let sinn = merkmalsdetails::parameter(wahl)?;
                if !merkmalsoptionen(id.as_str()).contains(&sinn) {
                    return Err("Bitte genau einen angebotenen Sinn auswählen.".into());
                }
                if alle().any(|m| {
                    heldenreferenz_id(&m.katalog)
                        .is_some_and(|id| id.as_str() == "eingeschraenkter-sinn")
                        && merkmalsdetails::parameter(m)
                            .is_ok_and(|s| s.to_lowercase() == sinn.to_lowercase())
                }) {
                    return Err(
                        "Derselbe Sinn kann nicht zugleich eingeschränkt und herausragend sein."
                            .into(),
                    );
                }
                Ok(None)
            }
            "meisterhandwerk" => akademie::pruefe_meisterhandwerk(held, paket, wahl).map(|()| None),
            name if AUSBILDUNGSMERKMALE.contains(&name) => akademie::pruefe(held, wahl, name),
            _ => Ok(None),
        }
    }
}

pub(super) fn magieresistenz_basis(mu: f64, kl: f64, ko: f64) -> f64 {
    echt_runden((mu + kl + ko) / 5.0)
}
