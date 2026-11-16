use super::*;

#[derive(Clone)]
pub(super) struct PaketSfVergabe {
    pub art: Katalogart,
    pub ursprung: KatalogId,
    pub id: KatalogId,
    pub referenz: RegeldatenKatalogreferenz,
    pub vergabe: Sonderfertigkeitsvergabeart,
    pub bindung: Sonderfertigkeitsparameterbindung,
    pub quelle: Quellenreferenz,
}

impl PaketSfVergabe {
    pub fn instanz(&self) -> String {
        paket_sonderfertigkeiten::slot_id(self.art, self.ursprung.as_str(), &self.id)
    }

    pub fn passt_zu(&self, sf: &Sonderfertigkeitszustand) -> bool {
        sf.instanz_id.as_str() == self.instanz()
            && sf.herkunft == herkunft(self.art)
            && matches!(&sf.katalog, Katalogreferenz::Aufgeloest { katalogart: Katalogart::Sonderfertigkeit, id, .. } if Some(id) == regeldatenreferenz_id(&self.referenz))
    }

    pub fn rein_abgeleitet(&self, sf: &Sonderfertigkeitszustand) -> bool {
        self.passt_zu(sf)
            && sf.lernbeleg.is_none()
            && self.unbezahlter_zustand_passt(sf)
            && matches!(self.bindung, Sonderfertigkeitsparameterbindung::Fest { .. })
            && self.feste_variante_passt(sf)
    }

    pub fn unbezahlter_zustand_passt(&self, sf: &Sonderfertigkeitszustand) -> bool {
        match self.vergabe {
            Sonderfertigkeitsvergabeart::Automatisch => {
                sf.erworben && sf.zahlungswaehrung == Zahlungswaehrung::Enthalten
            }
            Sonderfertigkeitsvergabeart::Verbilligt => {
                !sf.erworben && sf.zahlungswaehrung != Zahlungswaehrung::Enthalten
            }
        }
    }

    pub fn feste_variante_passt(&self, sf: &Sonderfertigkeitszustand) -> bool {
        match &self.bindung {
            Sonderfertigkeitsparameterbindung::Fest { id } => {
                matches!(&sf.variante, Some(Katalogreferenz::Aufgeloest { katalogart: Katalogart::Sonderfertigkeit, id: gewaehlt, .. }) if gewaehlt == id)
            }
            _ => true,
        }
    }
}

pub(super) fn herkunft(art: Katalogart) -> Sonderfertigkeitsherkunft {
    match art {
        Katalogart::Rasse | Katalogart::Rassenvariante => Sonderfertigkeitsherkunft::Rasse,
        Katalogart::Kultur | Katalogart::Kulturvariante => Sonderfertigkeitsherkunft::Kultur,
        _ => Sonderfertigkeitsherkunft::Profession,
    }
}

fn vergabe(
    operation: &Paketoperation,
    art: Katalogart,
    ursprung: &KatalogId,
) -> Option<PaketSfVergabe> {
    match operation {
        Paketoperation::SonderfertigkeitVergeben {
            id,
            sonderfertigkeit,
            vergabe,
            variante,
            quelle,
        }
        | Paketoperation::SonderfertigkeitErsetzen {
            id,
            sonderfertigkeit,
            vergabe,
            variante,
            quelle,
            ..
        } => Some(PaketSfVergabe {
            art,
            ursprung: ursprung.clone(),
            id: id.clone(),
            referenz: sonderfertigkeit.clone(),
            vergabe: *vergabe,
            bindung: variante.clone(),
            quelle: quelle.clone(),
        }),
        _ => None,
    }
}

fn ziel(operation: &Paketoperation) -> Option<&Paketsonderfertigkeitsziel> {
    match operation {
        Paketoperation::SonderfertigkeitErsetzen { ziel, .. }
        | Paketoperation::SonderfertigkeitEntfernen { ziel, .. } => Some(ziel),
        _ => None,
    }
}

fn zielinstanz(ziel: &Paketsonderfertigkeitsziel) -> String {
    paket_sonderfertigkeiten::slot_id(ziel.katalogart, ziel.ursprung_id.as_str(), &ziel.vergabe_id)
}

