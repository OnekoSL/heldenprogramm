use super::*;
use std::collections::BTreeSet;

fn bloecke<'a>(
    held: &'a Heldenentwurf,
    paket: &'a Regelpaket,
) -> Vec<(&'a Katalogreferenz, &'a SprachSchriftwahl)> {
    let Some(
        r @ Katalogreferenz::Aufgeloest {
            katalogart: Katalogart::Profession,
            id,
            ..
        },
    ) = held.auswahlen.as_ref().and_then(|a| a.profession.as_ref())
    else {
        return vec![];
    };
    paket
        .kataloge
        .profession
        .get(id)
        .into_iter()
        .flat_map(|p| &p.operationen)
        .filter_map(|o| match o {
            Paketoperation::SprachSchriftwahl { definition } => Some((r, definition)),
            _ => None,
        })
        .collect()
}

pub(super) fn muttersprache<'a>(
    held: &Heldenentwurf,
    paket: &'a Regelpaket,
) -> Result<&'a KatalogId, &'static str> {
    if let Some(profil) = sprachrollen::profil(held, paket)? {
        return profil.muttersprache(held);
    }
    let kultur = held
        .auswahlen
        .as_ref()
        .and_then(|a| a.kultur.as_ref())
        .and_then(heldenreferenz_id)
        .and_then(|id| paket.kataloge.kultur.get(id))
        .ok_or("SPRACHSCHRIFTWAHL_MUTTERSPRACHE_FEHLT")?;
    let mut sprachen = kultur
        .sprachwerte
        .iter()
        .filter(|s| s.rolle == Sprachrolle::Muttersprache);
    let Some(s) = sprachen.next() else {
        return Err("SPRACHSCHRIFTWAHL_MUTTERSPRACHE_FEHLT");
    };
    if sprachen.next().is_some() {
        return Err("SPRACHSCHRIFTWAHL_MUTTERSPRACHE_MEHRDEUTIG");
    }
    match &s.sprache {
        RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Fertigkeit,
            id,
        } if matches!(
            paket.kataloge.fertigkeit.get(id),
            Some(Fertigkeitseintrag::Talent {
                gruppe: Talentgruppe::Sprache,
                ..
            })
        ) =>
        {
            Ok(id)
        }
        _ => Err("SPRACHSCHRIFTWAHL_MUTTERSPRACHE_FEHLT"),
    }
}

fn gleicher_ursprung(a: &Katalogreferenz, b: &Katalogreferenz) -> bool {
    matches!((a, b), (Katalogreferenz::Aufgeloest { katalogart: aa, id: ai, .. }, Katalogreferenz::Aufgeloest { katalogart: ba, id: bi, .. }) if aa == ba && ai == bi)
}

fn wahlen<'a>(
    held: &'a Heldenentwurf,
    ursprung: &Katalogreferenz,
    id: &KatalogId,
) -> Vec<&'a Paketwahl> {
    held.auswahlen
        .iter()
        .flat_map(|a| &a.paketwahlen)
        .filter(|w| gleicher_ursprung(&w.ursprung, ursprung) && &w.wahlgruppen_id == id)
        .collect()
}

pub(super) fn auswahl(
    held: &Heldenentwurf,
    ursprung: &Katalogreferenz,
    gruppe: &Wahlgruppe,
) -> Result<Vec<KatalogId>, &'static str> {
    let w = wahlen(held, ursprung, &gruppe.id);
    if w.is_empty() || (w.len() == 1 && w[0].gewaehlt.is_empty()) {
        return Err("SPRACHSCHRIFTWAHL_UNVOLLSTAENDIG");
    }
    if w.len() != 1
        || w[0].punkteverteilung.is_some()
        || w[0].gewaehlt.len() != usize::from(gruppe.minimum)
    {
        return Err("SPRACHSCHRIFTWAHL_UNGUELTIG");
    }
    let mut ids = BTreeSet::new();
    for r in &w[0].gewaehlt {
        let Katalogreferenz::Aufgeloest {
            katalogart: Katalogart::Fertigkeit,
            id,
            ..
        } = r
        else {
            return Err("SPRACHSCHRIFTWAHL_UNGUELTIG");
        };
        if !gruppe
            .optionen
            .iter()
            .any(|r| regeldatenreferenz_id(r) == Some(id))
        {
            return Err("SPRACHSCHRIFTWAHL_ZIEL_UNGUELTIG");
        }
        if !ids.insert(id.clone()) {
            return Err("SPRACHSCHRIFTWAHL_DOPPELT");
        }
    }
    Ok(ids.into_iter().collect())
}

