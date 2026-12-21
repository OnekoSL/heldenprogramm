use super::*;

impl Kontext<'_> {
    pub(super) fn besitz(&self) -> DruckbesitzDto {
        let a = self.nachweis.held.ausruestung.as_ref();
        let gebunden = self.paket.manifest.schema_version.wert() >= 55
            && a.is_some_and(|a| a.zusatzbudget_silbertaler > 0);
        let startbudget = vec![
            einheit(
                self.berechnet(
                    "startbudget.kapital",
                    "Startkapital",
                    a.map(|a| zahl(a.startkapital_silbertaler)),
                    "/ausruestung/startkapital_silbertaler",
                ),
                Druckeinheit::Silbertaler,
            ),
            einheit(
                self.direkt(
                    "startbudget.zusatz",
                    if gebunden {
                        "Nur für Ausrüstung"
                    } else {
                        "Zusätzliches Erstellungsbudget"
                    },
                    a.map(|a| zahl(a.zusatzbudget_silbertaler)),
                    "/ausruestung/zusatzbudget_silbertaler",
                ),
                Druckeinheit::Silbertaler,
            ),
            einheit(
                self.berechnet(
                    "startbudget.rest",
                    if gebunden {
                        "Verbleibendes Handgeld"
                    } else {
                        "Rest des Erstellungsbudgets"
                    },
                    a.map(|a| a.restgeld_silbertaler),
                    "/ausruestung/restgeld_silbertaler",
                ),
                Druckeinheit::Silbertaler,
            ),
        ];
        let startausruestung = a
            .into_iter()
            .flat_map(Ausruestung::paketpositionen)
            .map(|(n, katalog, anzahl)| {
                let path = format!("/ausruestung/professionspaket/{n}");
                DruckbesitzzeileDto {
                    id: format!("startausruestung:{n}"),
                    name: self.katalog(
                        "startausruestung.name",
                        "Professionsausrüstung",
                        Some(katalog),
                        &path,
                    ),
                    anzahl: self.direkt("startausruestung.anzahl", "Anzahl", Some(anzahl), &path),
                    gesamtpreis: nicht_anwendbar(
                        "startausruestung.preis",
                        "Einkaufspreis",
                        "Enthaltene Professionsausrüstung; kein zusätzlicher Kauf.",
                    ),
                    notiz: None,
                }
            })
            .collect();
        let einkaufsliste = a
            .into_iter()
            .flat_map(|a| a.kauefe.iter())
            .enumerate()
            .map(|(n, p)| {
                let path = format!("/ausruestung/kauefe/{n}");
                DruckbesitzzeileDto {
                    id: format!("einkauf:{n}"),
                    name: self.katalog(
                        "einkauf.name",
                        "Einkauf bei Erstellung",
                        Some(&p.katalog),
                        &path,
                    ),
                    anzahl: einheit(
                        self.direkt("einkauf.anzahl", "Anzahl", Some(p.anzahl), &path),
                        Druckeinheit::Stueck,
                    ),
                    gesamtpreis: einheit(
                        self.direkt(
                            "einkauf.preis",
                            "Gesamtpreis",
                            Some(p.gesamtpreis_silbertaler),
                            &path,
                        ),
                        Druckeinheit::Silbertaler,
                    ),
                    notiz: p.notiz.clone(),
                }
            })
            .collect();
        // Eine eindeutige Besitzwahl vergibt genau eine Katalogposition.
        // Die Stufe des Vorteils ist keine Stückzahl.
        let einzelwahl =
            heldenprogramm_rule_engine::gewaehlter_besitzgegenstand(&self.nachweis.held);
        let besonderer_besitz = a
            .into_iter()
            .flat_map(|a| a.besonderer_besitz.iter())
            .enumerate()
            .map(|(n, p)| {
                let path = format!("/ausruestung/besonderer_besitz/{n}");
                let (name, preis) = match p {
                    BesondererBesitz::Gegenstand { katalog } => (
                        self.katalog(
                            "besonderer-besitz.name",
                            "Besonderer Besitz",
                            Some(katalog),
                            &path,
                        ),
                        nicht_anwendbar("besonderer-besitz.preis", "Einkaufspreis", "Kein Kauf."),
                    ),
                    BesondererBesitz::Bargeld { betrag_silbertaler } => (
                        self.direkt(
                            "besonderer-besitz.name",
                            "Besonderer Besitz",
                            Some("Bargeldangabe (beanstandet)".into()),
                            &path,
                        ),
                        einheit(
                            self.direkt(
                                "besonderer-besitz.preis",
                                "Angegebener Betrag",
                                Some(*betrag_silbertaler),
                                &path,
                            ),
                            Druckeinheit::Silbertaler,
                        ),
                    ),
                };
                DruckbesitzzeileDto {
                    id: format!("besonderer-besitz:{n}"),
                    name,
                    anzahl: self.direkt(
                        "besonderer-besitz.anzahl",
                        "Anzahl",
                        match p {
                            BesondererBesitz::Gegenstand { katalog }
                                if einzelwahl == Some(katalog) =>
                            {
                                Some(1)
                            }
                            _ => None,
                        },
                        &path,
                    ),
                    gesamtpreis: preis,
                    notiz: None,
                }
            })
            .collect();
        DruckbesitzDto {
            startbudget,
            startausruestung,
            einkaufsliste,
            besonderer_besitz,
        }
    }
}