/// Auch ein abgewählter Ersatzslot bleibt einer belegten Definition zuordenbar.
/// Diese Menge verändert keine historischen, unbeteiligten Paketvergaben.
fn beteiligte_vergaben(
    urspruenge: &[Paketsonderfertigkeitsursprung<'_>],
) -> BTreeMap<String, PaketSfVergabe> {
    let mut beteiligt = std::collections::BTreeSet::new();
    for ursprung in urspruenge {
        if ursprung.schema_version.is_none_or(|v| v.wert() < 12) {
            continue;
        }
        for operation in &ursprung.operationen {
            if let Some(ziel) = ziel(operation) {
                beteiligt.insert(zielinstanz(ziel));
                if let Some(ersatz) = vergabe(operation, ursprung.art, ursprung.id) {
                    beteiligt.insert(ersatz.instanz());
                }
            }
        }
    }
    urspruenge
        .iter()
        .flat_map(|u| {
            u.operationen
                .iter()
                .filter_map(|op| vergabe(op, u.art, u.id))
        })
        .filter(|v| beteiligt.contains(&v.instanz()))
        .map(|v| (v.instanz(), v))
        .collect()
}

impl Auswertung {
    pub(super) fn loese_paket_sf_operationen_auf(
        &mut self,
        operationen: &[(Paketoperation, String, Quellenreferenz, Katalogart)],
        paket: &Regelpaket,
    ) {
        let urspruenge = if paket.manifest.schema_version.wert() >= 12 {
            paketsonderfertigkeitsurspruenge(paket)
        } else {
            Vec::new()
        };
        self.paket_sf_aufhebbar = beteiligte_vergaben(&urspruenge);
        // Eine feste automatische Kulturvergabe kann auch durch einen
        // Kontextwechsel entfallen. Nur ausführbare, belegte Definitionen
        // identifizieren ihren alten Slot; Lernbelege und Käufe werden durch
        // rein_abgeleitet weiterhin ausdrücklich vor dem Entfernen geschützt.
        for (id, kultur) in &paket.kataloge.kultur {
            if paket
                .referenzindex
                .kultur
                .get(id)
                .and_then(|i| i.ursprungs_schema_version)
                .is_none_or(|v| v.wert() < 11)
            {
                continue;
            }
            for regel in &kultur.kontextregeln {
                if regel.status != Katalogauswahlstatus::Standard
                    || !matches!(regel.regel, Regelreferenz::Aufgeloest { .. })
                {
                    continue;
                }
                for operation in regel.dann.iter().chain(&regel.sonst) {
                    if matches!(
                        operation,
                        Paketoperation::SonderfertigkeitVergeben {
                            vergabe: Sonderfertigkeitsvergabeart::Automatisch,
                            variante: Sonderfertigkeitsparameterbindung::Fest { .. },
                            ..
                        }
                    ) {
                        if let Some(v) = vergabe(operation, Katalogart::Kultur, id) {
                            self.paket_sf_kontextableitungen.insert(v.instanz(), v);
                        }
                    }
                }
            }
        }
        let mut vergaben = Vec::new();
        let mut aenderungen = BTreeMap::<String, Vec<(usize, Option<String>)>>::new();
        let mut doppelt = std::collections::BTreeSet::new();
        let mut vorhanden = std::collections::BTreeSet::new();
        for (ordinal, (operation, ursprung, _, art)) in operationen.iter().enumerate() {
            let ursprung = KatalogId::neu(ursprung.clone()).expect("Paketursprung");
            if let Some(vergabe) = vergabe(operation, *art, &ursprung)
                .or_else(|| self.alternative_vergabe(operation, *art, &ursprung))
            {
                if !vorhanden.insert(vergabe.instanz()) {
                    doppelt.insert(vergabe.instanz());
                }
                vergaben.push(vergabe);
            }
            if let Some(ziel) = ziel(operation) {
                let ersatz = vergabe(operation, *art, &ursprung).map(|v| v.instanz());
                aenderungen
                    .entry(zielinstanz(ziel))
                    .or_default()
                    .push((ordinal, ersatz));
            }
        }
        let mit_aenderungen = !aenderungen.is_empty();
        let mut ungueltige_ersaetze = std::collections::BTreeSet::new();
        let mut unterdrueckt = std::collections::BTreeSet::new();
        for (instanz, schritte) in aenderungen {
            let gueltig = schritte.len() == 1
                && !doppelt.contains(&instanz)
                && vorhanden.contains(&instanz)
                && schritte
                    .iter()
                    .all(|(_, ersatz)| ersatz.as_ref().is_none_or(|id| !doppelt.contains(id)))
                && schritte.iter().all(|(ordinal, _)| {
                    let (operation, ursprung, _, art) = &operationen[*ordinal];
                    let ziel = ziel(operation).expect("Änderungsoperation");
                    let id = KatalogId::neu(ursprung.clone()).expect("Paketursprung");
                    paketsonderfertigkeitsvorgaenger(paket, *art, &id)
                        .contains(&(ziel.katalogart, ziel.ursprung_id.clone()))
                        && paket.manifest.schema_version.wert() >= 12
                        && urspruenge.iter().any(|u| {
                            u.art == *art
                                && u.id == &id
                                && u.schema_version.is_some_and(|v| v.wert() >= 12)
                        })
                });
            if gueltig {
                unterdrueckt.insert(instanz);
            } else {
                ungueltige_ersaetze.extend(schritte.iter().filter_map(|(_, e)| e.clone()));
                self.fehler(SF_REGEL, if schritte.len() > 1 { "SF_ERSETZUNG_KONFLIKT" } else { "SF_ERSETZUNGSZIEL_NICHT_WIRKSAM" }, "/sonderfertigkeiten", "Eine quelllokale SF-Änderung besitzt kein eindeutiges wirksames Vorfahrenziel. Die ursprüngliche Vergabe wird nicht entfernt.");
            }
        }
        // Ein Ersatz kann seinerseits Ziel eines Nachfahren sein. Wird sein
        // eigener Vorgänger nicht wirksam ersetzt, darf diese Kette nicht wirken.
        loop {
            let vorher = ungueltige_ersaetze.len();
            for (operation, ursprung, _, art) in operationen {
                if let Some(ziel) = ziel(operation) {
                    if ungueltige_ersaetze.contains(&zielinstanz(ziel)) {
                        unterdrueckt.remove(&zielinstanz(ziel));
                        if let Some(ersatz) =
                            vergabe(operation, *art, &KatalogId::neu(ursprung.clone()).unwrap())
                        {
                            ungueltige_ersaetze.insert(ersatz.instanz());
                        }
                    }
                }
            }
            if vorher == ungueltige_ersaetze.len() {
                break;
            }
        }
        if mit_aenderungen {
            vergaben.sort_by_key(PaketSfVergabe::instanz);
        }
        for vergabe in vergaben {
            if unterdrueckt.contains(&vergabe.instanz())
                || ungueltige_ersaetze.contains(&vergabe.instanz())
            {
                continue;
            }
            self.fuege_gebundene_paket_sf_hinzu(
                vergabe.art,
                vergabe.ursprung.as_str(),
                &vergabe.id,
                &vergabe.referenz,
                vergabe.vergabe,
                &vergabe.bindung,
                &vergabe.quelle,
                paket,
            );
        }
    }
}
