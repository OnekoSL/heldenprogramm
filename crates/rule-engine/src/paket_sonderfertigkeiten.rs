use super::*;

pub struct Paketsonderfertigkeitswahl {
    pub benannt: bool,
    pub benennungshinweis: Option<String>,
    pub zustand: Sonderfertigkeitszustand,
    pub optionen: Vec<KatalogId>,
    pub bindung_fest: bool,
    pub vergabe: Sonderfertigkeitsvergabeart,
    pub kontext: Option<(String, Vec<Sonderfertigkeitskontextoption>)>,
}

pub(super) struct PaketSfBindung {
    pub vergabe: Sonderfertigkeitsvergabeart,
    pub(super) parameter: Sonderfertigkeitsparameterbindung,
    benennungshinweis: Option<String>,
}

/// Auswahlen, belegpflichtige Bindungen und feste Kulturkontextvergaben
/// kommen aus den tatsächlich wirksamen Paketen.
pub fn paketsonderfertigkeitswahlen(
    held: &Heldenentwurf,
    paket: &Regelpaket,
) -> Result<Vec<Paketsonderfertigkeitswahl>, Regelenginefehler> {
    let auswertung = werte_geprueftes_paket_aus(held, paket, false)?;
    let kontext_held = &auswertung.held.clone();
    Ok(auswertung
        .held
        .sonderfertigkeiten
        .into_iter()
        .filter_map(|zustand| {
            let bindung = auswertung
                .paket_sf_bindungen
                .get(zustand.instanz_id.as_str())?;
            match &bindung.parameter {
                Sonderfertigkeitsparameterbindung::Benannt => Some(Paketsonderfertigkeitswahl {
                    benannt: true,
                    benennungshinweis: bindung.benennungshinweis.clone(),
                    zustand,
                    optionen: Vec::new(),
                    bindung_fest: false,
                    vergabe: bindung.vergabe,
                    kontext: None,
                }),
                Sonderfertigkeitsparameterbindung::Auswahl { optionen, .. } => {
                    Some(Paketsonderfertigkeitswahl {
                        benannt: false,
                        benennungshinweis: None,
                        zustand,
                        optionen: optionen.iter().cloned().collect(),
                        bindung_fest: false,
                        vergabe: bindung.vergabe,
                        kontext: None,
                    })
                }
                Sonderfertigkeitsparameterbindung::Kontextauswahl {
                    beschreibung,
                    optionen,
                } => {
                    let optionen = passende_kontextoptionen(kontext_held, paket, optionen);
                    Some(Paketsonderfertigkeitswahl {
                        benannt: false,
                        benennungshinweis: None,
                        zustand,
                        optionen: optionen.iter().map(|o| o.variante.clone()).collect(),
                        bindung_fest: false,
                        vergabe: bindung.vergabe,
                        kontext: Some((beschreibung.clone(), optionen)),
                    })
                }
                Sonderfertigkeitsparameterbindung::Fest { id }
                    if heldenreferenz_id(&zustand.katalog)
                        .and_then(|parent| paket.kataloge.sonderfertigkeit.get(parent))
                        .is_some_and(|sf| sf.aufenthalt_monate.is_some())
                        || (auswertung
                            .paket_sf_kontextableitungen
                            .contains_key(zustand.instanz_id.as_str())
                            && !auswertung
                                .paket_sf_alternativen
                                .contains_key(zustand.instanz_id.as_str())) =>
                {
                    Some(Paketsonderfertigkeitswahl {
                        benannt: false,
                        benennungshinweis: None,
                        zustand,
                        optionen: vec![id.clone()],
                        bindung_fest: true,
                        vergabe: bindung.vergabe,
                        kontext: None,
                    })
                }
                _ => None,
            }
        })
        .collect())
}

fn passende_kontextoptionen(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    optionen: &[Sonderfertigkeitskontextoption],
) -> Vec<Sonderfertigkeitskontextoption> {
    let kontext = Auswertungskontext {
        held,
        gewaehlt: kulturvarianten::wirksame_auswahl(held, paket),
        magiestatus: magiestatus(paket, held),
    };
    optionen
        .iter()
        .filter(|o| {
            o.voraussetzungen
                .iter()
                .all(|b| matches!(pruefe_bedingung(b, &kontext), Ok(true)))
        })
        .cloned()
        .collect()
}

