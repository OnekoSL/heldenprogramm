//! Sprachrollen während der Generierung. Die Profession darf ihre eigenen
//! Zuschläge nicht als früher erworbene Sprachkenntnisse werten.
use super::*;
use std::collections::BTreeSet;

/// Aktive Sprachwahl der Kultur oder bei älteren Profilen die feste Zuordnung.
pub fn kultursprachrolle(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    id: &KatalogId,
) -> Option<Sprachrolle> {
    if let Some(profil) = profil(held, paket).ok()? {
        return Some(
            profil
                .rollen(held)
                .ok()?
                .into_iter()
                .find(|(sprache, _, _)| *sprache == id)
                .map_or(Sprachrolle::Weitere, |(_, rolle, _)| rolle),
        );
    }
    let kultur = heldenreferenz_id(held.auswahlen.as_ref()?.kultur.as_ref()?)?;
    Some(
        paket
            .kataloge
            .kultur
            .get(kultur)?
            .sprachwerte
            .iter()
            .find(|s| regeldatenreferenz_id(&s.sprache) == Some(id))
            .map_or(Sprachrolle::Weitere, |s| s.rolle),
    )
}

pub(super) fn ist_sprache(paket: &Regelpaket, id: &KatalogId) -> bool {
    paket.manifest.schema_version.wert() >= 33
        && matches!(
            paket.kataloge.fertigkeit.get(id),
            Some(Fertigkeitseintrag::Talent {
                gruppe: Talentgruppe::Sprache,
                ..
            })
        )
}

const KULTURWAHL: &str = "KULTUR_SPRACHPROFIL_UNGUELTIG";

pub(super) struct Profil<'a> {
    ursprung: Katalogreferenz,
    pub(super) daten: &'a Kultursprachprofil,
}

pub(super) fn profil<'a>(
    held: &Heldenentwurf,
    paket: &'a Regelpaket,
) -> Result<Option<Profil<'a>>, &'static str> {
    let Some(a) = &held.auswahlen else {
        return Ok(None);
    };
    let Some(basis) = a.kultur.as_ref() else {
        return Ok(None);
    };
    let mut aktiv = heldenreferenz_id(basis)
        .and_then(|id| paket.kataloge.kultur.get(id))
        .and_then(|k| k.sprachprofil.as_ref())
        .map(|daten| Profil {
            ursprung: basis.clone(),
            daten,
        });
    if a.kulturvarianten.is_empty() || paket.manifest.schema_version.wert() < 33 {
        return Ok(aktiv);
    }
    let mut ersetzt = false;
    for (art, id) in kulturvarianten::wirksame_auswahl(held, paket) {
        if art != Katalogart::Kulturvariante {
            continue;
        }
        if let Some(daten) = paket
            .kataloge
            .kulturvariante
            .get(&id)
            .and_then(|v| v.sprachprofil.as_ref())
        {
            if ersetzt {
                return Err("KULTUR_SPRACHPROFIL_KONFLIKT");
            }
            let ursprung = heldenreferenz_aus_index(paket, art, &id).ok_or(KULTURWAHL)?;
            aktiv = Some(Profil { ursprung, daten });
            ersetzt = true;
        }
    }
    Ok(aktiv)
}

pub(super) fn entfaellt(p: &Kultursprachprofil, wert: &WertOderWahlgruppe) -> bool {
    match wert {
        WertOderWahlgruppe::Wahl { gruppe } => p.entfallende_talentwahlen.contains(&gruppe.id),
        WertOderWahlgruppe::Wert { vergabe } => regeldatenreferenz_id(&vergabe.referenz)
            .is_some_and(|id| p.entfallende_talentwerte.contains(id)),
    }
}

