use super::*;

fn gruppe(definition: &Fertigkeitseintrag) -> (Druckfertigkeitsgruppe, &'static str) {
    use Druckfertigkeitsgruppe as G;
    match definition {
        Fertigkeitseintrag::Talent { gruppe, .. } => match gruppe {
            Talentgruppe::Kampf => (G::Kampf, "talent-kampf"),
            Talentgruppe::Koerperlich => (G::Koerper, "talent-koerper"),
            Talentgruppe::Gesellschaftlich => (G::Gesellschaft, "talent-gesellschaft"),
            Talentgruppe::Natur => (G::Natur, "talent-natur"),
            Talentgruppe::Wissen => (G::Wissen, "talent-wissen"),
            Talentgruppe::Handwerk => (G::Handwerk, "talent-handwerk"),
            Talentgruppe::Sprache => (G::Sprache, "talent-sprache"),
            Talentgruppe::Schrift => (G::Schrift, "talent-schrift"),
        },
        Fertigkeitseintrag::Gabe { .. } => (G::Gaben, "gaben"),
        Fertigkeitseintrag::UebernatuerlicheBegabung { .. } => {
            (G::UebernatuerlicheBegabung, "begabung")
        }
        Fertigkeitseintrag::Ritualkenntnis { .. } => (G::Ritualkenntnis, "ritualkenntnis"),
        Fertigkeitseintrag::Liturgiekenntnis { .. } => (G::Liturgiekenntnis, "liturgiekenntnis"),
    }
}