pub(super) fn slot_id(art: Katalogart, ursprung: &str, id: &KatalogId) -> String {
    let art = serde_json::to_value(art).expect("Katalogart ist serialisierbar");
    format!(
        "paket-sf:{}:{ursprung}:{}",
        art.as_str().unwrap(),
        id.as_str()
    )
}

impl Auswertung {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn fuege_gebundene_paket_sf_hinzu(
        &mut self,
        art: Katalogart,
        ursprung: &str,
        id: &KatalogId,
        referenz: &RegeldatenKatalogreferenz,
        vergabe: Sonderfertigkeitsvergabeart,
        bindung: &Sonderfertigkeitsparameterbindung,
        quelle: &Quellenreferenz,
        paket: &Regelpaket,
    ) {
        let instanz = slot_id(art, ursprung, id);
        if self.paket_sf_bindungen.contains_key(&instanz) {
            self.ungueltige_paket_sf.insert(instanz);
            self.fehler(
                SF_REGEL,
                "SF_VERGABE_DOPPELT",
                "/sonderfertigkeiten",
                "Eine Paketvergabe besitzt innerhalb ihres Ursprungspakets keine eindeutige ID.",
            );
            return;
        }
        self.paket_sf_bindungen.insert(
            instanz.clone(),
            PaketSfBindung {
                vergabe,
                parameter: bindung.clone(),
                benennungshinweis: quelle.hinweis.clone(),
            },
        );
        if let Sonderfertigkeitsparameterbindung::Ausstehend { detail, .. } = bindung {
            self.blocker_mit_quelle(
                SF_REGEL,
                "SF_VERGABE_AUSPRAEGUNG_UNGEKLAERT",
                "/sonderfertigkeiten",
                detail,
                quelle.clone(),
            );
            return;
        }
        let Some(parent) = regeldatenreferenz_id(referenz) else {
            self.fehler(
                SF_REGEL,
                "SF_VERGABE_REFERENZ_OFFEN",
                "/sonderfertigkeiten",
                "Die Sonderfertigkeit der Paketvergabe ist nicht aufgelöst.",
            );
            return;
        };
        let Some(katalog) = heldenreferenz_aus_index(paket, Katalogart::Sonderfertigkeit, parent)
        else {
            return;
        };
        let variante = match bindung {
            Sonderfertigkeitsparameterbindung::OhneParameter
            | Sonderfertigkeitsparameterbindung::Benannt => None,
            Sonderfertigkeitsparameterbindung::Fest { id } => variantenreferenz(paket, parent, id),
            Sonderfertigkeitsparameterbindung::Auswahl { .. }
            | Sonderfertigkeitsparameterbindung::Kontextauswahl { .. } => None,
            Sonderfertigkeitsparameterbindung::Ausstehend { .. } => unreachable!("oben blockiert"),
        };
        let automatisch = vergabe == Sonderfertigkeitsvergabeart::Automatisch;
        self.held.sonderfertigkeiten.push(Sonderfertigkeitszustand {
            freie_auspraegung: None,
            katalog,
            instanz_id: InstanzId::neu(instanz).expect("stabile Vergabe-ID"),
            variante,
            lernbeleg: None,
            herkunft: match art {
                Katalogart::Rasse | Katalogart::Rassenvariante => Sonderfertigkeitsherkunft::Rasse,
                Katalogart::Kultur | Katalogart::Kulturvariante => {
                    Sonderfertigkeitsherkunft::Kultur
                }
                _ => Sonderfertigkeitsherkunft::Profession,
            },
            zahlungswaehrung: if automatisch {
                Zahlungswaehrung::Enthalten
            } else {
                Zahlungswaehrung::Gp
            },
            listenpreis_ap: None,
            rabattquellen: if automatisch {
                Vec::new()
            } else {
                vec![Rabattbeleg::neu("paketverbilligung").unwrap()]
            },
            effektive_ap_kosten: 0,
            effektive_gp_kosten: None,
            verbreitung: Verbreitung::Variantenabhaengig,
            voraussetzungen_erfuellt: false,
            erworben: automatisch,
            einsetzbar: false,
        });
    }