fn einzelwahl<'a>(
    held: &Heldenentwurf,
    ursprung: &Katalogreferenz,
    gruppe: &'a Wahlgruppe,
) -> Option<&'a KatalogId> {
    let mut wahlen = held.auswahlen.as_ref()?.paketwahlen.iter().filter(|w| {
        w.wahlgruppen_id == gruppe.id
            && heldenreferenz_id(&w.ursprung) == heldenreferenz_id(ursprung)
    });
    let wahl = wahlen.next()?;
    if wahlen.next().is_some()
        || wahl.punkteverteilung.is_some()
        || wahl.sonderfertigkeitsvariante.is_some()
        || !matches!((&wahl.ursprung,ursprung), (Katalogreferenz::Aufgeloest { katalogart:a,.. },Katalogreferenz::Aufgeloest { katalogart:b,.. }) if a==b)
    {
        return None;
    }
    let [Katalogreferenz::Aufgeloest {
        katalogart: Katalogart::Fertigkeit,
        id,
        ..
    }] = wahl.gewaehlt.as_slice()
    else {
        return None;
    };
    gruppe
        .optionen
        .iter()
        .filter_map(regeldatenreferenz_id)
        .find(|o| *o == id)
}

impl<'a> Profil<'a> {
    fn rollen(
        &self,
        held: &Heldenentwurf,
    ) -> Result<Vec<(&'a KatalogId, Sprachrolle, i32)>, &'static str> {
        let rolle = |r: &'a ReferenzOderWahlgruppe| {
            match r {
                ReferenzOderWahlgruppe::Referenz { referenz } => regeldatenreferenz_id(referenz),
                ReferenzOderWahlgruppe::Wahl { gruppe } => einzelwahl(held, &self.ursprung, gruppe),
            }
            .ok_or(KULTURWAHL)
        };
        let mut ergebnis = vec![(
            rolle(&self.daten.muttersprache)?,
            Sprachrolle::Muttersprache,
            -2,
        )];
        if let Some(z) = &self.daten.zweitsprache {
            ergebnis.push((rolle(z)?, Sprachrolle::Zweitsprache, -4));
        }
        for g in &self.daten.weitere {
            let Wertausdruck::Ganzzahl { wert } = g.wert_je_wahl else {
                return Err(KULTURWAHL);
            };
            ergebnis.push((
                einzelwahl(held, &self.ursprung, g).ok_or(KULTURWAHL)?,
                Sprachrolle::Weitere,
                wert,
            ));
        }
        let mut gesehen = BTreeSet::new();
        if ergebnis.iter().any(|(id, _, _)| !gesehen.insert(*id)) {
            return Err("KULTUR_SPRACHPROFIL_DOPPELT");
        }
        Ok(ergebnis)
    }

    pub(super) fn muttersprache(
        &self,
        held: &Heldenentwurf,
    ) -> Result<&'a KatalogId, &'static str> {
        Ok(self.rollen(held)?[0].0)
    }

    fn angebote(&self, ergebnis: &mut Vec<Paketwahlangebot>) {
        let mut gruppen = Vec::new();
        let mut fest = BTreeSet::new();
        for (r, titel) in std::iter::once((&self.daten.muttersprache, "Muttersprache (KL − 2)"))
            .chain(
                self.daten
                    .zweitsprache
                    .iter()
                    .map(|z| (z, "Zweitsprache (KL − 4)")),
            )
        {
            match r {
                ReferenzOderWahlgruppe::Referenz { referenz } => {
                    fest.extend(regeldatenreferenz_id(referenz).cloned())
                }
                ReferenzOderWahlgruppe::Wahl { gruppe } => gruppen.push((gruppe, titel.to_owned())),
            }
        }
        for g in &self.daten.weitere {
            if let Wertausdruck::Ganzzahl { wert } = g.wert_je_wahl {
                gruppen.push((g, format!("Weitere Sprache (+{wert})")));
            }
        }
        for (g, titel) in &gruppen {
            let mut gruppe = (*g).clone();
            gruppe.ausschluss_wahlgruppen = gruppen
                .iter()
                .filter(|(andere, _)| andere.id != g.id)
                .map(|(andere, _)| andere.id.clone())
                .collect();
            gruppe.ausgeschlossene_optionen = fest.clone();
            ergebnis.push(Paketwahlangebot {
                ursprung: self.ursprung.clone(),
                gruppe,
                titel: Some(titel.clone()),
            });
        }
    }
}

