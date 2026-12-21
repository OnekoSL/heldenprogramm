use std::collections::BTreeSet;

use super::*;

const WAHLGRUPPENPRAEFIX: &str = "sf-ersatzverbilligung-";

/// Reservierte Auswahlgruppen für übertragene Paketverbilligungen.
pub fn ist_ersatzverbilligungswahl(wahl: &Paketwahl) -> bool {
    wahl.wahlgruppen_id.as_str().starts_with(WAHLGRUPPENPRAEFIX)
}

/// Angebote aus den kanonisch rekonstruierten Vergaben und ihren Listenpreisen.
pub fn ersatzverbilligungsangebote(
    held: &Heldenentwurf,
    paket: &Regelpaket,
) -> Result<Vec<Paketwahlangebot>, Regelenginefehler> {
    if paket.manifest.schema_version.wert() < 26
        || held.auswahlen.as_ref().is_none_or(|a| a.kultur.is_none())
        || paket
            .kataloge
            .sonderfertigkeit
            .values()
            .all(|s| s.ersatzverbilligungsziele.is_empty())
    {
        return Ok(Vec::new());
    }
    Ok(werte_geprueftes_paket_aus(held, paket, false)?.ersatzverbilligungsangebote)
}

fn listenpreis(
    definition: &Sonderfertigkeitseintrag,
    kontext: &Auswertungskontext<'_>,
) -> Option<f64> {
    match werte_ausdruck_aus(&definition.kosten.ap_berechnung, kontext).ok()? {
        Ausdruckswert::Zahl(preis) if preis.is_finite() && preis > 0.0 => Some(preis),
        _ => None,
    }
}

fn passende_auswahl(wahl: &Paketwahl, angebot: &Paketwahlangebot) -> bool {
    wahl.ursprung == angebot.ursprung && wahl.wahlgruppen_id == angebot.gruppe.id
}

/// Diese Variante ist eine Ableitung der separat gespeicherten Ersatzwahl.
/// Käufe, Lernbelege und freie Benennungen bleiben echte Benutzereingaben.
pub(super) fn ist_abgeleiteter_ersatzrabatt(
    sf: &Sonderfertigkeitszustand,
    paket: &Regelpaket,
    auswahlen: Option<&Auswahlen>,
) -> bool {
    if sf.erworben
        || sf.lernbeleg.is_some()
        || sf.freie_auspraegung.is_some()
        || sf.herkunft != Sonderfertigkeitsherkunft::Kultur
    {
        return false;
    }
    // Die Paketwahl ist die eigentliche Eingabe. Ihre exakt übereinstimmende
    // Ausgabe bleibt auch dann abgeleitet, wenn das neue Paket das Ziel oder
    // dessen Variante entfernt hat. Der Abgleich meldet den Verlust der Wahl.
    if auswahlen
        .into_iter()
        .flat_map(|a| &a.paketwahlen)
        .any(|wahl| {
            let Some(quelle) = wahl
                .wahlgruppen_id
                .as_str()
                .strip_prefix(WAHLGRUPPENPRAEFIX)
            else {
                return false;
            };
            let Katalogreferenz::Aufgeloest {
                katalogart: Katalogart::Kultur,
                id: kultur,
                ..
            } = &wahl.ursprung
            else {
                return false;
            };
            wahl.gewaehlt.as_slice() == std::slice::from_ref(&sf.katalog)
                && wahl.punkteverteilung.is_none()
                && wahl.sonderfertigkeitsvariante == sf.variante
                && sf.instanz_id.as_str() == format!("paket-rabatt:{quelle}")
                && sf.rabattquellen.iter().any(|beleg| {
                    beleg.as_str() == format!("ersatzverbilligung:{}:{quelle}", kultur.as_str())
                })
        })
    {
        return true;
    }
    let Some(quelle) = sf
        .instanz_id
        .as_str()
        .strip_prefix("paket-rabatt:")
        .and_then(|id| KatalogId::neu(id).ok())
        .and_then(|id| paket.kataloge.sonderfertigkeit.get(&id))
    else {
        return false;
    };
    let Some(ziel) = heldenreferenz_id(&sf.katalog) else {
        return false;
    };
    if heldenreferenz_aus_index(paket, Katalogart::Sonderfertigkeit, ziel).as_ref()
        != Some(&sf.katalog)
        || sf.variante.as_ref().is_some_and(|variante| {
            heldenreferenz_id(variante)
                .and_then(|id| paket_sonderfertigkeiten::variantenreferenz(paket, ziel, id))
                .as_ref()
                != Some(variante)
        })
    {
        return false;
    }
    quelle.ersatzverbilligung_uebertragbar
        && quelle
            .ersatzverbilligungsziele
            .iter()
            .any(|ziel| regeldatenreferenz_id(ziel) == heldenreferenz_id(&sf.katalog))
        && sf.rabattquellen.iter().any(|beleg| {
            beleg
                .as_str()
                .strip_prefix("ersatzverbilligung:")
                .is_some_and(|rest| {
                    rest.split_once(':').is_some_and(|(kultur, id)| {
                        id == quelle.id.as_str()
                            && KatalogId::neu(kultur)
                                .ok()
                                .is_some_and(|id| paket.kataloge.kultur.contains_key(&id))
                    })
                })
        })
}

