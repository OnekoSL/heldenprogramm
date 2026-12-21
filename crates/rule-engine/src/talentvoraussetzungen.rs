use super::*;

/// Eindeutige Mindestwerte für Pakettalente, Runenkunde, Kulturkunde und Kampfrabatte. Bei alternativen
/// Bedingungen (etwa mehreren Schriften) wird keine Auswahl vorweggenommen.
pub fn talentgrundlagen(held: &Heldenentwurf, paket: &Regelpaket) -> BTreeMap<KatalogId, i32> {
    let mut ziele = BTreeMap::<KatalogId, i32>::new();
    if paket.manifest.schema_version.wert() < 53 {
        return ziele;
    }
    for (id, t) in held.talente.iter().flatten() {
        if !t.aktiviert || t.startwert_aus_paketen.unwrap_or_default() <= 0 {
            continue;
        }
        let Some(Fertigkeitseintrag::Talent {
            voraussetzungen, ..
        }) = paket.kataloge.fertigkeit.get(id)
        else {
            continue;
        };
        for r in voraussetzungen {
            if t.endwert < i32::from(r.ab_talentwert) {
                continue;
            }
            mindestwert(&mut ziele, paket, &r.bedingung, false);
        }
    }
    if paket.manifest.schema_version.wert() >= 63 {
        for sf in &held.sonderfertigkeiten {
            let Some(regel) = heldenreferenz_id(&sf.katalog)
                .and_then(|id| paket.kataloge.sonderfertigkeit.get(id))
                .filter(|regel| {
                    // Eine bereits erworbene Kulturkunde kann bis zum
                    // Erreichen ihres Sprachmindestwerts ruhen.
                    (paket.manifest.schema_version.wert() >= 70
                        && sf.erworben
                        && regel.id.as_str().starts_with("kulturkunde-"))
                        || (paket.manifest.schema_version.wert() >= 75
                            && regel.kategorie
                                == heldenprogramm_rule_data::Sonderfertigkeitskategorie::Kampf
                            && (ersatzverbilligung::ist_abgeleiteter_ersatzrabatt(
                                sf,
                                paket,
                                held.auswahlen.as_ref(),
                            ) || (paket.manifest.schema_version.wert() >= 77
                                && sf.herkunft == Sonderfertigkeitsherkunft::Profession
                                && !sf.erworben
                                && sf.rabattquellen.iter().any(|q| {
                                    q.as_str().starts_with("paketverbilligung:paket-sf:")
                                }))))
                        || regel
                            .magische_ausbildung
                            .as_ref()
                            .is_some_and(|r| r.art == MagischeAusbildungsart::Runenkunde)
                })
            else {
                continue;
            };
            for bedingung in &regel.voraussetzungen {
                mindestwert(&mut ziele, paket, bedingung, true);
            }
        }
    }
    ziele
}

fn mindestwert(
    ziele: &mut BTreeMap<KatalogId, i32>,
    paket: &Regelpaket,
    bedingung: &Bedingung,
    aus_sonderfertigkeit: bool,
) {
    let Bedingung::Vergleich {
        links: Wertausdruck::Fertigkeitswert { fertigkeit },
        operator: Vergleichsoperator::Mindestens,
        rechts: Wertausdruck::Ganzzahl { wert },
    } = bedingung
    else {
        return;
    };
    let Some(ziel) = regeldatenreferenz_id(fertigkeit) else {
        return;
    };
    let Some(Fertigkeitseintrag::Talent { gruppe, .. }) = paket.kataloge.fertigkeit.get(ziel)
    else {
        return;
    };
    // Eine reine Aktivierung (Mindestwert 0) ist bereits bei TaW 0 erfüllt.
    // Für fehlende Talente bietet der Wizard den ersten bezahlten Schritt an.
    let aktivierung = *wert == 0 && paket.manifest.schema_version.wert() >= 64;
    if (aktivierung || (1..=20).contains(wert))
        && (aus_sonderfertigkeit || matches!(gruppe, Talentgruppe::Wissen | Talentgruppe::Handwerk))
    {
        let max = ziele.entry(ziel.clone()).or_default();
        *max = (*max).max((*wert).max(1));
    }
}

