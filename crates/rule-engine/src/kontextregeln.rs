use super::*;

impl Auswertung {
    pub(super) fn kontextoperationen(
        &mut self,
        regeln: &[heldenprogramm_rule_data::BedingteRegel],
        ursprung: &KatalogId,
        art: Katalogart,
        paket: &Regelpaket,
    ) -> Vec<(Paketoperation, String, Quellenreferenz, Katalogart)> {
        let index = match art {
            Katalogart::Kultur => &paket.referenzindex.kultur,
            Katalogart::Profession => &paket.referenzindex.profession,
            Katalogart::Professionsvariante => &paket.referenzindex.professionsvariante,
            _ => return Vec::new(),
        };
        // Historische Kontextblöcke waren noch nicht ausführbar. Nur neu
        // formalisiert freigegebene Ursprünge aktivieren die Schema-11-Semantik.
        if index
            .get(ursprung)
            .and_then(|i| i.ursprungs_schema_version)
            .is_none_or(|version| version.wert() < 11)
        {
            return Vec::new();
        }
        let mut operationen = Vec::new();
        for regel in regeln {
            if regel.status != Katalogauswahlstatus::Standard
                || !matches!(
                    regel.regel,
                    heldenprogramm_rule_data::Regelreferenz::Aufgeloest { .. }
                )
            {
                self.fehler(
                    if art == Katalogart::Kultur {
                        KULTUR_REGEL
                    } else {
                        PROFESSION_REGEL
                    },
                    "KONTEXTREGEL_NICHT_FREIGEGEBEN",
                    "/auswahlen",
                    "Die Kontextregel ist noch nicht verbindlich formalisiert.",
                );
                continue;
            }
            match pruefe_bedingung(&regel.wenn, &self.kontext(paket)) {
                Ok(trifft_zu) => operationen.extend(
                    (if trifft_zu { &regel.dann } else { &regel.sonst })
                        .iter()
                        .cloned()
                        .map(|op| (op, ursprung.as_str().to_owned(), regel.quelle.clone(), art)),
                ),
                Err(fehler) => self.ausdrucksfehler(
                    if art == Katalogart::Kultur {
                        KULTUR_REGEL
                    } else {
                        PROFESSION_REGEL
                    },
                    "/auswahlen",
                    fehler,
                ),
            }
        }
        operationen
    }
}
