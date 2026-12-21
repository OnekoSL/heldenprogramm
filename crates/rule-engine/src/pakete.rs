use super::*;

/// Ab Ursprungsschema 32 werden einzelne automatische Rassenmerkmale vor der
/// Vergabe geändert. Dieselbe Auswahl muss schon für den Magiestatus gelten.
pub(super) fn rassenmerkmale<'a>(
    paket: &'a Regelpaket,
    rasse: &'a Rasseneintrag,
    auswahl: &Auswahlen,
) -> Option<[Vec<&'a RegeldatenKatalogreferenz>; 2]> {
    if paket.manifest.schema_version.wert() < 32 || auswahl.rassenvarianten.is_empty() {
        return None;
    }
    let mut varianten = auswahl
        .rassenvarianten
        .iter()
        .filter_map(|referenz| {
            let id = heldenreferenz_id(referenz)?;
            let eintrag = paket.kataloge.rassenvariante.get(id)?;
            let schema = paket
                .referenzindex
                .rassenvariante
                .get(id)?
                .ursprungs_schema_version?
                .wert();
            (schema >= 30
                && eintrag.basis_id == rasse.id
                && heldenreferenz_aus_index(paket, Katalogart::Rassenvariante, id).as_ref()
                    == Some(referenz))
            .then_some((eintrag, schema))
        })
        .collect::<Vec<_>>();
    if !varianten.iter().any(|(_, schema)| *schema >= 32) {
        return None;
    }
    varianten.sort_by_key(|(variante, _)| &variante.id);
    let mut vorteile = rasse.automatische_vorteile.iter().collect::<Vec<_>>();
    let mut nachteile = rasse.automatische_nachteile.iter().collect::<Vec<_>>();
    for (variante, schema) in varianten {
        for operation in &variante.operationen {
            let ziel = match operation {
                Paketoperation::SammlungErsetzen { ziel, .. } => ziel,
                Paketoperation::ReferenzHinzufuegen { ziel, .. }
                | Paketoperation::ReferenzEntfernen { ziel, .. }
                    if schema >= 32 =>
                {
                    ziel
                }
                _ => continue,
            };
            let merkmale = match ziel {
                Sammlungsziel::Vorteile => &mut vorteile,
                Sammlungsziel::Nachteile => &mut nachteile,
                _ => continue,
            };
            match operation {
                // Offene Variantenreferenzen meldet die allgemeine Prüfung der
                // Paketoperation. Sie sind keine binären Vergaben.
                Paketoperation::SammlungErsetzen { referenzen, .. } => {
                    merkmale.clear();
                    merkmale.extend(
                        referenzen
                            .iter()
                            .filter(|r| regeldatenreferenz_id(r).is_some()),
                    );
                }
                Paketoperation::ReferenzHinzufuegen { referenz, .. }
                    if regeldatenreferenz_id(referenz).is_some() =>
                {
                    merkmale.push(referenz)
                }
                Paketoperation::ReferenzEntfernen { referenz, .. } => {
                    merkmale.retain(|eintrag| *eintrag != referenz);
                }
                _ => {}
            }
        }
    }
    Some([vorteile, nachteile])
}