fn ziel_der_wahl(
    wahl: &Paketwahl,
    angebot: &Paketwahlangebot,
    paket: &Regelpaket,
) -> Option<(Katalogreferenz, Option<Katalogreferenz>)> {
    let [ziel] = wahl.gewaehlt.as_slice() else {
        return None;
    };
    if wahl.punkteverteilung.is_some() {
        return None;
    }
    let id = heldenreferenz_id(ziel)?;
    let kanonisch = heldenreferenz_aus_index(paket, Katalogart::Sonderfertigkeit, id)?;
    if !(ziel == &kanonisch
        && angebot
            .gruppe
            .optionen
            .iter()
            .any(|option| regeldatenreferenz_id(option) == Some(id)))
    {
        return None;
    }
    let definition = paket.kataloge.sonderfertigkeit.get(id)?;
    let variante = match &wahl.sonderfertigkeitsvariante {
        None => None,
        Some(variante) if definition.exklusive_variantenwahl => {
            let erwartet = paket_sonderfertigkeiten::variantenreferenz(
                paket,
                id,
                heldenreferenz_id(variante)?,
            )?;
            if variante != &erwartet {
                return None;
            }
            Some(erwartet)
        }
        Some(_) => return None,
    };
    Some((kanonisch, variante))
}

impl Auswertung {
    pub(super) fn uebertrage_ersatzverbilligungen(
        &mut self,
        kontext_held: &mut Heldenentwurf,
        enthaltene: &BTreeSet<(KatalogId, String)>,
        paket: &Regelpaket,
    ) {
        if paket.manifest.schema_version.wert() < 26 {
            return;
        }
        let Some(auswahl) = &kontext_held.auswahlen else {
            return;
        };
        let Some(
            ursprung @ Katalogreferenz::Aufgeloest {
                katalogart: Katalogart::Kultur,
                id: kultur,
                ..
            },
        ) = auswahl.kultur.as_ref()
        else {
            return;
        };
        let kontext = Auswertungskontext {
            held: kontext_held,
            gewaehlt: sonderfertigkeiten::einsetzbare_auswahl(kontext_held),
            magiestatus: magiestatus(paket, kontext_held),
        };
        let ist_kulturrabatt = |sf: &Sonderfertigkeitszustand| {
            sf.herkunft == Sonderfertigkeitsherkunft::Kultur
                && !sf.erworben
                && sf.freie_auspraegung.is_none()
                && sf.lernbeleg.is_none()
                && sf
                    .rabattquellen
                    .iter()
                    .any(|r| r.as_str() == "paketverbilligung")
        };
        let sonderfertigkeiten = &kontext_held.sonderfertigkeiten;
        let mut uebertragungen = Vec::new();
        for (ordinal, sf) in sonderfertigkeiten.iter().enumerate() {
            if !ist_kulturrabatt(sf) || self.ungueltige_paket_sf.contains(sf.instanz_id.as_str()) {
                continue;
            }
            let Some(id) = heldenreferenz_id(&sf.katalog) else {
                continue;
            };
            let Some(quelle) = paket
                .kataloge
                .sonderfertigkeit
                .get(id)
                .filter(|definition| !definition.ersatzverbilligungsziele.is_empty())
            else {
                continue;
            };
            // Nur eine feste, vollständig abgeleitete Kulturvergabe umlegen.
            // Die Wahl einer anderen Variante und Lernbelege bleiben Eingaben.
            let (schluessel, name) = if quelle.varianten.is_empty() && sf.variante.is_none() {
                (id.as_str().to_owned(), quelle.anzeig_name.clone())
            } else {
                let Some(bindung) = self.paket_sf_bindungen.get(sf.instanz_id.as_str()) else {
                    continue;
                };
                let Sonderfertigkeitsparameterbindung::Fest { id: fest } = &bindung.parameter
                else {
                    continue;
                };
                let Some(v) = quelle.varianten.iter().find(|v| &v.id == fest) else {
                    continue;
                };
                if sf.variante.as_ref().and_then(heldenreferenz_id) != Some(fest) {
                    continue;
                }
                (
                    format!("{}-{}", id.as_str(), fest.as_str()),
                    v.anzeig_name.clone(),
                )
            };
            if !sonderfertigkeiten.iter().any(|enthalten| {
                enthalten.erworben
                    && enthalten.zahlungswaehrung == Zahlungswaehrung::Enthalten
                    && matches!(
                        enthalten.herkunft,
                        Sonderfertigkeitsherkunft::Rasse
                            | Sonderfertigkeitsherkunft::Kultur
                            | Sonderfertigkeitsherkunft::Profession
                    )
                    && enthalten.variante == sf.variante
                    && enthalten.freie_auspraegung.is_none()
                    && heldenreferenz_id(&enthalten.katalog) == Some(id)
            }) || sonderfertigkeiten
                .iter()
                .filter(|weiterer| {
                    ist_kulturrabatt(weiterer)
                        && weiterer.variante == sf.variante
                        && heldenreferenz_id(&weiterer.katalog) == Some(id)
                })
                .count()
                != 1
            {
                continue;
            }
            let Some(quellpreis) = listenpreis(quelle, &kontext) else {
                continue;
            };
            let optionen = quelle
                .ersatzverbilligungsziele
                .iter()
                .filter(|referenz| {
                    let Some(ziel) = regeldatenreferenz_id(referenz) else {
                        return false;
                    };
                    paket
                        .kataloge
                        .sonderfertigkeit
                        .get(ziel)
                        .is_some_and(|definition| {
                            !(if definition.exklusive_variantenwahl {
                                enthaltene.iter().any(|(id, _)| id == ziel)
                            } else {
                                enthaltene.contains(&(ziel.clone(), String::new()))
                            }) && listenpreis(definition, &kontext)
                                .is_some_and(|preis| (preis - quellpreis).abs() < f64::EPSILON)
                        })
                })
                .cloned()
                .collect::<Vec<_>>();
            if optionen.is_empty() {
                continue;
            }
            let angebot = Paketwahlangebot {
                ursprung: ursprung.clone(),
                titel: Some(format!("Ersatzverbilligung: {name}")),
                gruppe: Wahlgruppe {
                    id: KatalogId::neu(format!("{WAHLGRUPPENPRAEFIX}{schluessel}"))
                        .expect("stabile Ersatzverbilligungsgruppe"),
                    minimum: 1,
                    maximum: 1,
                    verschieden: true,
                    ausschluss_wahlgruppen: BTreeSet::new(),
                    ausgeschlossene_optionen: BTreeSet::new(),
                    optionen,
                    wert_je_wahl: Wertausdruck::Ganzzahl { wert: 0 },
                    punktebudget: None,
                    maximum_pro_option: None,
                    ziel_muss_aktiv_sein: false,
                },
            };
            let mut wahlen = auswahl
                .paketwahlen
                .iter()
                .filter(|wahl| passende_auswahl(wahl, &angebot));
            if let Some(wahl) = wahlen.next() {
                let einzeln = wahlen.next().is_none();
                if let Some((ziel, variante)) = einzeln
                    .then(|| ziel_der_wahl(wahl, &angebot, paket))
                    .flatten()
                {
                    // Ein bewusst offen gespeichertes Ziel bleibt ohne Rabatt,
                    // bis seine erforderliche Variante ausdrücklich feststeht.
                    if variante.is_none()
                        && heldenreferenz_id(&ziel)
                            .and_then(|id| paket.kataloge.sonderfertigkeit.get(id))
                            .is_some_and(|d| d.exklusive_variantenwahl)
                    {
                        self.ersatzverbilligungsangebote.push(angebot);
                        continue;
                    }
                    let beleg = Rabattbeleg::neu(format!(
                        "ersatzverbilligung:{}:{}",
                        kultur.as_str(),
                        schluessel
                    ))
                    .expect("stabiler Rabattbeleg");
                    let instanz = if sf.variante.is_some() {
                        InstanzId::neu(format!("paket-rabatt:{schluessel}"))
                            .expect("Ersatz aus fester Variante")
                    } else {
                        sf.instanz_id.clone()
                    };
                    uebertragungen.push((ordinal, ziel, variante, beleg, instanz));
                } else if !einzeln
                    || !wahl.gewaehlt.is_empty()
                    || wahl.punkteverteilung.is_some()
                    || wahl.sonderfertigkeitsvariante.is_some()
                {
                    self.fehler(
                        SF_REGEL,
                        "SF_ERSATZVERBILLIGUNG_WAHL_UNGUELTIG",
                        &format!("/sonderfertigkeiten/{ordinal}"),
                        "Wähle genau eine gleichwertige Sonderfertigkeit für diese Ersatzverbilligung.",
                    );
                }
            }
            self.ersatzverbilligungsangebote.push(angebot);
        }
        for (ordinal, ziel, variante, beleg, instanz) in uebertragungen {
            for sf in [
                &mut self.held.sonderfertigkeiten[ordinal],
                &mut kontext_held.sonderfertigkeiten[ordinal],
            ] {
                sf.instanz_id = instanz.clone();
                sf.katalog = ziel.clone();
                sf.variante = variante.clone();
                sf.rabattquellen.push(beleg.clone());
            }
        }
    }
}

pub(super) fn aktive_ersatzverbilligungswahl(
    wahl: &Paketwahl,
    angebote: &[Paketwahlangebot],
    paket: &Regelpaket,
) -> bool {
    angebote.iter().any(|angebot| {
        passende_auswahl(wahl, angebot)
            && (wahl.gewaehlt.is_empty()
                && wahl.punkteverteilung.is_none()
                && wahl.sonderfertigkeitsvariante.is_none()
                || ziel_der_wahl(wahl, angebot, paket).is_some())
    })
}