pub(super) fn gruppe(
    id: &KatalogId,
    anzahl: u16,
    bonus: i16,
    optionen: BTreeSet<KatalogId>,
) -> Wahlgruppe {
    Wahlgruppe {
        id: id.clone(),
        minimum: anzahl,
        maximum: anzahl,
        verschieden: true,
        ausschluss_wahlgruppen: BTreeSet::new(),
        ausgeschlossene_optionen: BTreeSet::new(),
        optionen: optionen
            .into_iter()
            .map(|id| RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Fertigkeit,
                id,
            })
            .collect(),
        wert_je_wahl: Wertausdruck::Ganzzahl {
            wert: i32::from(bonus),
        },
        punktebudget: None,
        maximum_pro_option: None,
        ziel_muss_aktiv_sein: false,
    }
}

/// Das Angebot, die Bereinigung bei Kulturwechsel und die tatsächliche
/// Vergabe müssen dieselben Kultursprachen ausschließen.
pub(super) fn professionswahl<'a>(
    h: &Heldenentwurf,
    paket: &Regelpaket,
    e: &Professionseintrag,
    gruppe: &'a Wahlgruppe,
) -> std::borrow::Cow<'a, Wahlgruppe> {
    use std::borrow::Cow;
    let Some(lehre) = e
        .historische_ausbildung
        .as_ref()
        .and_then(|r| r.regulaere_lehre.as_ref())
    else {
        return Cow::Borrowed(gruppe);
    };
    let Some((sprache, _)) = lehre.sprachwahl() else {
        return Cow::Borrowed(gruppe);
    };
    if let Some(zweite) = lehre
        .fremdsprachenwahl
        .as_ref()
        .and_then(|w| w.zweite_fremdsprache.as_ref())
    {
        if sprache != &gruppe.id && zweite != &gruppe.id {
            return Cow::Borrowed(gruppe);
        }
        let mut w = gruppe.clone();
        w.optionen.retain(|r| {
            regeldatenreferenz_id(r).is_some_and(|id| {
                matches!(kultursprachrolle(h, paket, id), Some(Sprachrolle::Weitere))
            })
        });
        return Cow::Owned(w);
    }
    if sprache != &gruppe.id {
        let Some(schrift) = lehre
            .fremdsprachenwahl
            .as_ref()
            .and_then(|w| w.passende_schrift.as_ref())
            .filter(|s| s.gruppe == gruppe.id)
        else {
            return Cow::Borrowed(gruppe);
        };
        // Nur eine gültige Sprache aus demselben Zweig schaltet Schriften frei.
        let zugelassen = || {
            let ursprung = heldenreferenz_aus_index(paket, Katalogart::Professionsvariante, &e.id)?;
            let sprachen = e.wahlgruppen.iter().find(|g| &g.id == sprache)?;
            let ids = auswahl(h, &ursprung, sprachen).ok()?;
            let [id] = ids.as_slice() else {
                return None;
            };
            if id == muttersprache(h, paket).ok()? {
                return None;
            }
            schrift.schriftbindungen.get(id)
        };
        let bindung = zugelassen();
        let mut w = gruppe.clone();
        w.optionen.retain(|r| {
            regeldatenreferenz_id(r)
                .is_some_and(|id| bindung.is_some_and(|b| b.schriften.contains(id)))
        });
        return Cow::Owned(w);
    }
    let mutter = muttersprache(h, paket).ok();
    let mut w = gruppe.clone();
    w.optionen
        .retain(|r| mutter.is_some() && regeldatenreferenz_id(r) != mutter);
    Cow::Owned(w)
}

fn fremdgruppen(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    d: &SprachSchriftwahl,
) -> Vec<Wahlgruppe> {
    let mutter = muttersprache(held, paket).ok();
    let optionen = d
        .schriftbindungen
        .keys()
        .filter(|id| Some(*id) != mutter)
        .cloned()
        .collect::<BTreeSet<_>>();
    d.fremdsprachen
        .iter()
        .map(|s| {
            let mut g = gruppe(&s.id, s.anzahl, s.bonus, optionen.clone());
            g.ausschluss_wahlgruppen = d
                .fremdsprachen
                .iter()
                .filter(|a| a.id != s.id)
                .map(|a| a.id.clone())
                .collect();
            g
        })
        .collect()
}

