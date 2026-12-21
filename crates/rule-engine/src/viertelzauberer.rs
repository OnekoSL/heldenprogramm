use super::*;

impl Auswertung {
    pub(super) fn bereinige_viertelzauberer_grundlage(&mut self, p: &Regelpaket) {
        if matches!(
            magiestatus(p, &self.held),
            Some(Magiestatus::Halbzauberer | Magiestatus::Vollzauberer)
        ) {
            if let Some(vorteile) = &mut self.held.vorteile {
                // Die neue Paketgrundlage wird durch eine höhere magische Ausbildung
                // ersetzt. Eigene, unzulässige Käufe bleiben für die Prüfung erhalten.
                vorteile.retain(|w| {
                    !w.automatisch
                        || heldenreferenz_id(&w.katalog)
                            .and_then(|id| p.kataloge.merkmal.get(id))
                            .is_none_or(|m| viertelzauberer_modifikation(m, p).is_none())
                });
            }
        }
    }

    pub(super) fn werte_viertelzauberer_grundlage_aus(&mut self, p: &Regelpaket) {
        let werte: std::collections::BTreeSet<_> = self
            .held
            .vorteile
            .iter()
            .flatten()
            .filter(|w| {
                w.automatisch
                    && w.voraussetzungen_erfuellt
                    && w.auspraegung == Merkmalsauspraegung::Boolean(true)
            })
            .filter_map(|w| p.kataloge.merkmal.get(heldenreferenz_id(&w.katalog)?))
            .filter_map(|m| viertelzauberer_modifikation(m, p))
            .collect();
        let Some(wert) = werte.first() else { return };
        if werte.len() > 1 {
            self.fehler(
                MERKMAL_REGEL,
                "MAGIEGRUNDLAGE_MEHRDEUTIG",
                "/vorteile",
                "Die gewählten Pakete enthalten widersprüchliche magische Grundlagen.",
            );
            return;
        }
        // R/K/P-Modifikationen enthalten ihren bereits eingerechneten Magieanteil.
        // Die Grundlage ergänzt nur Pakete ohne eigenen AsP-Modifikator.
        self.grundwert_modifikatoren
            .entry("astralenergie".into())
            .or_insert(i32::from(*wert));
        if self
            .held
            .zauber
            .as_ref()
            .is_some_and(|zauber| !zauber.is_empty())
        {
            self.fehler(MERKMAL_REGEL,"VIERTELZAUBERER_REGULAERE_ZAUBER","/zauber",
                "Die Viertelzauberer-Grundlage erlaubt keine regulären Zauberkenntnisse. Übernatürliche Begabungen sind gesonderte Vorteile.");
        }
    }
}