impl Auswertung {
    pub(super) fn werte_pakete_aus(&mut self, paket: &Regelpaket) -> Result<(), Regelenginefehler> {
        let Some(auswahlen) = self.held.auswahlen.clone() else {
            self.fehler(
                RASSE_REGEL,
                "AUSWAHL_FEHLT",
                "/auswahlen",
                "Rasse, Kultur und Profession sind noch nicht gewählt.",
            );
            return Ok(());
        };

        let mut eigenschaftsmods: BTreeMap<Eigenschaft, Vec<Wertbeitrag>> = BTreeMap::new();
        let mut operationen: Vec<(Paketoperation, String, Quellenreferenz, Katalogart)> =
            Vec::new();
        let mut so_minimum = 0;
        let mut professionsmaximum = None;
        let mut so_maxima = Vec::new();
        let mut rassenbasis_kosten = 0;
        let mut rassenmerkmale_aufgeloest = false;
        let mut professionsbasis_kosten = 0;

        if let Some(id) = self.pruefe_auswahlreferenz(
            auswahlen.rasse.as_ref(),
            Katalogart::Rasse,
            paket,
            "/auswahlen/rasse",
            RASSE_REGEL,
        ) {
            if let Some(eintrag) = paket.kataloge.rasse.get(&id) {
                rassenbasis_kosten = i32::from(eintrag.kosten.effektive_gp);
                self.gp_paketbuchung(
                    RASSE_REGEL,
                    &eintrag.id,
                    -rassenbasis_kosten,
                    "rasse",
                    &eintrag.quelle,
                );
                for (eigenschaft, wert) in &eintrag.eigenschaftsmodifikatoren {
                    fuege_eigenschaftsmodifikation_hinzu(
                        &mut eigenschaftsmods,
                        *eigenschaft,
                        i32::from(*wert),
                        Wertbeitragsart::Rasse,
                        &eintrag.id,
                        &eintrag.quelle,
                    )?;
                }
                for (id, wert) in &eintrag.grundwertmodifikatoren {
                    *self
                        .grundwert_modifikatoren
                        .entry(id.as_str().to_owned())
                        .or_default() += i32::from(*wert);
                }
                for (id, wert) in &eintrag.talentmodifikatoren {
                    *self.talentmodifikatoren.entry(id.clone()).or_default() += i32::from(*wert);
                }
                if let Some([vorteile, nachteile]) = rassenmerkmale(paket, eintrag, &auswahlen) {
                    rassenmerkmale_aufgeloest = true;
                    for (als_vorteil, merkmale) in [(true, vorteile), (false, nachteile)] {
                        for referenz in merkmale {
                            if matches!(referenz, RegeldatenKatalogreferenz::Ausstehend { .. }) {
                                self.pruefe_regeldatenreferenzen(
                                    std::iter::once(referenz),
                                    paket,
                                    MERKMAL_REGEL,
                                    "/auswahlen",
                                );
                                continue;
                            }
                            self.vergebe_binaeres_paketmerkmal(
                                referenz,
                                paket,
                                Merkmalsherkunft::Rasse,
                                als_vorteil,
                            );
                        }
                    }
                } else {
                    for (als_vorteil, merkmale) in [
                        (true, &eintrag.automatische_vorteile),
                        (false, &eintrag.automatische_nachteile),
                    ] {
                        self.uebernehme_automatische_merkmale(
                            merkmale,
                            Merkmalsherkunft::Rasse,
                            paket,
                            als_vorteil,
                        );
                    }
                }
                self.pruefe_regeldatenreferenzen(
                    eintrag
                        .sonderfertigkeiten
                        .iter()
                        .chain(eintrag.verbilligte_sonderfertigkeiten.iter()),
                    paket,
                    RASSE_REGEL,
                    "/auswahlen/rasse",
                );
                for regel in &eintrag.besonderheiten {
                    let kontext = self.kontext(paket);
                    match pruefe_bedingung(&regel.wenn, &kontext) {
                        Ok(true) => {
                            operationen.extend(regel.dann.iter().cloned().map(|operation| {
                                (
                                    operation,
                                    eintrag.id.as_str().to_owned(),
                                    regel.quelle.clone(),
                                    Katalogart::Rasse,
                                )
                            }))
                        }
                        Ok(false) => {
                            operationen.extend(regel.sonst.iter().cloned().map(|operation| {
                                (
                                    operation,
                                    eintrag.id.as_str().to_owned(),
                                    regel.quelle.clone(),
                                    Katalogart::Rasse,
                                )
                            }))
                        }
                        Err(fehler) => {
                            self.ausdrucksfehler(RASSE_REGEL, "/auswahlen/rasse", fehler)
                        }
                    }
                }
            }
        }

        let mut rassenvarianten = auswahlen.rassenvarianten.clone();
        rassenvarianten.sort_by_key(referenz_sortierschluessel);
        for (ordinal, referenz) in rassenvarianten.iter().enumerate() {
            if let Some(id) = self.pruefe_auswahlreferenz(
                Some(referenz),
                Katalogart::Rassenvariante,
                paket,
                &format!("/auswahlen/rassenvarianten/{ordinal}"),
                RASSE_REGEL,
            ) {
                if let Some(variante) = paket.kataloge.rassenvariante.get(&id) {
                    if auswahlen.rasse.as_ref().and_then(heldenreferenz_id)
                        != Some(&variante.basis_id)
                    {
                        self.fehler(
                            RASSE_REGEL,
                            "RASSENVARIANTE_UNVEREINBAR",
                            "/auswahlen/rassenvarianten",
                            "Die Rassenvariante gehört nicht zur gewählten Rasse.",
                        );
                        continue;
                    }
                    // Erst Schema 30 wertet ersetzende binäre Rassenmerkmale aus.
                    // Alte Pakete behalten ihre bisherige Auswertung.
                    if !rassenmerkmale_aufgeloest
                        && paket.manifest.schema_version.wert() >= 30
                        && paket
                            .referenzindex
                            .rassenvariante
                            .get(&id)
                            .and_then(|i| i.ursprungs_schema_version)
                            .is_some_and(|v| v.wert() >= 30)
                    {
                        for operation in &variante.operationen {
                            if let Paketoperation::SammlungErsetzen { ziel, referenzen } = operation
                            {
                                let als_vorteil = match ziel {
                                    Sammlungsziel::Vorteile => true,
                                    Sammlungsziel::Nachteile => false,
                                    _ => continue,
                                };
                                let merkmale = if als_vorteil {
                                    &mut self.held.vorteile
                                } else {
                                    &mut self.held.nachteile
                                };
                                if let Some(merkmale) = merkmale {
                                    merkmale.retain(|m| {
                                        m.herkunft != Merkmalsherkunft::Rasse || !m.automatisch
                                    });
                                }
                                for referenz in referenzen {
                                    self.vergebe_binaeres_paketmerkmal(
                                        referenz,
                                        paket,
                                        Merkmalsherkunft::Rasse,
                                        als_vorteil,
                                    );
                                }
                            }
                        }
                    }
                    let variantenpreis = match variante.kostenart {
                        Kostenart::Aufschlag => i32::from(variante.gp_angabe),
                        Kostenart::Gesamt => {
                            if rassenbasis_kosten != 0 {
                                self.gp_paketbuchung(
                                    RASSE_REGEL,
                                    &variante.basis_id,
                                    rassenbasis_kosten,
                                    "rassenbasis-ersetzt",
                                    &variante.quelle,
                                );
                            }
                            rassenbasis_kosten = 0;
                            i32::from(variante.effektive_gp)
                        }
                        Kostenart::Profilabhaengig => i32::from(variante.effektive_gp),
                    };
                    self.gp_paketbuchung(
                        RASSE_REGEL,
                        &variante.id,
                        -variantenpreis,
                        "rassenvariante",
                        &variante.quelle,
                    );
                    operationen.extend(variante.operationen.iter().cloned().map(|operation| {
                        (
                            operation,
                            variante.id.as_str().to_owned(),
                            variante.quelle.clone(),
                            Katalogart::Rassenvariante,
                        )
                    }));
                }
            }
        }

        if let Some(id) = self.pruefe_auswahlreferenz(
            auswahlen.kultur.as_ref(),
            Katalogart::Kultur,
            paket,
            "/auswahlen/kultur",
            KULTUR_REGEL,
        ) {
            if let Some(eintrag) = paket.kataloge.kultur.get(&id) {
                let gp = match (&eintrag.gp_kosten, self.held.geschlecht) {
                    (GpKosten::Fest { wert }, _) => Some(*wert),
                    (
                        GpKosten::Geschlechtsabhaengig { weiblich, .. },
                        Some(Geschlecht::Weiblich),
                    ) => Some(*weiblich),
                    (
                        GpKosten::Geschlechtsabhaengig { maennlich, .. },
                        Some(Geschlecht::Maennlich),
                    ) => Some(*maennlich),
                    (GpKosten::Geschlechtsabhaengig { divers, .. }, Some(Geschlecht::Divers)) => {
                        Some(*divers)
                    }
                    (GpKosten::Geschlechtsabhaengig { .. }, None) => None,
                };
                if let Some(gp) = gp {
                    self.gp_paketbuchung(
                        KULTUR_REGEL,
                        &eintrag.id,
                        -i32::from(gp),
                        "kultur",
                        &eintrag.quelle,
                    );
                } else {
                    self.fehler(
                        KULTUR_REGEL,
                        "GESCHLECHT_FEHLT",
                        "/geschlecht",
                        "Für die Kulturkosten fehlt die Geschlechtswahl.",
                    );
                }
                if let Some(maximum) = eintrag.so_maximum {
                    so_maxima.push(i32::from(maximum));
                }
                operationen.extend(eintrag.modifikationen.iter().cloned().map(|operation| {
                    (
                        operation,
                        eintrag.id.as_str().to_owned(),
                        eintrag.quelle.clone(),
                        Katalogart::Kultur,
                    )
                }));
                self.uebernehme_automatische_merkmale(
                    &eintrag.automatische_merkmale,
                    Merkmalsherkunft::Kultur,
                    paket,
                    true,
                );
                operationen.extend(self.kontextoperationen(
                    &eintrag.kontextregeln,
                    &eintrag.id,
                    Katalogart::Kultur,
                    paket,
                ));
            }
        }

        let mut kulturvarianten = auswahlen.kulturvarianten.clone();
        kulturvarianten.sort_by_key(referenz_sortierschluessel);
        let wirksame_kulturwahl = kulturvarianten::wirksame_auswahl(&self.held, paket);
        for (ordinal, referenz) in kulturvarianten.iter().enumerate() {
            if let Some(id) = self.pruefe_auswahlreferenz(
                Some(referenz),
                Katalogart::Kulturvariante,
                paket,
                &format!("/auswahlen/kulturvarianten/{ordinal}"),
                KULTUR_REGEL,
            ) {
                if let Some(variante) = paket.kataloge.kulturvariante.get(&id) {
                    if variante.kombinationsstatus == Kombinationsstatus::Spielleiterentscheid {
                        self.freigabe(
                            KULTUR_REGEL,
                            "KULTURVARIANTE_SL_FREIGABE",
                            &format!("/auswahlen/kulturvarianten/{ordinal}"),
                            "Diese Kulturvariantenkombination benötigt eine Spielleiterfreigabe.",
                        );
                    }
                    let ergebnisse = {
                        let kontext = self.kontext(paket);
                        variante
                            .voraussetzungen
                            .iter()
                            .map(|bedingung| pruefe_bedingung(bedingung, &kontext))
                            .collect::<Vec<_>>()
                    };
                    let voraussetzungen_erfuellt = ergebnisse.iter().all(|r| *r == Ok(true));
                    for ergebnis in ergebnisse {
                        match ergebnis {
                            Ok(true) => {}
                            Ok(false) => self.fehler(
                                KULTUR_REGEL,
                                "KULTURVARIANTE_VORAUSSETZUNG_FEHLT",
                                &format!("/auswahlen/kulturvarianten/{ordinal}"),
                                "Eine Voraussetzung der Kulturvariante ist nicht erfüllt.",
                            ),
                            Err(fehler) => self.ausdrucksfehler(
                                KULTUR_REGEL,
                                &format!("/auswahlen/kulturvarianten/{ordinal}"),
                                fehler,
                            ),
                        }
                    }
                    if kulturvarianten::gepruefte_kulturvariante(paket, &id)
                        && !wirksame_kulturwahl.contains(&(Katalogart::Kulturvariante, id.clone()))
                    {
                        if voraussetzungen_erfuellt {
                            self.fehler(
                                KULTUR_REGEL,
                                "KULTURVARIANTE_UNGUELTIG",
                                &format!("/auswahlen/kulturvarianten/{ordinal}"),
                                "Diese Kulturvariante passt nicht zum aktiven Kulturpfad oder zur Auswahlgruppe.",
                            );
                        }
                        continue;
                    }
                    self.gp_paketbuchung(
                        KULTUR_REGEL,
                        &variante.id,
                        -i32::from(variante.gp_aufschlag),
                        "kulturvariante",
                        &variante.quelle,
                    );
                    operationen.extend(variante.operationen.iter().cloned().map(|operation| {
                        (
                            operation,
                            variante.id.as_str().to_owned(),
                            variante.quelle.clone(),
                            Katalogart::Kulturvariante,
                        )
                    }));
                }
            }
        }

        if let Some(id) = self.pruefe_auswahlreferenz(
            auswahlen.profession.as_ref(),
            Katalogart::Profession,
            paket,
            "/auswahlen/profession",
            PROFESSION_REGEL,
        ) {
            if let Some(eintrag) = paket.kataloge.profession.get(&id) {
                if let GpAngabe::Fest { wert } = eintrag.gp_angabe {
                    professionsbasis_kosten = i32::from(wert);
                    self.gp_paketbuchung(
                        PROFESSION_REGEL,
                        &eintrag.id,
                        -i32::from(wert),
                        "profession",
                        &eintrag.quelle,
                    );
                }
                if let Some(rahmen) = &eintrag.so_rahmen {
                    so_minimum = i32::from(rahmen.von);
                    professionsmaximum = Some(i32::from(rahmen.bis));
                }
                operationen.extend(eintrag.operationen.iter().cloned().map(|operation| {
                    (
                        operation,
                        eintrag.id.as_str().to_owned(),
                        eintrag.quelle.clone(),
                        Katalogart::Profession,
                    )
                }));
                operationen.extend(self.kontextoperationen(
                    &eintrag.kontextregeln,
                    &eintrag.id,
                    Katalogart::Profession,
                    paket,
                ));
                self.pruefe_magie_liturgie_ritualpakete(eintrag, paket);
            }
        }

        let professionsvarianten =
            professionspfad::sortierte_professionsvarianten(&auswahlen.professionsvarianten, paket);
        let mut pfadkosten = BTreeMap::new();
        if let Some(id) = auswahlen.profession.as_ref().and_then(heldenreferenz_id) {
            pfadkosten.insert(id.clone(), professionsbasis_kosten);
        }
        for (ordinal, referenz) in professionsvarianten.iter().enumerate() {
            if let Some(id) = self.pruefe_auswahlreferenz(
                Some(referenz),
                Katalogart::Professionsvariante,
                paket,
                &format!("/auswahlen/professionsvarianten/{ordinal}"),
                PROFESSION_REGEL,
            ) {
                if let Some(variante) = paket.kataloge.professionsvariante.get(&id) {
                    if let GpAngabe::Fest { wert } = variante.gp_angabe {
                        let preis = match variante.kostenart {
                            Kostenart::Aufschlag => i32::from(wert),
                            Kostenart::Gesamt => {
                                let elternkosten = professionspaketpfad(
                                    paket,
                                    Katalogart::Professionsvariante,
                                    &id,
                                )
                                .unwrap_or_default()
                                .into_iter()
                                .filter(|(_, eltern)| *eltern != id)
                                .map(|(_, eltern)| pfadkosten.insert(eltern, 0).unwrap_or(0))
                                .sum::<i32>();
                                if elternkosten != 0 {
                                    self.gp_paketbuchung(
                                        PROFESSION_REGEL,
                                        &variante.id,
                                        elternkosten,
                                        "professionsbasis-ersetzt",
                                        &variante.quelle,
                                    );
                                }
                                i32::from(wert)
                            }
                            Kostenart::Profilabhaengig => i32::from(wert),
                        };
                        pfadkosten.insert(id.clone(), preis);
                        self.gp_paketbuchung(
                            PROFESSION_REGEL,
                            &variante.id,
                            -preis,
                            "professionsvariante",
                            &variante.quelle,
                        );
                    }
                    if let Some(rahmen) = &variante.so_rahmen {
                        so_minimum = i32::from(rahmen.von);
                        professionsmaximum = Some(i32::from(rahmen.bis));
                    }
                    operationen.extend(variante.operationen.iter().cloned().map(|operation| {
                        (
                            operation,
                            variante.id.as_str().to_owned(),
                            variante.quelle.clone(),
                            Katalogart::Professionsvariante,
                        )
                    }));
                    operationen.extend(self.kontextoperationen(
                        &variante.kontextregeln,
                        &variante.id,
                        Katalogart::Professionsvariante,
                        paket,
                    ));
                    self.pruefe_magie_liturgie_ritualpakete(variante, paket);
                }
            }
        }

        if let Some(basis) = auswahlen
            .profession
            .as_ref()
            .and_then(heldenreferenz_id)
            .filter(|_| !auswahlen.professionsvarianten.is_empty())
        {
            if let Some((r, rabatt)) = akademie::magiernachlass(&self.held, paket, basis) {
                self.gp_paketbuchung(
                    PROFESSION_REGEL,
                    basis,
                    rabatt,
                    "professionsnachlass",
                    &r.quelle,
                );
                // Nur der in der Rasse enthaltene Viertelzauberer entfällt.
                // Kultur, andere Modifikatoren und die Stabbindung bleiben bestehen.
                if let Some(wert) = r
                    .automatische_vorteile
                    .iter()
                    .filter_map(regeldatenreferenz_id)
                    .filter_map(|id| paket.kataloge.merkmal.get(id))
                    .find_map(|m| viertelzauberer_modifikation(m, paket))
                {
                    *self
                        .grundwert_modifikatoren
                        .entry("astralenergie".into())
                        .or_default() -= i32::from(wert);
                }
            }
        }
        if let Some(maximum) = professionsmaximum {
            so_maxima.push(maximum);
        }
        self.pruefe_professionsvoraussetzungen(&auswahlen, paket);
        self.wende_operationen_an(
            &operationen,
            &mut eigenschaftsmods,
            &mut so_minimum,
            &mut so_maxima,
            paket,
        )?;
        // Dauerhafte Abzüge gehen vor abhängigen Werten und Zugangskontrollen
        // in die gleiche Berechnung wie die Modifikatoren von Rasse und Kultur ein.
        for wahl in self.held.nachteile.iter().flatten() {
            if wahl.auspraegung != Merkmalsauspraegung::Boolean(true) {
                continue;
            }
            let Some(m) =
                heldenreferenz_id(&wahl.katalog).and_then(|id| paket.kataloge.merkmal.get(id))
            else {
                continue;
            };
            for wirkung in &m.wirkungen {
                if let Merkmalswirkung::Eigenschaftsmodifikator { eigenschaft, wert } = wirkung {
                    fuege_eigenschaftsmodifikation_hinzu(
                        &mut eigenschaftsmods,
                        *eigenschaft,
                        i32::from(*wert),
                        Wertbeitragsart::Nachteil,
                        &m.id,
                        &m.quelle,
                    )?;
                }
            }
        }
        self.wende_eigenschaftsmodifikationen_an(eigenschaftsmods);
        self.werte_so_aus(so_minimum, so_maxima);
        self.pruefe_paketauswahlen(&auswahlen, paket);
        Ok(())
    }

