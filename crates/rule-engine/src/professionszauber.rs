//! Feste und gewählte Startzauber mit expliziter Repräsentation des Profils.
//! Die Hauszauberliste kennzeichnet eine Vergabe, sie verdoppelt keinen Wert.
use super::*;
use std::collections::BTreeSet;

pub(super) fn grundspalte(komplexitaet: Zauberkomplexitaet) -> Steigerungsspalte {
    use Zauberkomplexitaet::*;
    match komplexitaet {
        A => Steigerungsspalte::A,
        B => Steigerungsspalte::B,
        C => Steigerungsspalte::C,
        D => Steigerungsspalte::D,
        E => Steigerungsspalte::E,
        F => Steigerungsspalte::F,
        G => Steigerungsspalte::G,
        H => Steigerungsspalte::H,
    }
}

fn zauber_id(r: &RegeldatenKatalogreferenz) -> Option<&KatalogId> {
    match r {
        RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Zauber,
            id,
        } => Some(id),
        _ => None,
    }
}

pub(super) fn startzauber(
    paket: &Regelpaket,
    magie: &ProfessionsMagiepaket,
    id: &KatalogId,
    wert: i32,
    hauszauber: bool,
) -> Option<Zauberzustand> {
    let eintrag = paket.kataloge.zauber.get(id)?;
    let komplexitaet = eintrag.komplexitaet?;
    let fremd = magie
        .fremdzauber
        .iter()
        .find(|f| zauber_id(&f.zauber) == Some(id));
    let rep = match fremd {
        Some(f)
            if paket.manifest.schema_version.wert() >= 36
                && eintrag.repraesentationen.contains(&f.repraesentation) =>
        {
            &f.repraesentation
        }
        Some(_) => return None,
        None => magie.repraesentation.as_ref()?,
    };
    let RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Repraesentation,
        id: rep,
    } = rep
    else {
        return None;
    };
    Some(Zauberzustand {
        katalog: heldenreferenz_aus_index(paket, Katalogart::Zauber, id)?,
        aktiviert: true,
        startwert_aus_paketen: Some(wert),
        steigerungen: vec![],
        endwert: wert,
        komplexitaet,
        effektive_steigerungsspalte: sonderfertigkeiten::verschiebe_spalte(
            grundspalte(komplexitaet),
            -i16::from(hauszauber),
        ),
        repraesentation: heldenreferenz_aus_index(paket, Katalogart::Repraesentation, rep)?,
        eigene_repraesentation: fremd.is_none(),
        hauszauber,
        merkmale: vec![],
        begabung_zauber: false,
    })
}

/// Zeigt nur den Beitrag dieser Wahl. Bereits bezahlte Steigerungen und
/// andere Paketwerte gehören nicht zum Startwert einer Option.
pub fn startzauber_vorschau(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    ursprung: &KatalogId,
    gruppe: &Wahlgruppe,
    zauber: &KatalogId,
) -> Option<Zauberzustand> {
    if paket.manifest.schema_version.wert() < 32
        || !gruppe.optionen.iter().any(|r| zauber_id(r) == Some(zauber))
    {
        return None;
    }
    let magie = paket
        .kataloge
        .professionsvariante
        .get(ursprung)
        .or_else(|| paket.kataloge.profession.get(ursprung))?
        .magiepaket
        .as_ref()?;
    if !magie
        .zauber
        .iter()
        .any(|w| matches!(w, WertOderWahlgruppe::Wahl { gruppe: g } if g == gruppe))
    {
        return None;
    }
    let haus = magie.hauszauber.iter().any(|eintrag| match eintrag {
        ReferenzOderWahlgruppe::Wahl { gruppe: g } => g == gruppe,
        ReferenzOderWahlgruppe::Referenz { referenz } => zauber_id(referenz) == Some(zauber),
    });
    let kontext = Auswertungskontext {
        held,
        gewaehlt: kulturvarianten::wirksame_auswahl(held, paket),
        magiestatus: magiestatus(paket, held),
    };
    let Ausdruckswert::Zahl(zahl) = werte_ausdruck_aus(&gruppe.wert_je_wahl, &kontext).ok()? else {
        return None;
    };
    let wert = echt_runden(zahl) as i32;
    if wert <= 0 {
        return None;
    }
    let mut z = startzauber(paket, magie, zauber, wert, haus)?;
    z.begabung_zauber = held
        .zauber
        .as_ref()
        .and_then(|vorher| vorher.get(zauber))
        .is_some_and(|alt| {
            alt.begabung_zauber
                && heldenreferenz_id(&alt.repraesentation) == heldenreferenz_id(&z.repraesentation)
        });
    if !z.eigene_repraesentation {
        z.eigene_repraesentation = magische_ausbildung::repraesentationen(held, paket)
            .contains(heldenreferenz_id(&z.repraesentation)?.as_str());
    }
    if paket.manifest.schema_version.wert() >= 34 {
        z.effektive_steigerungsspalte = merkmalbindungen::Lernspalten::neu(held, paket)
            .spalte(&z, paket.kataloge.zauber.get(zauber)?)?;
    }
    Some(z)
}