// Nur ein tatsächlich gewählter Professionspfad kann Lehrsprachen vergeben.
fn quellen<'a>(
    held: &'a Heldenentwurf,
    paket: &'a Regelpaket,
) -> impl Iterator<Item = (&'a Katalogreferenz, &'a Lehrsprache)> {
    reconciliation::ausbildungen(held, paket)
        .flat_map(|(r, e)| e.lehrsprachen.iter().map(move |s| (r, s)))
}

pub(super) fn angebote(held: &Heldenentwurf, paket: &Regelpaket) -> Vec<Paketwahlangebot> {
    let mut ergebnis = Vec::new();
    if let Ok(Some(p)) = profil(held, paket) {
        p.angebote(&mut ergebnis);
    }
    for (ursprung, s) in quellen(held, paket) {
        if let Lehrsprache::Wahl {
            gruppe,
            bonus_andere,
        } = s
        {
            let titel = bonus_andere.map_or_else(
                || "Lehrsprache".to_owned(),
                |bonus| format!("Lehrsprache (andere Sprache +{bonus})"),
            );
            ergebnis.push(Paketwahlangebot {
                ursprung: ursprung.clone(),
                gruppe: gruppe.clone(),
                titel: Some(titel),
            });
        }
    }
    ergebnis
}

struct Lehrvergabe {
    sprachen: BTreeSet<KatalogId>,
    zusatz: Vec<(KatalogId, i32)>,
}
fn lehrvergabe(
    held: &Heldenentwurf,
    paket: &Regelpaket,
) -> Result<Lehrvergabe, (&'static str, &'static str)> {
    let mut lehrsprachen = BTreeSet::new();
    let mut zusatz = Vec::new();
    for (ursprung, s) in quellen(held, paket) {
        let sprache = match s {
            Lehrsprache::Referenz { referenz } => regeldatenreferenz_id(referenz),
            Lehrsprache::Wahl {
                gruppe,
                bonus_andere,
            } => {
                let ziel = einzelwahl(held, ursprung, gruppe);
                if let (Some(bonus), Some(id)) = (bonus_andere, ziel) {
                    if let Some(andere) = gruppe
                        .optionen
                        .iter()
                        .filter_map(regeldatenreferenz_id)
                        .find(|o| *o != id)
                    {
                        zusatz.push((andere.clone(), i32::from(*bonus)));
                    }
                }
                ziel
            }
        };
        let id = sprache.ok_or((
            "LEHRSPRACHE_WAHL_UNGUELTIG",
            "Wähle genau eine der angebotenen Lehrsprachen am zugehörigen Ausbildungsprofil.",
        ))?;
        if !lehrsprachen.insert(id.clone()) {
            return Err((
                "LEHRSPRACHE_DOPPELT",
                "Die Ausbildung enthält dieselbe Lehrsprache mehrfach.",
            ));
        }
    }
    Ok(Lehrvergabe {
        sprachen: lehrsprachen,
        zusatz,
    })
}

/// Auf dem Professionsschritt die Zuschläge auch bei einer bereits
/// vorhandenen Muttersprache als Lehrsprache kenntlich machen.
pub fn gewaehlte_lehrsprachen(held: &Heldenentwurf, paket: &Regelpaket) -> BTreeSet<KatalogId> {
    if held
        .pruefergebnisse
        .iter()
        .any(|e| e.code.as_str().starts_with("LEHRSPRACHE_"))
    {
        return BTreeSet::new();
    }
    // Nach der Berechnung stehen auch gesperrte Unterprofile wieder im
    // Entwurf, damit man sie korrigieren kann. Für die Anzeige gilt derselbe
    // wirksame Pfad wie bei der tatsächlichen Vergabe.
    let mut probe;
    let wirksam = if quellen(held, paket).any(|(r, _)| {
        heldenreferenz_id(r).is_some_and(|id| ist_gebundene_professionsvariante(paket, id))
    }) {
        probe = Auswertung::neu(held.clone());
        probe.kanonisiere_berechnete_felder();
        if professionspfad::pruefe_gebundene_professionsvarianten(&mut probe, paket).is_err() {
            return BTreeSet::new();
        }
        &probe.held
    } else {
        held
    };
    lehrvergabe(wirksam, paket)
        .map(|v| v.sprachen)
        .unwrap_or_default()
}

