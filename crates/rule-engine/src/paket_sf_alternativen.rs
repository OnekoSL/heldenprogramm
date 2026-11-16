use super::*;

#[derive(Clone)]
pub struct Paketsonderfertigkeitsalternative {
    pub instanz_id: InstanzId,
    pub herkunft: Sonderfertigkeitsherkunft,
    pub beschreibung: String,
    pub vergabe: Sonderfertigkeitsvergabeart,
    pub optionen: Vec<Sonderfertigkeitsalternative>,
    pub quelle: Quellenreferenz,
    pub aktuelle_wahl: Option<KatalogId>,
    pub erworben: bool,
}

pub fn paketsonderfertigkeitsalternativen(
    held: &Heldenentwurf,
    paket: &Regelpaket,
) -> Result<Vec<Paketsonderfertigkeitsalternative>, Regelenginefehler> {
    Ok(werte_geprueftes_paket_aus(held, paket, false)?
        .paket_sf_alternativen
        .into_values()
        .collect())
}

/// Ein Wechsel betrifft genau einen belegten Quellplatz. Bereits bezahlte
/// Entscheidungen werden niemals als Wahl eines anderen Angebots umgedeutet.
pub fn waehle_paketsonderfertigkeitsalternative(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    instanz: &InstanzId,
    wahl: Option<&KatalogId>,
) -> Result<(), String> {
    let angebot = paketsonderfertigkeitsalternativen(held, paket)
        .map_err(|e| e.to_string())?
        .into_iter()
        .find(|a| &a.instanz_id == instanz)
        .ok_or("Die SF-Alternative gehört nicht zur aktuellen Paketquelle.")?;
    let option = wahl
        .map(|id| {
            angebot
                .optionen
                .iter()
                .find(|o| &o.id == id)
                .ok_or("Die Sonderfertigkeit gehört nicht zur angebotenen Alternative.")
        })
        .transpose()?;
    if angebot.aktuelle_wahl.as_ref() == wahl {
        return Ok(());
    }
    if held.sonderfertigkeiten.iter().any(|s| {
        &s.instanz_id == instanz && s.erworben && s.zahlungswaehrung != Zahlungswaehrung::Enthalten
    }) {
        return Err("Ein erworbenes Paketangebot bleibt erhalten und kann nicht in eine andere Sonderfertigkeit umgewählt werden.".into());
    }
    held.sonderfertigkeiten.retain(|s| &s.instanz_id != instanz);
    if let Some(option) = option {
        let parent = regeldatenreferenz_id(&option.sonderfertigkeit)
            .ok_or("Die SF-Alternative ist nicht aufgelöst.")?;
        let katalog = heldenreferenz_aus_index(paket, Katalogart::Sonderfertigkeit, parent)
            .ok_or("Die Sonderfertigkeit fehlt im Regelpaket.")?;
        let automatisch = angebot.vergabe == Sonderfertigkeitsvergabeart::Automatisch;
        held.sonderfertigkeiten.push(Sonderfertigkeitszustand {
            freie_auspraegung: None,
            katalog,
            instanz_id: instanz.clone(),
            variante: None,
            lernbeleg: None,
            herkunft: angebot.herkunft,
            zahlungswaehrung: if automatisch {
                Zahlungswaehrung::Enthalten
            } else {
                Zahlungswaehrung::Gp
            },
            listenpreis_ap: None,
            rabattquellen: Vec::new(),
            effektive_ap_kosten: 0,
            effektive_gp_kosten: None,
            verbreitung: Verbreitung::Variantenabhaengig,
            voraussetzungen_erfuellt: false,
            erworben: automatisch,
            einsetzbar: false,
        });
    }
    Ok(())
}

impl Auswertung {
    pub(super) fn alternative_vergabe(
        &mut self,
        operation: &Paketoperation,
        art: Katalogart,
        ursprung: &KatalogId,
    ) -> Option<paket_sf_aufloesung::PaketSfVergabe> {
        let Paketoperation::SonderfertigkeitAlternative {
            id,
            beschreibung,
            vergabe,
            optionen,
            quelle,
        } = operation
        else {
            return None;
        };
        let instanz = paket_sonderfertigkeiten::slot_id(art, ursprung.as_str(), id);
        let herkunft = paket_sf_aufloesung::herkunft(art);
        let kandidaten = self
            .paket_sf_eingaben
            .iter()
            .filter(|s| s.instanz_id.as_str() == instanz)
            .collect::<Vec<_>>();
        let gewaehlt = if let [zustand] = kandidaten.as_slice() {
            optionen.iter().find(|o| {
                zustand.herkunft == herkunft
                    && matches!(
                        zustand.katalog,
                        Katalogreferenz::Aufgeloest {
                            katalogart: Katalogart::Sonderfertigkeit,
                            ..
                        }
                    )
                    && regeldatenreferenz_id(&o.sonderfertigkeit)
                        == heldenreferenz_id(&zustand.katalog)
            })
        } else {
            None
        };
        let angebot = Paketsonderfertigkeitsalternative {
            instanz_id: InstanzId::neu(instanz.clone()).expect("Quellplatz"),
            herkunft,
            beschreibung: beschreibung.clone(),
            vergabe: *vergabe,
            optionen: optionen.clone(),
            quelle: quelle.clone(),
            aktuelle_wahl: gewaehlt.map(|o| o.id.clone()),
            erworben: kandidaten.iter().any(|s| s.erworben),
        };
        self.paket_sf_alternativen.insert(instanz, angebot);
        let Some(option) = gewaehlt else {
            self.fehler(SF_REGEL, "SF_ALTERNATIVE_UNGEWAEHLT", "/sonderfertigkeiten",
                "Für diesen Paketplatz ist genau eine ausdrücklich gewählte Sonderfertigkeit erforderlich. Das Angebot bewirkt keinen automatischen Erwerb.");
            return None;
        };
        Some(paket_sf_aufloesung::PaketSfVergabe {
            art,
            ursprung: ursprung.clone(),
            id: id.clone(),
            referenz: option.sonderfertigkeit.clone(),
            vergabe: *vergabe,
            bindung: option.variante.clone(),
            quelle: quelle.clone(),
        })
    }
}
