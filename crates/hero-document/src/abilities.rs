use super::*;

fn mit_bezug(feld: &mut DruckfeldDto<String>, bezug: &str, pfad: String, quelle: &Quellenreferenz) {
    let (DruckwertDto::Bekannt { wert } | DruckwertDto::Vorlaeufig { wert, .. }) = &mut feld.wert
    else {
        return;
    };
    let text = bezug.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        return;
    }
    if let Some(position) = wert.rfind(" (Tiergestalt ") {
        wert.truncate(position);
    }
    *wert = format!("{wert} ({text})");
    feld.herkunft.push(DruckherkunftDto {
        pfad,
        quellen: vec![quelle.clone()],
    });
}

#[test]
fn schulbezug_behaelt_status_und_herkunft() {
    let quelle = Quellenreferenz {
        quelle_id: QuellenId::neu("beispiel").unwrap(),
        buchseiten: vec![],
        pdf_seiten: vec![],
        hinweis: None,
    };
    let mut name = feld(
        "zauber.name",
        "Zauber",
        Some("Form (Tiergestalt 2)".to_owned()),
        "/zauber/form",
        Nachweisstatus::Vorlaeufig(vec!["Hinweis".into()]),
    );
    let alt = name.clone();
    mit_bezug(&mut name, "   ", "/wahl".into(), &quelle);
    assert_eq!(name, alt);
    mit_bezug(&mut name, "  Roter  Fuchs  ", "/wahl".into(), &quelle);
    assert_eq!(
        name.wert,
        DruckwertDto::Vorlaeufig {
            wert: "Form (Roter Fuchs)".to_owned(),
            hinweise: vec!["Hinweis".into()]
        }
    );
    assert_eq!(name.herkunft[0], alt.herkunft[0]);
    assert_eq!(name.herkunft[1].pfad, "/wahl");
    assert_eq!(name.herkunft[1].quellen, std::slice::from_ref(&quelle));
    name.wert = DruckwertDto::Unbekannt {
        grund: "Quelle fehlt".into(),
    };
    let unbekannt = name.clone();
    mit_bezug(&mut name, "Wolf", "/wahl".into(), &quelle);
    assert_eq!(name, unbekannt);
}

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
                                    rolle = self.berechnet(
                                        &format!("{prefix}.muttersprache"),
                                        "Sprachrolle",
                                        kultursprachrolle(h, self.paket, d.id()),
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

    pub(super) fn zauber(&self) -> Option<Vec<DruckzauberDto>> {
        let held = &self.nachweis.held;
        let ausbildung = historische_ausbildung_im_pfad(held, self.paket);
        let schulwahl = ausbildung.and_then(|(profil, regel)| {
            let zeit = held
                .ausbildungszeit
                .as_ref()
                .filter(|z| z.profil == profil.id)?;
            Some((
                regel.wandelschule.as_ref()?,
                zeit.wandelschule.as_ref()?,
                &profil.quelle,
            ))
        });
        let einzelne_form = ausbildung.and_then(|(profil, regel)| {
            let zeit = held
                .ausbildungszeit
                .as_ref()
                .filter(|z| z.profil == profil.id)?;
            let art = zeit.aufnahme.as_ref()?.tierart.as_deref()?.trim();
            let RegeldatenKatalogreferenz::Aufgeloest { id, .. } =
                &regel.aktive_tiergestalt(held, &zeit.zusatzzauber)?.zauber
            else {
                return None;
            };
            Some((id, art, &profil.quelle))
        });
        let schulquelle = ausbildung.map(|(profil, _)| &profil.quelle);
        let mut zeilen = Vec::new();
        for (id, z) in held.zauber.iter().flatten().filter(|(_, z)| z.aktiviert) {
            let path = format!("/zauber/{}", id.as_str());
            let definition = self.paket.kataloge.zauber.get(id);
            let probe = definition.and_then(|s| s.eigenschaftsprobe).map(|p| {
                p.map(|e| {
                    use Zauberprobeneigenschaft::*;
                    match e {
                        Mu => "MU",
                        Kl => "KL",
                        In => "IN",
                        Ch => "CH",
                        Ff => "FF",
                        Ge => "GE",
                        Ko => "KO",
                        Kk => "KK",
                        GesteigerteEigenschaft => "Ziel-Eigenschaft",
                    }
                })
                .join("/")
            });
            let mut probe = self.direkt("zauber.probe", "Zauberprobe", probe, &path);
            let mut wert =
                self.berechnet("zauber.wert", "ZfW", definition.map(|_| z.endwert), &path);
            let mut spalte = self.berechnet(
                "zauber.spalte",
                "Lernspalte",
                definition.map(|_| z.effektive_steigerungsspalte),
                &path,
            );
            if let Some(s) = definition {
                probe = quelle(probe, &s.quelle);
                wert = quelle(wert, &s.quelle);
                spalte = quelle(spalte, &s.quelle);
            }
            let mut name = self.katalog("zauber.name", "Zauber", Some(&z.katalog), &path);
            if let Some((schule, wahl, quelle)) = schulwahl {
                let passende_form = |r: &RegeldatenKatalogreferenz| {
                    matches!(r, RegeldatenKatalogreferenz::Aufgeloest {
                        katalogart: Katalogart::Zauber, id: form
                    } if form == id)
                };
                if let Some(i) = schule.formen.iter().position(passende_form) {
                    mit_bezug(
                        &mut name,
                        &wahl.tierarten[i],
                        format!("/ausbildungszeit/wandelschule/tierarten/{i}"),
                        quelle,
                    );
                }
            } else if let Some((_, art, quelle)) = einzelne_form.filter(|(form, _, _)| *form == id)
            {
                mit_bezug(
                    &mut name,
                    art,
                    "/ausbildungszeit/aufnahme/tierart".into(),
                    quelle,
                );
            } else if let Some(beleg) = schulquelle
                .filter(|_| heldenprogramm_rule_engine::im_selbststudium(held, self.paket, id))
            {
                mit_bezug(
                    &mut name,
                    "Selbststudium",
                    "/auswahlen/profession".into(),
                    beleg,
                );
                spalte = quelle(spalte, beleg);
            }
            zeilen.push(DruckzauberDto {
                id: format!("zauber:{}", id.as_str()),
                hauszauber: z.hauszauber,
                name,
                repraesentation: self.katalog(
                    "zauber.repraesentation",
                    "Repräsentation",
                    Some(&z.repraesentation),
                    &path,
                ),
                probe,
                spalte,
                wert: einheit(wert, Druckeinheit::Punkte),
            });
        }
        zeilen.sort_by_key(|z| (!z.hauszauber, sortiername(feldname(&z.name)), z.id.clone()));
        (!zeilen.is_empty()).then_some(zeilen)
    }

    fn schulnachteil(
        &self,
        gesucht: &KatalogId,
    ) -> Option<(String, &'static str, &Quellenreferenz)> {
        let h = &self.nachweis.held;
        let (profil, regel) = historische_ausbildung_im_pfad(h, self.paket)?;
        if let Some(text) = regel
            .regulaere_lehre
            .as_ref()
            .and_then(|l| l.merkmalszusatz.as_ref()?.get(gesucht))
            .filter(|_| {
                profil.operationen.iter().any(|op| {
                    matches!(op, heldenprogramm_contracts::Paketoperation::ReferenzHinzufuegen {
                ziel: heldenprogramm_contracts::Sammlungsziel::Nachteile,
                referenz: RegeldatenKatalogreferenz::Aufgeloest { id, .. },
            } if id == gesucht)
                })
            })
        {
            return Some((text.clone(), "/auswahlen/profession", &profil.quelle));
        }
        if let Some(liste) = regel.verpflichtungswahl() {
            if gesucht.as_str() == "verpflichtungen" {
                let wahl = h
                    .ausbildungszeit
                    .as_ref()
                    .filter(|z| z.profil == profil.id)?
                    .aufnahme
                    .as_ref()?
                    .verpflichtung
                    .as_ref()?;
                return liste.contains(wahl).then(|| {
                    (
                        wahl.clone(),
                        "/ausbildungszeit/aufnahme/verpflichtung",
                        &profil.quelle,
                    )
                });
            }
        }
        let bindung = regel.schulordnung.as_ref().and_then(|s| {
            [
                (&s.prinzipientreue, s.prinzipien.as_str()),
                (&s.verpflichtungen, s.gegenueber.as_str()),
            ]
            .into_iter()
            .find(|(merkmal, _)| {
                matches!(merkmal,
                RegeldatenKatalogreferenz::Aufgeloest {id, ..} if id == gesucht)
            })
        });
        let fest = bindung
            .or_else(|| {
                let k = regel.regulaere_lehre.as_ref()?.kodex.as_ref()?;
                matches!(&k.prinzipientreue, RegeldatenKatalogreferenz::Aufgeloest { id, .. } if id == gesucht)
                    .then_some((&k.prinzipientreue, k.prinzipien.as_str()))
            })
            .or_else(|| regel.regulaere_lehre.as_ref().and_then(|s| Some((s.verpflichtungen.as_ref()?,s.gegenueber.as_deref()?))))
            .or_else(|| {
                let o = regel.wandelschule.as_ref()?.ordnung.as_ref()?;
                matches!(&o.verpflichtungen, RegeldatenKatalogreferenz::Aufgeloest {id, ..} if id == gesucht)
                    .then_some((&o.verpflichtungen, o.gegenueber.as_str()))
            })
            .or_else(|| {
                regel
                    .schmerzschule
                    .as_ref()
                    .map(|s| (&s.gesuchter_nachteil, s.gebiet.as_str()))
            })
            .or_else(|| {
                regel
                    .gemeinsame_lehre
                    .as_ref()
                    .map(|s| (&s.verpflichtungen, s.gegenueber.as_str()))
            })
            .or_else(|| {
                regel
                    .elementarschule
                    .as_ref()
                    .map(|s| (&s.verpflichtungen, s.gegenueber.as_str()))
            })
            .or_else(|| {
                regel
                    .konzil
                    .as_ref()
                    .map(|s| (&s.prinzipientreue, s.prinzipien.as_str()))
            });
        let (id, bezug, pfad) = if let Some((merkmal, bezug)) = fest {
            let RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Merkmal,
                id,
            } = merkmal
            else {
                return None;
            };
            (id, bezug, "/auswahlen/profession")
        } else {
            let zeit = h
                .ausbildungszeit
                .as_ref()
                .filter(|z| z.profil == profil.id)?;
            let wahl = zeit.wandelschule.as_ref()?;
            let schule = regel.wandelschule.as_ref()?;
            let id = wahl.nachteil.as_ref()?;
            let eintrag = schule.nachteile.iter().find(|n| {
                matches!(&n.merkmal, RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Merkmal, id: merkmal
                } if merkmal == id)
            })?;
            (
                id,
                eintrag.bezug.as_str(),
                "/ausbildungszeit/wandelschule/nachteil",
            )
        };
        if id != gesucht {
            return None;
        }
        // Freie Zusatzpunkte können in der gruppierten Zeile zuerst stehen.
        h.nachteile
            .iter()
            .flatten()
            .any(|m| {
                m.automatisch
                    && m.herkunft == Merkmalsherkunft::Profession
                    && referenz_id(&m.katalog) == Some(id)
            })
            .then(|| {
                let zusatz = regel
                    .regulaere_lehre
                    .as_ref()
                    .and_then(|l| l.aufnahme.as_ref())
                    .filter(|_| {
                        h.ausbildungszeit.as_ref().is_some_and(|t| {
                            t.profil == profil.id
                                && t.aufnahme.as_ref().is_some_and(|wahl| wahl.zusatzbindung)
                        })
                    })
                    .and_then(|o| o.zusatzbindung.as_deref());
                match zusatz {
                    Some(bindung) => (
                        format!("{bezug} sowie {bindung}"),
                        "/ausbildungszeit/aufnahme/zusatzbindung",
                        &profil.quelle,
                    ),
                    None => (bezug.to_owned(), pfad, &profil.quelle),
                }
            })
    }

    pub(super) fn merkmale(&self) -> Vec<DruckmerkmalDto> {
        let h = &self.nachweis.held;
        let abloesung = h
            .vorteile
            .iter()
            .flatten()
            .find(|m| {
                !m.automatisch
                    && m.voraussetzungen_erfuellt
                    && referenz_id(&m.katalog)
                        .is_some_and(|id| id.as_str() == "ausbildungsschulden-abloesen")
            })
            .map(|m| m.gp_wert_effektiv);
        let schulprofil =
            historische_ausbildung_im_pfad(h, self.paket).and_then(|(profil, regel)| {
                if regel.konzil.is_some() {
                    return Some(profil);
                }
                // Eine Schule kann selbst Abschlussprofil oder die
                // gemeinsame Basis mehrerer Zweige sein.
                regel.regulaere_lehre.as_ref()?;
                match profil.basisreferenz.as_ref()? {
                    RegeldatenKatalogreferenz::Aufgeloest {
                        katalogart: Katalogart::Profession,
                        ..
                    } => Some(profil),
                    RegeldatenKatalogreferenz::Aufgeloest {
                        katalogart: Katalogart::Professionsvariante,
                        id,
                    } => self.paket.kataloge.professionsvariante.get(id),
                    _ => None,
                }
            });
        // Getrennte Lebensbereiche sind eigene Zeilen. Die Instanz bestimmt
        // den Bezug auch bei anderer Reihenfolge und gleichem Punktwert.
        let bereich = |w: &Merkmalswahl| {
            let profil = schulprofil?;
            if !w.automatisch || w.herkunft != Merkmalsherkunft::Profession {
                return None;
            }
            let id = referenz_id(&w.katalog)?;
            let name = &self.paket.kataloge.merkmal.get(id)?.anzeig_name;
            profil.operationen.iter().find_map(|op| {
                let Paketoperation::MerkmalVergeben { definition } = op else {
                    return None;
                };
                let instanz = format!(
                    "auto-punkte:professionsvariante:{}:{}",
                    profil.id.as_str(),
                    definition.id.as_str()
                );
                if w.instanz_id.as_str() != instanz {
                    return None;
                }
                let zusatz = definition.beschreibung.strip_prefix(name)?.trim();
                let bezug = if zusatz.starts_with("gegen ") {
                    zusatz
                } else {
                    zusatz.strip_prefix('(')?.strip_suffix(')')?
                };
                Some((bezug, &definition.quelle))
            })
        };
        let mut ergebnis = Vec::new();
        for (art, werte, prefix) in [
            (Merkmalsart::Vorteil, &h.vorteile, "vorteile"),
            (Merkmalsart::Nachteil, &h.nachteile, "nachteile"),
        ] {
            for (n, w) in werte.iter().flatten().enumerate() {
                let d = referenz_id(&w.katalog).and_then(|id| self.paket.kataloge.merkmal.get(id));
                let mut auspraegung = w.auspraegung.clone();
                let schulbereich = bereich(w);
                let mut restschuld = None;
                if let (Some(gp), Some(def)) = (abloesung, d) {
                    if def.id.as_str() == "ausbildungsschulden-abloesen" {
                        continue;
                    }
                    if w.automatisch
                        && w.herkunft == Merkmalsherkunft::Profession
                        && matches!(
                            def.id.as_str(),
                            "schulden-500-dukaten"
                                | "schulden-1000-dukaten"
                                | "schulden-1500-dukaten"
                        )
                    {
                        let rest = w.gp_wert_effektiv - gp;
                        if rest == 0 {
                            continue;
                        }
                        restschuld = Some(rest * 100);
                    }
                }
                if schulbereich.is_none() && d.is_some_and(|d| d.punktebereich.is_some()) {
                    let gleich = |m: &&Merkmalswahl| {
                        referenz_id(&m.katalog) == referenz_id(&w.katalog) && bereich(m).is_none()
                    };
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
                let mut name = self.katalog(
                    &format!("{prefix}.name"),
                    "Vor-/Nachteil",
                    Some(&w.katalog),
                    &format!("/{prefix}/{n}"),
                );
                if let Some(grenze) =
                    d.and_then(|m| heldenprogramm_rule_engine::erschoepfungsschwelle(h, w, m))
                {
                    if let DruckwertDto::Bekannt { wert } | DruckwertDto::Vorlaeufig { wert, .. } =
                        &mut name.wert
                    {
                        wert.push_str(&format!(" (Erschöpfungsschwelle {grenze})"));
                    }
                }
                if let Some(rest) = restschuld {
                    if let DruckwertDto::Bekannt { wert } | DruckwertDto::Vorlaeufig { wert, .. } =
                        &mut name.wert
                    {
                        *wert = format!("Schulden ({rest} Dukaten)");
                    }
                }
                if art == Merkmalsart::Nachteil {
                    if let Some((bezug, pfad, quelle)) =
                        referenz_id(&w.katalog).and_then(|id| self.schulnachteil(id))
                    {
                        mit_bezug(&mut name, &bezug, pfad.into(), quelle);
                    }
                }
                if let Some((bezug, quelle)) = schulbereich {
                    mit_bezug(
                        &mut name,
                        bezug,
                        "/auswahlen/professionsvarianten".into(),
                        quelle,
                    );
                }
                if referenz_id(&w.katalog).is_some_and(|id| id.as_str() == "meisterhandwerk") {
                    if let Merkmalsauspraegung::Spezialisierung(text) = &mut auspraegung {
                        *text = text
                            .lines()
                            .map(|n| {
                                KatalogId::neu(n)
                                    .ok()
                                    .and_then(|id| self.paket.referenzindex.fertigkeit.get(&id))
                                    .map_or(n, |t| t.anzeig_name.as_str())
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
                    }
                }
                if w.voraussetzungen_erfuellt && d.is_some_and(|m| m.vereinbarte_gp().is_some()) {
                    if let Merkmalsauspraegung::Spezialisierung(text) = &mut auspraegung {
                        if let Some((_, beschreibung)) = text.trim().split_once(char::is_whitespace)
                        {
                            *text = format!("{} GP · {}", w.gp_wert_effektiv, beschreibung.trim());
                        }
                    }
                }
                ergebnis.push(DruckmerkmalDto {
                    id: w.instanz_id.as_str().into(),
                    name,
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