impl Auswertung {
    pub(super) fn bereinige_paketzauber(&mut self, paket: &Regelpaket) {
        if paket.manifest.schema_version.wert() < 32 {
            return;
        }
        if let Some(zauber) = &mut self.held.zauber {
            let vorher = zauber.len();
            zauber.retain(|_, z| {
                if z.startwert_aus_paketen.unwrap_or_default() <= 0 {
                    return true;
                }
                // Nur automatisch vergebene Einträge entfernen. Eigene Steigerungen
                // überleben eine erneute Berechnung einschließlich Paketwechsel.
                if z.steigerungen.is_empty() && !z.begabung_zauber {
                    return false;
                }
                z.hauszauber = false;
                z.aktiviert = z
                    .steigerungen
                    .iter()
                    .any(|s| s.grund == Steigerungsgrund::Aktivierung);
                z.effektive_steigerungsspalte = grundspalte(z.komplexitaet);
                true
            });
            if vorher > 0 && zauber.is_empty() {
                self.held.zauber = None;
            }
        }
    }

    pub(super) fn uebernehme_paketzauber(
        &mut self,
        ursprung: &KatalogId,
        magie: &ProfessionsMagiepaket,
        paket: &Regelpaket,
    ) -> bool {
        // Frühere Transferstände enthalten unvollständige Zauberlisten ohne
        // zugehörige Repräsentation. Sie behalten ihre bisherige Wahlprüfung.
        let Some(RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Repraesentation,
            id: rep,
        }) = &magie.repraesentation
        else {
            return false;
        };
        if magie.zauber.is_empty() || paket.manifest.schema_version.wert() < 32 {
            return false;
        }
        let Some(_) = heldenreferenz_aus_index(paket, Katalogart::Repraesentation, rep) else {
            return false;
        };
        let haus: BTreeSet<_> = magie
            .hauszauber
            .iter()
            .filter_map(|eintrag| match eintrag {
                ReferenzOderWahlgruppe::Referenz { referenz } => zauber_id(referenz),
                _ => None,
            })
            .collect();
        let mut hauswahlen = BTreeMap::new();
        for eintrag in &magie.hauszauber {
            if let ReferenzOderWahlgruppe::Wahl { gruppe } = eintrag {
                hauswahlen.insert(&gruppe.id, gruppe);
            }
        }
        let mut werte = BTreeMap::new();
        for eintrag in &magie.zauber {
            let (ziele, ausdruck, als_haus) = match eintrag {
                WertOderWahlgruppe::Wert { vergabe } => (
                    zauber_id(&vergabe.referenz)
                        .cloned()
                        .into_iter()
                        .collect::<Vec<_>>(),
                    &vergabe.wert,
                    false,
                ),
                WertOderWahlgruppe::Wahl { gruppe } => {
                    let markierung = hauswahlen.remove(&gruppe.id);
                    let mut eingaben = self
                        .held
                        .auswahlen
                        .iter()
                        .flat_map(|a| &a.paketwahlen)
                        .filter(|w| {
                            heldenreferenz_id(&w.ursprung) == Some(ursprung)
                                && w.wahlgruppen_id == gruppe.id
                        });
                    let wahl = eingaben.next().cloned();
                    if eingaben.next().is_some() {
                        self.zauber_fehler("Eine Zauberwahl wurde mehrfach abgegeben.");
                        continue;
                    }
                    if !self.pruefe_wahloptionen(
                        ursprung,
                        gruppe,
                        paket,
                        PROFESSION_REGEL,
                        "PROFESSION_WAHL_UNVOLLSTAENDIG",
                        wahl.as_ref(),
                    ) {
                        continue;
                    }
                    if markierung.is_some_and(|g| g != gruppe)
                        || gruppe.punktebudget.is_some()
                        || gruppe.ziel_muss_aktiv_sein
                        || gruppe.optionen.iter().any(|r| zauber_id(r).is_none())
                        || wahl.as_ref().is_some_and(|w| w.punkteverteilung.is_some())
                    {
                        self.zauber_fehler("Die Zauberwahl lässt sich nicht eindeutig zuordnen.");
                        continue;
                    }
                    (
                        wahl.iter()
                            .flat_map(|w| &w.gewaehlt)
                            .filter_map(heldenreferenz_id)
                            .cloned()
                            .collect(),
                        &gruppe.wert_je_wahl,
                        markierung.is_some(),
                    )
                }
            };
            let Ok(Ausdruckswert::Zahl(zahl)) = werte_ausdruck_aus(ausdruck, &self.kontext(paket))
            else {
                self.zauber_fehler("Der Startwert eines Zaubers ist unbestimmt.");
                continue;
            };
            let wert = echt_runden(zahl) as i32;
            if wert <= 0 || (ziele.is_empty() && matches!(eintrag, WertOderWahlgruppe::Wert { .. }))
            {
                self.zauber_fehler("Eine Zaubervergabe enthält kein gültiges Ziel oder keinen positiven Startwert.");
                continue;
            }
            for id in ziele {
                let hauszauber = als_haus || haus.contains(&id);
                if werte.insert(id, (wert, hauszauber)).is_some() {
                    self.zauber_fehler("Ein Zauber ist im selben Profil mehrfach vergeben.");
                }
            }
        }
        if !hauswahlen.is_empty() || haus.iter().any(|id| !werte.contains_key(*id)) {
            self.zauber_fehler("Für einen Hauszauber fehlt die passende Startvergabe.");
        }
        for (id, (wert, hauszauber)) in werte {
            let Some(mut start) = startzauber(paket, magie, &id, wert, hauszauber) else {
                if let Some(spruch) = paket
                    .kataloge
                    .zauber
                    .get(&id)
                    .filter(|s| s.komplexitaet.is_none())
                {
                    self.zauber_fehler(&format!("Für „{}“ fehlt die Komplexität. Der Startwert {wert} ist noch nicht berechenbar.", spruch.anzeig_name));
                } else {
                    self.zauber_fehler(
                        "Ein Startzauber oder seine Repräsentation fehlt im Katalog.",
                    );
                }
                continue;
            };
            // Der Stichtag verändert nur die Lehrform, nie den Startwert.
            if let Some(rep) = historische_ausbildung::profil(&self.held, paket)
                .filter(|(schule, _)| &schule.id == ursprung)
                .and_then(|(_, regel)| {
                    historische_ausbildung::fruehere_lehrform(&self.held, regel, &id)
                })
                .and_then(regeldatenreferenz_id)
            {
                let Some(form) = heldenreferenz_aus_index(paket, Katalogart::Repraesentation, rep)
                else {
                    self.zauber_fehler("Die frühere Repräsentation fehlt im Katalog.");
                    continue;
                };
                start.repraesentation = form;
                start.eigene_repraesentation =
                    magische_ausbildung::repraesentationen(&self.held, paket)
                        .contains(rep.as_str());
            }
            let liste = self.held.zauber.get_or_insert_with(BTreeMap::new);
            let z = match liste.entry(id) {
                std::collections::btree_map::Entry::Vacant(frei) => {
                    frei.insert(start);
                    continue;
                }
                std::collections::btree_map::Entry::Occupied(eintrag) => eintrag.into_mut(),
            };
            if heldenreferenz_id(&z.repraesentation) != heldenreferenz_id(&start.repraesentation) {
                self.zauber_fehler(
                    "Für denselben Zauber liegen unterschiedliche Repräsentationen vor.",
                );
                continue;
            }
            z.aktiviert = true;
            z.eigene_repraesentation = start.eigene_repraesentation;
            z.komplexitaet = start.komplexitaet;
            z.hauszauber |= hauszauber;
            z.startwert_aus_paketen = Some(
                z.startwert_aus_paketen
                    .unwrap_or_default()
                    .saturating_add(wert),
            );
            z.effektive_steigerungsspalte = sonderfertigkeiten::verschiebe_spalte(
                grundspalte(z.komplexitaet),
                -i16::from(z.hauszauber),
            );
        }
        true
    }

    fn zauber_fehler(&mut self, text: &str) {
        self.fehler(
            PROFESSION_REGEL,
            "PROFESSION_ZAUBER_UNKLAR",
            "/auswahlen/profession/magiepaket",
            text,
        );
    }
}