impl Kontext<'_> {
    pub(super) fn fertigkeiten(&self) -> Vec<DruckfertigkeitDto> {
        let h = &self.nachweis.held;
        let mut zeilen = Vec::new();
        let werte = h
            .talente
            .iter()
            .flat_map(|t| {
                t.iter().map(|(id, t)| {
                    (
                        format!("fertigkeit:{}", id.as_str()),
                        format!("/talente/{}", id.as_str()),
                        t,
                    )
                })
            })
            .chain(h.weitere_fertigkeiten.iter().enumerate().map(|(n, t)| {
                (
                    format!("weitere-fertigkeit:{n}"),
                    format!("/weitere_fertigkeiten/{n}"),
                    t,
                )
            }));
        for (id, path, wert) in werte {
            let definition =
                referenz_id(&wert.katalog).and_then(|id| self.paket.kataloge.fertigkeit.get(id));
            let basis = definition.is_some_and(Fertigkeitseintrag::basis_talent);
            if !basis && !wert.aktiviert {
                continue;
            }
            let (gruppe, prefix) = definition
                .map(gruppe)
                .unwrap_or((Druckfertigkeitsgruppe::Ungeklaert, "fertigkeit"));
            let mut probe = self.direkt(
                &format!("{prefix}.probe"),
                "Probe",
                definition.map(|d| DruckprobeDto::Eigenschaften {
                    eigenschaften: d.eigenschaftsprobe(),
                }),
                &path,
            );
            let mut be = nicht_anwendbar(
                &format!("{prefix}.be"),
                "Behinderungsregel",
                "Keine katalogseitige Behinderungsregel für diese Fertigkeitsart.",
            );
            let mut komplexitaet = nicht_anwendbar(
                &format!("{prefix}.komplexitaet"),
                "Komplexität",
                "Für diese Fertigkeitsart nicht anwendbar.",
            );
            let mut rolle = nicht_anwendbar(
                &format!("{prefix}.muttersprache"),
                "Sprachrolle",
                "Nur für Sprachen anwendbar.",
            );
            if let Some(d) = definition {
                probe = quelle(probe, d.quelle());
                match d {
                    Fertigkeitseintrag::Talent {
                        probe: p,
                        effektive_behinderung,
                        quelle: q,
                        ..
                    } => {
                        be = quelle(
                            self.direkt(
                                &format!("{prefix}.be"),
                                "Behinderungsregel",
                                Some(effektive_behinderung.clone()),
                                &format!("katalog:fertigkeit:{}", d.id().as_str()),
                            ),
                            q,
                        );
                        match p {
                            Talentprobe::Kampftechnik { .. } => {
                                probe = nicht_anwendbar(
                                    &format!("{prefix}.probe"),
                                    "Eigenschaftsprobe",
                                    "Kampftechnik verwendet AT/PA/FK.",
                                )
                            }
                            Talentprobe::Sprache {
                                komplexitaet: k, ..
                            }
                            | Talentprobe::Schrift {
                                komplexitaet: k, ..
                            } => {
                                komplexitaet = quelle(
                                    self.direkt(
                                        &format!("{prefix}.komplexitaet"),
                                        "Komplexität",
                                        Some(*k),
                                        &format!("katalog:fertigkeit:{}", d.id().as_str()),
                                    ),
                                    q,
                                );
                                if matches!(p, Talentprobe::Sprache { .. }) {
                                    let kultur = h
                                        .auswahlen
                                        .as_ref()
                                        .and_then(|a| a.kultur.as_ref())
                                        .and_then(referenz_id)
                                        .and_then(|id| self.paket.kataloge.kultur.get(id));
                                    let sprachrolle = kultur.map(|k| k.sprachwerte.iter().find(|s| matches!(&s.sprache, RegeldatenKatalogreferenz::Aufgeloest { id, .. } if Some(id)==referenz_id(&wert.katalog)))
                                        .map_or(Sprachrolle::Weitere, |s| s.rolle));
                                    rolle = self.berechnet(
                                        &format!("{prefix}.muttersprache"),
                                        "Sprachrolle",
                                        sprachrolle,
                                        &path,
                                    );
                                    if let Some(k) = kultur {
                                        rolle = quelle(rolle, &k.quelle);
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    Fertigkeitseintrag::Ritualkenntnis {
                        probe: Ritualkenntnisprobe::Ritualabhaengig { .. },
                        ..
                    } => {
                        probe = quelle(
                            self.direkt(
                                &format!("{prefix}.probe"),
                                "Probe",
                                Some(DruckprobeDto::Ritualabhaengig),
                                &path,
                            ),
                            d.quelle(),
                        );
                    }
                    _ => {}
                }
            }
            let mut taw = self.berechnet(
                &format!("{prefix}.wert"),
                "Fertigkeitswert",
                definition.map(|_| wert.endwert),
                &path,
            );
            let mut spalte = self.direkt(
                &format!("{prefix}.spalte"),
                "Steigerungsspalte",
                definition.map(|_| wert.steigerungsspalte),
                &path,
            );
            if let Some(d) = definition {
                taw = quelle(taw, d.quelle());
                spalte = quelle(spalte, d.quelle());
            }
            zeilen.push(DruckfertigkeitDto {
                id,
                gruppe,
                basis_talent: basis,
                name: self.katalog(
                    &format!("{prefix}.name"),
                    "Fertigkeit",
                    Some(&wert.katalog),
                    &path,
                ),
                wert: einheit(taw, Druckeinheit::Punkte),
                probe,
                spalte,
                behinderungsregel: be,
                komplexitaet,
                sprachrolle: rolle,
            });
        }
        zeilen.sort_by_key(|z| (z.gruppe, sortiername(feldname(&z.name)), z.id.clone()));
        zeilen
    }

    pub(super) fn merkmale(&self) -> Vec<DruckmerkmalDto> {
        let h = &self.nachweis.held;
        let mut ergebnis = Vec::new();
        for (art, werte, prefix) in [
            (Merkmalsart::Vorteil, &h.vorteile, "vorteile"),
            (Merkmalsart::Nachteil, &h.nachteile, "nachteile"),
        ] {
            for (n, w) in werte.iter().flatten().enumerate() {
                let d = referenz_id(&w.katalog).and_then(|id| self.paket.kataloge.merkmal.get(id));
                let mut auspraegung = w.auspraegung.clone();
                if d.is_some_and(|d| d.punktebereich.is_some()) {
                    let gleich =
                        |m: &&Merkmalswahl| referenz_id(&m.katalog) == referenz_id(&w.katalog);
                    if werte.iter().flatten().take(n).any(|m| gleich(&m)) {
                        continue;
                    }
                    let summe = werte
                        .iter()
                        .flatten()
                        .filter(gleich)
                        .filter_map(|m| match m.auspraegung {
                            Merkmalsauspraegung::Integer(n) => Some(n),
                            _ => None,
                        })
                        .fold(0_i32, i32::saturating_add);
                    auspraegung = Merkmalsauspraegung::Integer(summe);
                }
                ergebnis.push(DruckmerkmalDto {
                    id: w.instanz_id.as_str().into(),
                    name: self.katalog(
                        &format!("{prefix}.name"),
                        "Vor-/Nachteil",
                        Some(&w.katalog),
                        &format!("/{prefix}/{n}"),
                    ),
                    auspraegung,
                    art,
                    magisch: d.is_some_and(|d| d.marker.magisch),
                });
            }
        }
        ergebnis.sort_by_key(|z| {
            (
                matches!(z.art, Merkmalsart::Nachteil),
                sortiername(feldname(&z.name)),
                z.id.clone(),
            )
        });
        ergebnis
    }

    pub(super) fn sonderfertigkeiten(&self) -> Vec<DrucksonderfertigkeitDto> {
        let mut zeilen = Vec::new();
        for (n, s) in self
            .nachweis
            .held
            .sonderfertigkeiten
            .iter()
            .enumerate()
            .filter(|(_, s)| s.erworben)
        {
            let definition =
                referenz_id(&s.katalog).and_then(|id| self.paket.kataloge.sonderfertigkeit.get(id));
            let prefix = match definition.map(|d| d.kategorie) {
                Some(Sonderfertigkeitskategorie::Kampf) => "kampf-sf",
                Some(Sonderfertigkeitskategorie::Magisch) => "magische-sf",
                _ => "allgemeine-sf",
            };
            let variante = s
                .variante
                .as_ref()
                .map(|r| {
                    let d = definition
                        .and_then(|d| d.varianten.iter().find(|v| Some(&v.id) == referenz_id(r)));
                    let f = self.direkt(
                        &format!("{prefix}.variante"),
                        "Variante",
                        d.map(|v| v.anzeig_name.clone()),
                        &format!("/sonderfertigkeiten/{n}/variante"),
                    );
                    d.map_or_else(|| f.clone(), |d| quelle(f.clone(), &d.quelle))
                })
                .or_else(|| {
                    s.freie_auspraegung.as_ref().map(|text| {
                        self.direkt(
                            &format!("{prefix}.variante"),
                            "Benannte Ausprägung",
                            Some(text.clone()),
                            &format!("/sonderfertigkeiten/{n}/freie_auspraegung"),
                        )
                    })
                });
            zeilen.push(DrucksonderfertigkeitDto {
                id: s.instanz_id.as_str().into(),
                name: self.katalog(
                    &format!("{prefix}.name"),
                    "Sonderfertigkeit",
                    Some(&s.katalog),
                    &format!("/sonderfertigkeiten/{n}"),
                ),
                variante,
                kategorie: definition.map(|d| d.kategorie),
                einsetzbar: self.berechnet(
                    &format!("{prefix}.einsetzbar"),
                    "Einsetzbar",
                    Some(s.einsetzbar),
                    &format!("/sonderfertigkeiten/{n}"),
                ),
            });
        }
        zeilen.sort_by_key(|z| (sortiername(feldname(&z.name)), z.id.clone()));
        zeilen
    }

    pub(super) fn kampf(&self) -> Vec<DruckkampfzeileDto> {
        let h = &self.nachweis.held;
        let mut zeilen = Vec::new();
        for (n, k) in h.kampfwerte.iter().flatten().enumerate() {
            let path = format!("/kampfwerte/{n}");
            let talent = referenz_id(&k.talent).and_then(|id| {
                h.talente
                    .as_ref()
                    .and_then(|talente| talente.get(id))
                    .or_else(|| {
                        h.weitere_fertigkeiten.iter().find(|talent| {
                            talent.aktiviert && referenz_id(&talent.katalog) == Some(id)
                        })
                    })
            });
            let mut at = self.berechnet("talent-kampf.at", "Talent-AT", k.attacke, &path);
            let mut pa = self.berechnet("talent-kampf.pa", "Talent-PA", k.parade, &path);
            let mut fk = self.berechnet("talent-kampf.fk", "Talent-FK", k.fernkampf, &path);
            let mut at_anteil =
                self.direkt("talent-kampf.at-anteil", "AT-Anteil", k.at_anteil, &path);
            let mut pa_anteil =
                self.direkt("talent-kampf.pa-anteil", "PA-Anteil", k.pa_anteil, &path);
            if talent.is_none()
                || (k.modus == Kampfmodus::Nahkampf
                    && (k.at_anteil.is_none() || k.pa_anteil.is_none()))
            {
                for f in [&mut at, &mut pa, &mut fk] {
                    f.wert = DruckwertDto::Unbekannt {
                        grund: "Talentwert oder vollständige AT/PA-Verteilung fehlt.".into(),
                    };
                }
            }
            match k.modus {
                Kampfmodus::Nahkampf => {
                    fk = nicht_anwendbar("talent-kampf.fk", "Talent-FK", "Nahkampftechnik.")
                }
                Kampfmodus::Fernkampf => {
                    at = nicht_anwendbar("talent-kampf.at", "Talent-AT", "Fernkampftechnik.");
                    pa = nicht_anwendbar("talent-kampf.pa", "Talent-PA", "Fernkampftechnik.");
                }
                Kampfmodus::ReineAttacke => {
                    pa = nicht_anwendbar("talent-kampf.pa", "Talent-PA", "Reine Attacketechnik.");
                    fk = nicht_anwendbar("talent-kampf.fk", "Talent-FK", "Reine Attacketechnik.");
                }
            }
            if k.modus != Kampfmodus::Nahkampf {
                at_anteil = nicht_anwendbar(
                    "talent-kampf.at-anteil",
                    "AT-Anteil",
                    "Keine AT/PA-Verteilung.",
                );
                pa_anteil = nicht_anwendbar(
                    "talent-kampf.pa-anteil",
                    "PA-Anteil",
                    "Keine AT/PA-Verteilung.",
                );
            }
            zeilen.push(DruckkampfzeileDto {
                id: format!(
                    "kampf:{}:{n}",
                    referenz_id(&k.talent).map_or("ungeklaert", KatalogId::as_str)
                ),
                name: self.katalog("talent-kampf.name", "Kampftechnik", Some(&k.talent), &path),
                modus: k.modus,
                talentwert: self.berechnet(
                    "talent-kampf.wert",
                    "Talentwert",
                    talent.map(|t| t.endwert),
                    &path,
                ),
                at_anteil: einheit(at_anteil, Druckeinheit::Punkte),
                pa_anteil: einheit(pa_anteil, Druckeinheit::Punkte),
                attacke: einheit(at, Druckeinheit::Punkte),
                parade: einheit(pa, Druckeinheit::Punkte),
                fernkampf: einheit(fk, Druckeinheit::Punkte),
            });
        }
        zeilen.sort_by_key(|z| (sortiername(feldname(&z.name)), z.id.clone()));
        zeilen
    }
}