/// Ein zusätzlicher Talentkauf hat dieselben Katalogwerte wie eine Paketvergabe.
pub fn neues_talent(paket: &Regelpaket, id: &KatalogId) -> Option<Fertigkeitszustand> {
    let def @ Fertigkeitseintrag::Talent { .. } = paket.kataloge.fertigkeit.get(id)? else {
        return None;
    };
    let katalog = heldenreferenz_aus_index(paket, Katalogart::Fertigkeit, id)?;
    Some(fertigkeitszustand(def, katalog))
}

pub(super) fn fertigkeitszustand(
    definition: &Fertigkeitseintrag,
    referenz: Katalogreferenz,
) -> Fertigkeitszustand {
    Fertigkeitszustand {
        katalog: referenz,
        art: definition.art(),
        basis_talent: definition.basis_talent(),
        aktiviert: true,
        startwert_aus_paketen: Some(0),
        steigerungen: Vec::new(),
        endwert: 0,
        steigerungsspalte: definition.steigerungsspalte(),
        eigenschaftsprobe: definition
            .eigenschaftsprobe()
            .iter()
            .map(|wert| regel_eigenschaft(*wert))
            .collect(),
        begabung: false,
    }
}

impl Auswertung {
    /// Erst nach den Steigerungen prüfen. Die erforderliche Grundlage kann
    /// ebenfalls aus einem Paket oder aus den Start-AP stammen.
    pub(super) fn pruefe_talentvoraussetzungen(&mut self, paket: &Regelpaket) {
        let Some(talente) = &self.held.talente else {
            return;
        };
        let kontext = std::cell::LazyCell::new(|| self.kontext(paket));
        let mut ergebnisse = Vec::new();
        for (id, wert) in talente {
            if !wert.aktiviert && !wert.basis_talent {
                continue;
            }
            let Some(Fertigkeitseintrag::Talent {
                voraussetzungen,
                anzeig_name,
                quelle,
                ..
            }) = paket.kataloge.fertigkeit.get(id)
            else {
                continue;
            };
            for regel in voraussetzungen {
                if wert.endwert < i32::from(regel.ab_talentwert) {
                    continue;
                }
                match pruefe_bedingung(&regel.bedingung, &kontext) {
                    Ok(true) => continue,
                    Ok(false) | Err(Ausdrucksfehler::FehlenderWert("Fertigkeit")) => {}
                    Err(e) => {
                        ergebnisse.push(Err(e));
                        break;
                    }
                }
                // Ein Paketwert bleibt erhalten. Nur die eigene Aktivierung
                // oder Steigerung setzt die fehlende Grundlage zwingend voraus.
                let ruht = wert.steigerungen.is_empty()
                    && (wert.startwert_aus_paketen.is_some() || wert.basis_talent);
                let (code, schwere, text) = if ruht {
                    ("TALENT_RUHT", Pruefschweregrad::Hinweis,
                      "Der Paketwert bleibt erhalten. Proben und weitere Steigerungen sind erst nach Erfüllung der Voraussetzung möglich.")
                } else {
                    (
                        "TALENT_VORAUSSETZUNG_FEHLT",
                        Pruefschweregrad::Fehler,
                        "Die gewählte Aktivierung oder Steigerung setzt weitere Kenntnisse voraus.",
                    )
                };
                let grund = quelle.hinweis.as_deref().unwrap_or_default();
                let meldung = format!(
                    "{anzeig_name} ab TaW {}. {text} {grund}",
                    regel.ab_talentwert
                );
                ergebnisse.push(Ok(Pruefergebnis {
                    regel_id: RegelId::neu(TALENT_REGEL).unwrap(),
                    code: Pruefcode::neu(code).unwrap(),
                    schweregrad: schwere,
                    pfad: Pruefpfad::neu(format!("/talente/{}/steigerungen", id.as_str())).unwrap(),
                    meldung: meldung.trim_end().to_owned(),
                    quelle: quelle.clone(),
                }));
                break;
            }
        }
        for ergebnis in ergebnisse {
            match ergebnis {
                Ok(meldung) => self.held.pruefergebnisse.push(meldung),
                Err(fehler) => self.ausdrucksfehler(TALENT_REGEL, "/talente", fehler),
            }
        }
    }
}
