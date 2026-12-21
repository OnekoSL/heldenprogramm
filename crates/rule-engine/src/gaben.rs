use super::*;

impl Auswertung {
    pub(super) fn setze_merkmalgebundene_gaben_zurueck(&mut self, paket: &Regelpaket) {
        let gebunden: std::collections::BTreeSet<_> = paket
            .kataloge
            .merkmal
            .values()
            .flat_map(|m| &m.wirkungen)
            .filter_map(|wirkung| match wirkung {
                Merkmalswirkung::Talentmodifikation {
                    fertigkeiten, wert, ..
                } if *wert > 0 => Some(fertigkeiten),
                _ => None,
            })
            .flatten()
            .filter_map(regeldatenreferenz_id)
            .filter(|id| {
                matches!(
                    paket.kataloge.fertigkeit.get(*id),
                    Some(Fertigkeitseintrag::Gabe { .. })
                )
            })
            .collect();
        for fertigkeit in self
            .held
            .talente
            .iter_mut()
            .flat_map(|werte| werte.values_mut())
            .chain(&mut self.held.weitere_fertigkeiten)
        {
            let Some(id) = heldenreferenz_id(&fertigkeit.katalog) else {
                continue;
            };
            if !gebunden.contains(id) {
                continue;
            }
            let definition = &paket.kataloge.fertigkeit[id];
            // Die Kenntnis stammt aus der aktuellen Merkmalswirkung. Eigene
            // Steigerungen bleiben als Eingaben erhalten, auch nach einem Wechsel.
            fertigkeit.aktiviert = false;
            fertigkeit.art = Fertigkeitsart::Gabe;
            fertigkeit.basis_talent = false;
            fertigkeit.steigerungsspalte = definition.steigerungsspalte();
            fertigkeit.eigenschaftsprobe = definition
                .eigenschaftsprobe()
                .iter()
                .map(|e| regel_eigenschaft(*e))
                .collect();
        }
    }
}

pub(super) fn maxima(held: &Heldenentwurf, paket: &Regelpaket) -> BTreeMap<KatalogId, i32> {
    paket
        .kataloge
        .fertigkeit
        .iter()
        .filter_map(|(id, definition)| {
            let Fertigkeitseintrag::Gabe {
                eigenschaftsprobe, ..
            } = definition
            else {
                return None;
            };
            let werte = eigenschaftsprobe
                .iter()
                .map(|e| {
                    held.eigenschaften
                        .as_ref()?
                        .get(&regel_eigenschaft(*e))
                        .map(|w| w.endwert.wert().round() as i32)
                })
                .collect::<Option<Vec<_>>>()?;
            Some((id.clone(), werte.into_iter().max()?.saturating_add(3)))
        })
        .collect()
}