fn fremdwerte(
    held: &Heldenentwurf,
    ursprung: &Katalogreferenz,
    gruppen: &[Wahlgruppe],
) -> Result<BTreeMap<KatalogId, i32>, &'static str> {
    let mut werte = BTreeMap::new();
    for g in gruppen {
        let Wertausdruck::Ganzzahl { wert } = g.wert_je_wahl else {
            unreachable!();
        };
        for id in auswahl(held, ursprung, g)? {
            if werte.insert(id, wert).is_some() {
                return Err("SPRACHSCHRIFTWAHL_DOPPELT");
            }
        }
    }
    Ok(werte)
}

fn schriftgruppen(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    ursprung: &Katalogreferenz,
    d: &SprachSchriftwahl,
    fremd: &[Wahlgruppe],
) -> Vec<Wahlgruppe> {
    let mutter = muttersprache(held, paket).ok();
    let mutterschriften = mutter
        .and_then(|id| d.schriftbindungen.get(id))
        .map(|b| b.schriften.clone())
        .unwrap_or_default();
    // Vorher neu auswerten: alte berechnete Professionswerte dürfen nach einem
    // Kultur-/Sprachwechsel keine veraltete Schrift weiter legitimieren.
    let bekannt = super::voraussetzungen::zustand_vor_profession_geprueft(held, paket).ok();
    let mut sprachen = bekannt
        .iter()
        .flat_map(|h| h.talente.iter())
        .flat_map(|t| t.iter())
        .filter(|(_, t)| t.aktiviert && t.endwert > 0)
        .map(|(id, _)| id.clone())
        .collect::<BTreeSet<_>>();
    if let Some(id) = mutter {
        sprachen.insert(id.clone());
    }
    sprachen.extend(
        fremdwerte(held, ursprung, fremd)
            .unwrap_or_default()
            .into_keys(),
    );
    let passende = sprachen
        .iter()
        .filter_map(|id| d.schriftbindungen.get(id))
        .flat_map(|b| &b.schriften)
        .cloned()
        .collect();
    vec![
        gruppe(
            &d.mutterschrift.id,
            1,
            d.mutterschrift.bonus,
            mutterschriften,
        ),
        gruppe(&d.weitere_schrift.id, 1, d.weitere_schrift.bonus, passende),
    ]
}

pub(super) fn angebote(held: &Heldenentwurf, paket: &Regelpaket) -> Vec<Paketwahlangebot> {
    let mut angebote = Vec::new();
    for (ursprung, d) in bloecke(held, paket) {
        if !sprachschriftwahl_gueltig(paket, heldenreferenz_id(ursprung).expect("aufgelöst"), d) {
            continue;
        }
        let fremd = fremdgruppen(held, paket, d);
        let schrift = schriftgruppen(held, paket, ursprung, d, &fremd);
        for (g, s) in fremd.into_iter().zip(&d.fremdsprachen) {
            angebote.push(Paketwahlangebot {
                ursprung: ursprung.clone(),
                gruppe: g,
                titel: Some(format!(
                    "{}: {} verschiedene Fremdsprachen jeweils +{} (ohne Muttersprache)",
                    d.beschreibung, s.anzahl, s.bonus
                )),
            });
        }
        for (i, g) in schrift.into_iter().enumerate() {
            let hinweis = if g.optionen.is_empty() {
                " – keine belegte Zuordnung verfügbar"
            } else {
                " – ausdrücklich wählen"
            };
            let titel = if i == 0 {
                format!(
                    "Schrift der Muttersprache +{}{hinweis}",
                    d.mutterschrift.bonus
                )
            } else {
                format!(
                    "Passende Schrift einer bekannten Sprache +{}{hinweis}",
                    d.weitere_schrift.bonus
                )
            };
            angebote.push(Paketwahlangebot {
                ursprung: ursprung.clone(),
                gruppe: g,
                titel: Some(titel),
            });
        }
    }
    angebote
}