impl Auswertung {
    pub(super) fn kultursprachen<'a>(
        &mut self,
        paket: &'a Regelpaket,
    ) -> Result<Option<&'a Kultursprachprofil>, ()> {
        let p = match profil(&self.held, paket) {
            Ok(Some(p)) => p,
            Ok(None) => return Ok(None),
            Err(code) => {
                self.fehler(KULTUR_REGEL,code,"/auswahlen/kulturvarianten","Mehrere Kulturvarianten ersetzen die Sprachrollen. Kläre zuerst die Kombination.");
                return Err(());
            }
        };
        match (
            p.rollen(&self.held),
            self.eigenschaftswert(Eigenschaft::Klugheit),
        ) {
            (Err(code), _) => self.fehler(
                KULTUR_REGEL,
                code,
                "/auswahlen/paketwahlen",
                "Wähle für jede Sprachrolle der Kultur genau eine eigene Sprache.",
            ),
            (_, None) => self.fehler(
                KULTUR_REGEL,
                "KULTUR_SPRACHPROFIL_KL_FEHLT",
                "/eigenschaften/kl",
                "Für die Kultursprachen fehlt die Klugheit.",
            ),
            (Ok(rollen), Some(kl)) => {
                for (id, rolle, wert) in rollen {
                    let wert = if rolle == Sprachrolle::Weitere {
                        wert
                    } else {
                        echt_runden(kl) as i32 + wert
                    };
                    self.fuege_fertigkeitswert_hinzu(id, wert, false, paket);
                }
            }
        }
        Ok(Some(p.daten))
    }

    pub(super) fn werte_lehrsprachen_aus(
        &mut self,
        paket: &Regelpaket,
    ) -> Result<(), Regelenginefehler> {
        let Lehrvergabe {
            sprachen: lehrsprachen,
            zusatz,
        } = match lehrvergabe(&self.held, paket) {
            Ok(werte) => werte,
            Err((code, meldung)) => {
                self.fehler(PROFESSION_REGEL, code, "/auswahlen/paketwahlen", meldung);
                return Ok(());
            }
        };
        if lehrsprachen.is_empty() {
            return Ok(());
        }
        let Some(kl) = self.eigenschaftswert(Eigenschaft::Klugheit) else {
            self.fehler(
                PROFESSION_REGEL,
                "LEHRSPRACHE_KL_FEHLT",
                "/eigenschaften/kl",
                "Für die Lehrsprache fehlt die Klugheit.",
            );
            return Ok(());
        };
        // Der Zustand ohne Profession erhält keine Lehrsprachen. Dadurch sind
        // alte Paketwerte, eigene AP und Zuschläge der Akademie ausgeschlossen.
        let vorher = voraussetzungen::zustand_vor_profession_geprueft(&self.held, paket)?;
        if sprachschriftwahl::muttersprache(&vorher, paket).is_err() {
            self.fehler(
                PROFESSION_REGEL,
                "LEHRSPRACHE_KULTUR_FEHLT",
                "/auswahlen/kultur",
                "Für die Lehrsprache fehlt eine eindeutige Sprachzuordnung der Kultur.",
            );
            return Ok(());
        }
        for id in lehrsprachen {
            let bekannt = vorher
                .talente
                .as_ref()
                .and_then(|t| t.get(&id))
                .and_then(|t| t.startwert_aus_paketen)
                .is_some_and(|wert| wert > 0);
            let wert = if bekannt {
                4
            } else {
                echt_runden(kl) as i32 - 4
            };
            self.fuege_fertigkeitswert_hinzu(&id, wert, false, paket);
        }
        for (id, wert) in zusatz {
            self.fuege_fertigkeitswert_hinzu(&id, wert, false, paket);
        }
        Ok(())
    }
}
