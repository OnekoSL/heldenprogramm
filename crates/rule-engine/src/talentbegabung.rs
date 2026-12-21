use super::*;
use std::collections::BTreeSet;

impl Auswertung {
    /// Eine Unfähigkeit ändert die Lernspalte, lässt aber die Startwerte
    /// aller Pakete unangetastet. Je Gruppe gilt der Aufschlag einmal.
    pub(super) fn werte_gruppenunfaehigkeiten_aus(&mut self, p: &Regelpaket) {
        if p.manifest.schema_version.wert() < 42 {
            return;
        }
        let mut gruppen = BTreeMap::new();
        for w in self.held.nachteile.iter().flatten().filter(|w| {
            w.voraussetzungen_erfuellt && w.auspraegung == Merkmalsauspraegung::Boolean(true)
        }) {
            let Some(m) = heldenreferenz_id(&w.katalog).and_then(|id| p.kataloge.merkmal.get(id))
            else {
                continue;
            };
            for wirkung in &m.wirkungen {
                if let Merkmalswirkung::Talentgruppenunfaehigkeit { gruppe } = wirkung {
                    gruppen.insert(gruppe, &m.quelle);
                }
            }
        }
        if gruppen.is_empty() {
            return;
        }
        for (id, t) in self.held.talente.iter_mut().flatten() {
            let Some(Fertigkeitseintrag::Talent { gruppe, .. }) = p.kataloge.fertigkeit.get(id)
            else {
                continue;
            };
            let Some(&quelle) = gruppen.get(gruppe) else {
                continue;
            };
            t.steigerungsspalte = sonderfertigkeiten::verschiebe_spalte(t.steigerungsspalte, 1);
            if !t.steigerungen.is_empty() {
                self.held.pruefergebnisse.push(Pruefergebnis {
                    regel_id: RegelId::neu(MERKMAL_REGEL).unwrap(),
                    code: Pruefcode::neu("UNFAEHIGKEIT_TALENTGRUPPE").unwrap(),
                    schweregrad: Pruefschweregrad::Fehler,
                    pfad: Pruefpfad::neu(format!("/talente/{}/steigerungen",id.as_str())).unwrap(),
                    meldung: "Wegen der Unfähigkeit darf dieses Talent vor Spielbeginn nicht gesteigert werden.".into(),
                    quelle: quelle.clone(),
                });
            }
        }
    }

    pub(super) fn werte_talentbegabungen_aus(&mut self, p: &Regelpaket) {
        let ziele: BTreeSet<_> = p
            .kataloge
            .merkmal
            .values()
            .filter_map(|m| talentbegabung_ziel(m, p).cloned())
            .collect();
        let aktiv: BTreeSet<_> = self
            .held
            .vorteile
            .iter()
            .flatten()
            .filter(|w| {
                w.voraussetzungen_erfuellt && w.auspraegung == Merkmalsauspraegung::Boolean(true)
            })
            .filter_map(|w| p.kataloge.merkmal.get(heldenreferenz_id(&w.katalog)?))
            .filter_map(|m| talentbegabung_ziel(m, p).cloned())
            .collect();
        for id in ziele {
            if aktiv.contains(&id) {
                self.fuege_fertigkeitswert_hinzu(&id, 1, false, p);
                if let Some(wert) = self.talentmodifikatoren.get_mut(&id) {
                    *wert += 1;
                }
            }
            if let Some(t) = self.held.talente.as_mut().and_then(|ts| ts.get_mut(&id)) {
                t.begabung = aktiv.contains(&id);
                let basis = p.kataloge.fertigkeit[&id].steigerungsspalte();
                // Andere günstigere Lernregeln werden nicht kumulativ verschoben.
                if t.begabung
                    && talentkosten::spaltenindex(t.steigerungsspalte)
                        >= talentkosten::spaltenindex(basis)
                {
                    t.steigerungsspalte = sonderfertigkeiten::verschiebe_spalte(basis, -1);
                }
            }
        }
    }
}

pub(super) fn maxima(h: &Heldenentwurf, p: &Regelpaket) -> BTreeMap<KatalogId, i32> {
    p.kataloge
        .merkmal
        .values()
        .filter_map(|m| talentbegabung_ziel(m, p))
        .filter_map(|id| {
            let t = h.talente.as_ref()?.get(id)?;
            let Fertigkeitseintrag::Talent {
                maximum:
                    Talentmaximum::EigenschaftPlus {
                        eigenschaften,
                        normal,
                        begabung,
                    },
                ..
            } = p.kataloge.fertigkeit.get(id)?
            else {
                return None;
            };
            let werte = eigenschaften
                .iter()
                .map(|e| {
                    h.eigenschaften
                        .as_ref()?
                        .get(&regel_eigenschaft(*e))
                        .map(|w| w.endwert.wert().round() as i32)
                })
                .collect::<Option<Vec<_>>>()?;
            Some((
                id.clone(),
                werte
                    .into_iter()
                    .max()?
                    .saturating_add(i32::from(if t.begabung { *begabung } else { *normal })),
            ))
        })
        .collect()
}