fn werte(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    ursprung: &Katalogreferenz,
    d: &SprachSchriftwahl,
) -> Result<BTreeMap<KatalogId, i32>, &'static str> {
    let mutter = muttersprache(held, paket)?;
    match d.schriftbindungen.get(mutter).map(|b| b.status) {
        Some(Schriftbindungsstatus::Belegt) => {}
        Some(Schriftbindungsstatus::Schriftlos) => {
            return Err("SPRACHSCHRIFTWAHL_MUTTERSPRACHE_SCHRIFTLOS")
        }
        _ => return Err("SPRACHSCHRIFTWAHL_SCHRIFTBINDUNG_UNGEKLAERT"),
    }
    let fremd = fremdgruppen(held, paket, d);
    let mut werte = fremdwerte(held, ursprung, &fremd)?;
    let schrift = schriftgruppen(held, paket, ursprung, d, &fremd);
    let erlaubte = fremd
        .iter()
        .chain(&schrift)
        .map(|g| &g.id)
        .collect::<BTreeSet<_>>();
    let prefix = format!("{}-", d.id.as_str());
    if held.auswahlen.iter().flat_map(|a| &a.paketwahlen).any(|w| {
        gleicher_ursprung(&w.ursprung, ursprung)
            && w.wahlgruppen_id.as_str().starts_with(&prefix)
            && !erlaubte.contains(&w.wahlgruppen_id)
            && (!w.gewaehlt.is_empty() || w.punkteverteilung.is_some())
    }) {
        return Err("SPRACHSCHRIFTWAHL_VERALTET");
    }
    for g in &schrift {
        let Wertausdruck::Ganzzahl { wert } = g.wert_je_wahl else {
            unreachable!();
        };
        for id in auswahl(held, ursprung, g)? {
            *werte.entry(id).or_default() += wert;
        }
    }
    Ok(werte)
}

impl Auswertung {
    pub(super) fn pruefe_sprachschriftmaximum(&mut self, paket: &Regelpaket, id: &KatalogId) {
        let Some(Fertigkeitseintrag::Talent { probe, .. }) = paket.kataloge.fertigkeit.get(id)
        else {
            return;
        };
        let komplexitaet = match probe {
            Talentprobe::Sprache { komplexitaet, .. }
            | Talentprobe::Schrift { komplexitaet, .. } => i32::from(*komplexitaet),
            _ => return,
        };
        if let Some(t) = self.held.talente.as_ref().and_then(|ts| ts.get(id)) {
            if t.endwert > komplexitaet {
                self.fehler(PROFESSION_REGEL, "SPRACHSCHRIFTWAHL_KOMPLEXITAET_UEBERSCHRITTEN",
                    &format!("/talente/{}/endwert", id.as_str()),
                    &format!("Der Sprach-/Schriftwert {} überschreitet die Komplexität {komplexitaet}. Boni werden nicht still gekürzt oder umverteilt; korrigiere die Auswahl oder Steigerungen.", t.endwert));
            }
        }
    }

    pub(super) fn pruefe_sprachschriftmaxima(&mut self, paket: &Regelpaket) {
        let eingabe = self.held.clone();
        for (ursprung, d) in bloecke(&eingabe, paket) {
            let Ok(boni) = werte(&eingabe, paket, ursprung, d) else {
                continue;
            };
            for id in boni.keys() {
                self.pruefe_sprachschriftmaximum(paket, id);
            }
        }
    }

    pub(super) fn werte_sprachschriftwahlen_aus(&mut self, paket: &Regelpaket) {
        let eingabe = self.held.clone();
        for (ursprung, d) in bloecke(&eingabe, paket) {
            match werte(&eingabe, paket, ursprung, d) {
                Ok(werte) => {
                    for (id, wert) in werte {
                        self.fuege_fertigkeitswert_hinzu(&id, wert, false, paket);
                    }
                }
                Err(code) => {
                    let detail = match code {
                        "SPRACHSCHRIFTWAHL_MUTTERSPRACHE_FEHLT" => "Die Kultur legt keine aufgelöste Muttersprache fest.",
                        "SPRACHSCHRIFTWAHL_MUTTERSPRACHE_MEHRDEUTIG" => "Die Kultur enthält mehrere Muttersprachen; ihre Bindung ist ungeklärt.",
                        "SPRACHSCHRIFTWAHL_MUTTERSPRACHE_SCHRIFTLOS" => "Die Muttersprache ist schriftlos. Für diese Pflichtschrift ist keine Ersatzregel belegt.",
                        "SPRACHSCHRIFTWAHL_SCHRIFTBINDUNG_UNGEKLAERT" => "Die Schrift der Muttersprache ist nicht eindeutig belegt; der Kontext bleibt offen.",
                        _ => "Wähle alle geforderten verschiedenen Fremdsprachen und beide belegten Schriften. Die Muttersprache ist kein Fremdsprachenziel. Dieselbe passende Schrift darf beide Schriftboni erhalten.",
                    };
                    self.fehler(PROFESSION_REGEL, code, "/auswahlen/paketwahlen", &format!("{}: {detail} Erst die vollständige gültige Wahl vergibt die Paketboni.", d.beschreibung));
                }
            }
        }
    }
}