    pub(super) fn uebernehme_rkp_zugangshinweise(
        &mut self,
        hinweise: Vec<RkpZugangshinweis>,
        regel: &str,
        pfad: &str,
    ) {
        for hinweis in hinweise {
            if self
                .held
                .pruefergebnisse
                .iter()
                .any(|p| p.code.as_str() == hinweis.code && p.pfad.as_str() == pfad)
            {
                continue;
            }
            match hinweis.status {
                RkpZugangsstatus::Passend => {}
                RkpZugangsstatus::FreigabeErforderlich => {
                    self.freigabe(regel, hinweis.code, pfad, &hinweis.meldung)
                }
                RkpZugangsstatus::Gesperrt | RkpZugangsstatus::Offen => {
                    self.fehler(regel, hinweis.code, pfad, &hinweis.meldung)
                }
            }
        }
    }

    fn pruefe_paketauswahlen(&mut self, auswahlen: &Auswahlen, paket: &Regelpaket) {
        for (ordinal, wahl) in auswahlen.paketwahlen.iter().enumerate() {
            if wahl.sonderfertigkeitsvariante.is_some() && !ist_ersatzverbilligungswahl(wahl) {
                self.fehler(
                    SF_REGEL,
                    "PAKETWAHL_SF_VARIANTE_UNZULAESSIG",
                    &format!("/auswahlen/paketwahlen/{ordinal}/sonderfertigkeitsvariante"),
                    "Eine Sonderfertigkeitsvariante gehört nur zu einer Ersatzverbilligungswahl.",
                );
            }
        }
        for (art, refs, regel, pfad) in [
            (
                Katalogart::Rasse,
                auswahlen.rasse.as_slice(),
                RASSE_REGEL,
                "/auswahlen/rasse",
            ),
            (
                Katalogart::Rassenvariante,
                auswahlen.rassenvarianten.as_slice(),
                RASSE_REGEL,
                "/auswahlen/rassenvarianten",
            ),
            (
                Katalogart::Kultur,
                auswahlen.kultur.as_slice(),
                KULTUR_REGEL,
                "/auswahlen/kultur",
            ),
            (
                Katalogart::Kulturvariante,
                auswahlen.kulturvarianten.as_slice(),
                KULTUR_REGEL,
                "/auswahlen/kulturvarianten",
            ),
            (
                Katalogart::Profession,
                auswahlen.profession.as_slice(),
                PROFESSION_REGEL,
                "/auswahlen/profession",
            ),
            (
                Katalogart::Professionsvariante,
                auswahlen.professionsvarianten.as_slice(),
                PROFESSION_REGEL,
                "/auswahlen/professionsvarianten",
            ),
        ] {
            for id in refs.iter().filter_map(heldenreferenz_id) {
                let hinweise = rkp_zugangshinweise(&self.held, paket, art, id);
                self.uebernehme_rkp_zugangshinweise(hinweise, regel, pfad);
            }
        }
        for weitere in &auswahlen.weitere_professionen {
            for r in std::iter::once(&weitere.profession).chain(&weitere.varianten) {
                let Katalogreferenz::Aufgeloest { katalogart, id, .. } = r else {
                    continue;
                };
                let hinweise = zugang::zusatzprofessionszugangshinweise(
                    &self.held,
                    paket,
                    *katalogart,
                    id,
                    &weitere.varianten,
                );
                self.uebernehme_rkp_zugangshinweise(
                    hinweise,
                    PROFESSION_REGEL,
                    "/auswahlen/weitere_professionen",
                );
            }
        }
        let rassen_id = auswahlen.rasse.as_ref().and_then(heldenreferenz_id);
        let kultur_id = auswahlen.kultur.as_ref().and_then(heldenreferenz_id);
        let profession_id = auswahlen.profession.as_ref().and_then(heldenreferenz_id);
        let rassenvarianten = auswahlen
            .rassenvarianten
            .iter()
            .filter_map(heldenreferenz_id)
            .cloned()
            .collect::<Vec<_>>();
        let kulturvarianten = auswahlen
            .kulturvarianten
            .iter()
            .filter_map(heldenreferenz_id)
            .cloned()
            .collect::<Vec<_>>();
        let professionsvarianten = auswahlen
            .professionsvarianten
            .iter()
            .filter_map(heldenreferenz_id)
            .cloned()
            .collect::<Vec<_>>();

        let mut gesehen = std::collections::BTreeSet::new();
        for id in &rassenvarianten {
            let Some(variante) = paket.kataloge.rassenvariante.get(id) else {
                continue;
            };
            if !gesehen.insert(id.clone())
                || variante
                    .unvereinbar_mit
                    .iter()
                    .any(|wert| rassenvarianten.contains(wert))
            {
                self.fehler(
                    RASSE_REGEL,
                    "RASSENVARIANTE_UNVEREINBAR",
                    "/auswahlen/rassenvarianten",
                    "Die gewählten Rassenvarianten sind nicht miteinander vereinbar.",
                );
            }
        }
        let halbelf_nivesisch = rassenvarianten
            .iter()
            .any(|id| id.as_str() == "halbelfen-nivesische-abstammung");
        let halbelf_thorwalsch = rassenvarianten
            .iter()
            .any(|id| id.as_str() == "halbelfen-thorwalsche-abstammung");
        if rassen_id.is_some_and(|id| id.as_str() == "halbelfen")
            && halbelf_nivesisch
            && halbelf_thorwalsch
        {
            self.fehler(
                RASSE_REGEL,
                "HALBELF_ABSTAMMUNGEN_UNVEREINBAR",
                "/auswahlen/rassenvarianten",
                "Die nivesische und die thorwalsche Abstammung sind für Halbelfen nicht kombinierbar.",
            );
        }
        if rassen_id.is_some_and(|id| id.as_str() == "halbelfen")
            && kultur_id.is_some_and(|id| {
                matches!(
                    id.as_str(),
                    "auelfische-sippe" | "waldelfische-sippe" | "firnelfische-sippe"
                )
            })
            && !rassenvarianten
                .iter()
                .any(|id| id.as_str() == "halbelfen-elfenaufwuchs")
        {
            self.fehler(
                RASSE_REGEL,
                "HALBELF_ELFENAUFWUCHS_FEHLT",
                "/auswahlen/rassenvarianten",
                "Für eine elfische Kultur fehlt das Paket Elfenaufwuchs.",
            );
        }

        if let Some(rasse) = rassen_id.and_then(|id| paket.kataloge.rasse.get(id)) {
            for gruppe in &rasse.variantenwahlgruppen {
                let anzahl = rassenvarianten
                    .iter()
                    .filter(|id| gruppe.optionen.contains(*id))
                    .count();
                if anzahl < usize::from(gruppe.minimum) || anzahl > usize::from(gruppe.maximum) {
                    self.fehler(
                        RASSE_REGEL,
                        "RASSENVARIANTE_UNVEREINBAR",
                        "/auswahlen/rassenvarianten",
                        "Eine Rassen-Variantenwahlgruppe ist nicht erfüllt.",
                    );
                }
            }
        }

        if let Some(kultur) = kultur_id.and_then(|id| paket.kataloge.kultur.get(id)) {
            for gruppe in &kultur.variantenwahlgruppen {
                let anzahl = kulturvarianten
                    .iter()
                    .filter(|id| gruppe.optionen.contains(*id))
                    .count();
                if anzahl < usize::from(gruppe.minimum) {
                    self.fehler(
                        KULTUR_REGEL,
                        "KULTUR_PFLICHTVARIANTE_FEHLT",
                        "/auswahlen/kulturvarianten",
                        "Eine verpflichtende Kulturvariantenwahl ist nicht erfüllt.",
                    );
                } else if anzahl > usize::from(gruppe.maximum) {
                    self.fehler(
                        KULTUR_REGEL,
                        "KULTUR_VARIANTENWAHL_ZU_VIELE",
                        "/auswahlen/kulturvarianten",
                        &format!(
                            "Für die Kulturvariantengruppe „{}“ dürfen höchstens {} Varianten gewählt werden.",
                            gruppe.id.as_str().replace('-', " "),
                            gruppe.maximum
                        ),
                    );
                }
            }
            for (ordinal, weitere) in auswahlen.weitere_professionen.iter().enumerate() {
                if weitere.grund != WeitereProfessionsgrund::BreitgefaecherteBildung {
                    continue;
                }
                let varianten = &weitere.varianten;
                let pfade = if varianten.is_empty() {
                    std::slice::from_ref(&weitere.profession)
                } else {
                    varianten.as_slice()
                };
                if pfade.iter().any(|r| {
                    matches!(r, Katalogreferenz::Aufgeloest { katalogart, id, .. }
                        if zugang::kulturell_seltener_professionspfad(&self.held, paket, *katalogart, id))
                }) {
                    self.fehler(
                        KULTUR_REGEL,
                        "SELTENE_PROFESSION_BGB_UNZULAESSIG",
                        &format!("/auswahlen/weitere_professionen/{ordinal}"),
                        "Eine seltene Profession ist für Breitgefächerte Bildung unzulässig.",
                    );
                }
            }
        }

        for (links_index, links) in kulturvarianten.iter().enumerate() {
            let Some(variante) = paket.kataloge.kulturvariante.get(links) else {
                continue;
            };
            for rechts in kulturvarianten.iter().skip(links_index + 1) {
                if variante.konflikte.contains(rechts)
                    && variante.kombinationsstatus == Kombinationsstatus::Spielleiterentscheid
                {
                    self.freigabe(
                        KULTUR_REGEL,
                        "KULTURVARIANTEN_SPIELLEITERENTSCHEID",
                        "/auswahlen/kulturvarianten",
                        "Die Kulturvariantenkombination benötigt eine Spielleiterentscheidung.",
                    );
                }
            }
        }

        if let Some(profession) = profession_id.and_then(|id| paket.kataloge.profession.get(id)) {
            if profession.paketrolle == Paketrolle::BasisMitPflichtprofil {
                let profile = professionsvarianten
                    .iter()
                    .filter_map(|id| paket.kataloge.professionsvariante.get(id))
                    .filter(|variante| variante.paketrolle == Paketrolle::Pflichtprofil)
                    .count();
                if profile == 0 {
                    self.fehler(
                        PROFESSION_REGEL,
                        "PROFESSION_PFLICHTPROFIL_FEHLT",
                        "/auswahlen/professionsvarianten",
                        "Für diese Basis muss genau ein Pflichtprofil gewählt werden.",
                    );
                }
                if profile > 1 {
                    self.fehler(
                        PROFESSION_REGEL,
                        "PROFESSION_PFLICHTPROFIL_MEHRFACH",
                        "/auswahlen/professionsvarianten",
                        "Es wurde mehr als ein verpflichtendes Professionsprofil gewählt.",
                    );
                }
            }
        }
        for (index, weitere) in auswahlen.weitere_professionen.iter().enumerate() {
            let Some(id) = heldenreferenz_id(&weitere.profession) else {
                continue;
            };
            if weitere.grund == WeitereProfessionsgrund::BreitgefaecherteBildung
                && paket
                    .kataloge
                    .profession
                    .get(id)
                    .is_some_and(|profession| profession.zeitaufwendig)
            {
                self.fehler(
                    PROFESSION_REGEL,
                    "BGB_PROFESSION_UNZULAESSIG",
                    "/auswahlen/weitere_professionen",
                    "Eine zeitaufwendige Profession ist für Breitgefächerte Bildung unzulässig.",
                );
            }
            if weitere.grund == WeitereProfessionsgrund::BreitgefaecherteBildung
                && voraussetzungen::professionspfad_auswahl(
                    &weitere.profession,
                    &weitere.varianten,
                    paket,
                )
                .into_iter()
                .any(|(art, id)| {
                    paketursprung_ab_schema_24(paket, art, &id)
                        && match art {
                            Katalogart::Profession => paket.kataloge.profession.get(&id),
                            Katalogart::Professionsvariante => {
                                paket.kataloge.professionsvariante.get(&id)
                            }
                            _ => None,
                        }
                        .and_then(|p| p.magiepaket.as_ref())
                        .and_then(|m| m.magiestatus)
                        .is_some_and(|status| {
                            matches!(
                                status,
                                Magiestatus::Halbzauberer | Magiestatus::Vollzauberer
                            )
                        })
                })
            {
                self.fehler(
                    PROFESSION_REGEL,
                    "BGB_PROFESSION_UNZULAESSIG",
                    &format!("/auswahlen/weitere_professionen/{index}"),
                    "Eine Profession mit Halb- oder Vollzauberer muss für Breitgefächerte Bildung die erste Profession sein.",
                );
            }
        }
    }
}