    /// Nur Eingaben werden übernommen. Herkunft, Preis und Rabattberechtigung
    /// entstehen ausschließlich aus dem aktuell ausgewählten Paket.
    pub(super) fn rekonstruiere_paket_sf_eingaben(&mut self, paket: &Regelpaket) {
        let mut verwendet = std::collections::BTreeSet::new();
        for sf in &mut self.held.sonderfertigkeiten {
            let instanz = sf.instanz_id.as_str();
            if !self.paket_sf_bindungen.contains_key(instanz) {
                continue;
            }
            let kandidaten = self
                .paket_sf_eingaben
                .iter()
                .enumerate()
                .filter(|(_, alt)| {
                    alt.instanz_id == sf.instanz_id
                        && heldenreferenz_id(&alt.katalog) == heldenreferenz_id(&sf.katalog)
                        && matches!(
                            &alt.katalog,
                            Katalogreferenz::Aufgeloest {
                                katalogart: Katalogart::Sonderfertigkeit,
                                ..
                            }
                        )
                        && alt.herkunft == sf.herkunft
                })
                .collect::<Vec<_>>();
            if let [(ordinal, alt)] = kandidaten.as_slice() {
                verwendet.insert(*ordinal);
                // Ein leerer alter Auswahlslot darf inzwischen fest belegt sein.
                if let Some(variante) = &alt.variante {
                    sf.variante = match variante {
                        Katalogreferenz::Aufgeloest {
                            katalogart: Katalogart::Sonderfertigkeit,
                            id,
                            ..
                        } => heldenreferenz_id(&sf.katalog)
                            .and_then(|parent| variantenreferenz(paket, parent, id))
                            .or_else(|| Some(variante.clone())),
                        _ => Some(variante.clone()),
                    };
                } else if alt.lernbeleg.is_some()
                    || (alt.erworben && alt.zahlungswaehrung != Zahlungswaehrung::Enthalten)
                {
                    // Ein ungebundener alter Beleg oder Kauf beweist keine
                    // konkrete, inzwischen festgelegte Variante.
                    sf.variante = None;
                }
                sf.lernbeleg = alt.lernbeleg.clone();
                sf.freie_auspraegung = alt.freie_auspraegung.clone();
                // Auch ein unzulässiger Wechsel der Vergabeart erhält die
                // frühere Kaufentscheidung sichtbar. Die Bindungsprüfung
                // sperrt den Zustand, statt ihn in einen Gratiserwerb umzudeuten.
                sf.erworben = alt.erworben;
                sf.zahlungswaehrung = alt.zahlungswaehrung;
            }
        }
        for (ordinal, mut alt) in std::mem::take(&mut self.paket_sf_eingaben)
            .into_iter()
            .enumerate()
        {
            if verwendet.contains(&ordinal)
                || super::ersatzverbilligung::ist_abgeleiteter_ersatzrabatt(
                    &alt,
                    paket,
                    self.held.auswahlen.as_ref(),
                )
                || self
                    .paket_sf_aufhebbar
                    .get(alt.instanz_id.as_str())
                    .is_some_and(|v| v.rein_abgeleitet(&alt))
                || self
                    .paket_sf_kontextableitungen
                    .get(alt.instanz_id.as_str())
                    .is_some_and(|vergaben| vergaben.iter().any(|v| v.rein_abgeleitet(&alt)))
                || (!self
                    .paket_sf_bindungen
                    .contains_key(alt.instanz_id.as_str())
                    && paket_sf_aufloesung::feste_berufsableitung(paket, &alt))
                || (alt.variante.is_none()
                    && alt.freie_auspraegung.is_none()
                    && alt.lernbeleg.is_none()
                    && (!alt.erworben || alt.zahlungswaehrung == Zahlungswaehrung::Enthalten))
            {
                continue;
            }
            // Alte Eltern-ID-Instanzen tragen keinen belegten Paketursprung.
            // Ihre Benutzereingaben bleiben sichtbar, statt auf einen neuen
            // Ursprung oder einen von mehreren Slots geraten zu werden.
            self.ungueltige_paket_sf
                .insert(alt.instanz_id.as_str().to_owned());
            alt.listenpreis_ap = None;
            alt.rabattquellen.clear();
            alt.effektive_ap_kosten = 0;
            alt.effektive_gp_kosten = None;
            alt.voraussetzungen_erfuellt = false;
            alt.einsetzbar = false;
            let aufgehobener_kauf = alt.erworben
                && alt.zahlungswaehrung != Zahlungswaehrung::Enthalten
                && self
                    .paket_sf_aufhebbar
                    .get(alt.instanz_id.as_str())
                    .is_some_and(|v| v.passt_zu(&alt));
            self.held.sonderfertigkeiten.push(alt);
            if aufgehobener_kauf {
                self.fehler(SF_REGEL, "SF_VERGABE_AUFGEHOBENER_KAUF", "/sonderfertigkeiten", "Ein erworbenes früheres Paketangebot wurde aufgehoben. Variante, Lernbeleg und Zahlungsentscheidung bleiben als unwirksamer Konflikt erhalten; kein Ersatz wird daraus erworben.");
            } else {
                self.fehler(SF_REGEL, "SF_VERGABE_VERWAIST", "/sonderfertigkeiten", "Eine frühere Paketvergabe mit Benutzereingaben lässt sich dem aktuellen Paket nicht eindeutig zuordnen. Variante, Lernbeleg und Erwerb bleiben zur Klärung erhalten.");
            }
        }
        // Die bereits gespeicherte Erwerbsfolge umfasst auch erworbene
        // Rabattangebote. Das Neuaufbauen der Paketanteile darf diese Käufe
        // nicht hinter später gekaufte eigene Einträge verschieben.
        self.held.sonderfertigkeiten.sort_by_key(|sf| {
            self.sf_eingabereihenfolge
                .get(sf.instanz_id.as_str())
                .copied()
                .unwrap_or(usize::MAX)
        });
        let zustaende = self.held.sonderfertigkeiten.clone();
        for (ordinal, sf) in zustaende.iter().enumerate() {
            let instanz = sf.instanz_id.as_str();
            let Some(bindung) = self.paket_sf_bindungen.get(instanz) else {
                continue;
            };
            let variante = sf.variante.as_ref().and_then(heldenreferenz_id);
            let definition = heldenreferenz_id(&sf.katalog)
                .and_then(|id| paket.kataloge.sonderfertigkeit.get(id));
            let bekannte_variante = |id: &KatalogId| {
                definition.is_some_and(|sf| sf.varianten.iter().any(|v| &v.id == id))
            };
            let gueltig = match &bindung.parameter {
                Sonderfertigkeitsparameterbindung::OhneParameter => definition.is_some_and(|d| {
                    sf.variante.is_none()
                        && sf.freie_auspraegung.is_none()
                        && d.varianten.is_empty()
                        && d.freie_auspraegung.is_none()
                }),
                Sonderfertigkeitsparameterbindung::Benannt => definition.is_some_and(|d| {
                    sf.variante.is_none()
                        && sf.freie_auspraegung.is_some()
                        && sonderfertigkeiten::auspraegung_genuegt(sf, d)
                }),
                Sonderfertigkeitsparameterbindung::Kontextauswahl { optionen, .. } => {
                    passende_kontextoptionen(&self.held, paket, optionen)
                        .iter()
                        .any(|o| bekannte_variante(&o.variante) && variante == Some(&o.variante))
                }
                Sonderfertigkeitsparameterbindung::Ausstehend { .. } => false,
                Sonderfertigkeitsparameterbindung::Fest { id } => {
                    bekannte_variante(id) && variante == Some(id)
                }
                Sonderfertigkeitsparameterbindung::Auswahl {
                    optionen,
                    ausschluss_slots,
                } => {
                    let prefix = instanz.rsplit_once(':').expect("Vergabe-ID hat Scope").0;
                    !optionen.is_empty()
                        && optionen.iter().all(bekannte_variante)
                        && variante.is_some_and(|id| optionen.contains(id))
                        && ausschluss_slots.iter().all(|slot| {
                            let ziel = format!("{prefix}:{}", slot.as_str());
                            ziel != instanz
                                && self.paket_sf_bindungen.contains_key(&ziel)
                                && zustaende
                                    .iter()
                                    .find(|s| s.instanz_id.as_str() == ziel)
                                    .is_some_and(|s| {
                                        heldenreferenz_id(&s.katalog)
                                            == heldenreferenz_id(&sf.katalog)
                                            && s.variante
                                                .as_ref()
                                                .and_then(heldenreferenz_id)
                                                .is_some_and(|v| Some(v) != variante)
                                    })
                        })
                }
            };
            let bezahlung_gueltig = match bindung.vergabe {
                Sonderfertigkeitsvergabeart::Automatisch => {
                    sf.erworben && sf.zahlungswaehrung == Zahlungswaehrung::Enthalten
                }
                Sonderfertigkeitsvergabeart::Verbilligt => {
                    sf.zahlungswaehrung != Zahlungswaehrung::Enthalten
                }
            };
            if !gueltig
                || !bezahlung_gueltig
                || !sonderfertigkeiten::variantenreferenz_genuegt(sf, paket)
            {
                self.ungueltige_paket_sf.insert(instanz.to_owned());
                let meldung = if definition
                    .is_some_and(|d| sonderfertigkeiten::enthaltene_ortskenntnis(sf, d))
                {
                    if matches!(
                        bindung.parameter,
                        Sonderfertigkeitsparameterbindung::Benannt
                    ) {
                        "Bitte benenne die Örtlichkeit oder Strecke für die Ortskenntnis."
                    } else {
                        "Bitte wähle eine passende Örtlichkeit für die Ortskenntnis."
                    }
                } else {
                    "Die Variante oder Zahlungsweise erfüllt die Paketvergabe nicht; Auswahl und Lernbeleg bleiben zur Korrektur erhalten."
                };
                self.fehler(
                    SF_REGEL,
                    "SF_VERGABEBINDUNG_UNGUELTIG",
                    &format!("/sonderfertigkeiten/{ordinal}/variante"),
                    meldung,
                );
            }
        }

        // Eine frei benannte Paketkenntnis muss eine eigene Örtlichkeit
        // bezeichnen. Vorgegebene Vergaben bleiben die maßgeblichen Belege.
        let mut enthaltene = BTreeMap::<_, Vec<_>>::new();
        for (ordinal, sf) in zustaende.iter().enumerate() {
            let instanz = sf.instanz_id.as_str();
            if !sf.erworben
                || sf.zahlungswaehrung != Zahlungswaehrung::Enthalten
                || !self.paket_sf_bindungen.contains_key(instanz)
                || self.ungueltige_paket_sf.contains(instanz)
            {
                continue;
            }
            let Some(id) = heldenreferenz_id(&sf.katalog) else {
                continue;
            };
            let Some(definition) = paket.kataloge.sonderfertigkeit.get(id) else {
                continue;
            };
            if definition.freie_auspraegung.is_some() {
                let auspraegung = sonderfertigkeiten::auspraegungsschluessel(sf, definition);
                enthaltene
                    .entry((id, auspraegung))
                    .or_default()
                    .push((ordinal, sf));
            }
        }
        for gruppe in enthaltene.into_values().filter(|gruppe| gruppe.len() > 1) {
            for (ordinal, sf) in gruppe
                .into_iter()
                .filter(|(_, sf)| sf.freie_auspraegung.is_some())
            {
                self.ungueltige_paket_sf
                    .insert(sf.instanz_id.as_str().to_owned());
                self.fehler(
                    SF_REGEL,
                    "SF_DOPPELT",
                    &format!("/sonderfertigkeiten/{ordinal}/freie_auspraegung"),
                    "Diese Örtlichkeit ist bereits in einer anderen Paketvergabe enthalten. Wähle eine andere Örtlichkeit.",
                );
            }
        }
    }
}

pub(crate) fn variantenreferenz(
    paket: &Regelpaket,
    parent: &KatalogId,
    id: &KatalogId,
) -> Option<Katalogreferenz> {
    let variante = paket
        .kataloge
        .sonderfertigkeit
        .get(parent)?
        .varianten
        .iter()
        .find(|v| &v.id == id)?;
    let index = paket.referenzindex.sonderfertigkeit.get(parent)?;
    Some(Katalogreferenz::Aufgeloest {
        katalogart: Katalogart::Sonderfertigkeit,
        id: id.clone(),
        anzeig_name: variante.anzeig_name.clone(),
        katalogversion: index.katalogversion.clone(),
        quelle: variante.quelle.clone(),
    })
}
