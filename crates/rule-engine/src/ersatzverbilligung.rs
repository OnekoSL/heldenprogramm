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

fn ziel_der_wahl(
    wahl: &Paketwahl,
    angebot: &Paketwahlangebot,
    paket: &Regelpaket,
) -> Option<Katalogreferenz> {
    let [ziel] = wahl.gewaehlt.as_slice() else {
        return None;
    };
    if wahl.punkteverteilung.is_some() {
        return None;
    }
    let id = heldenreferenz_id(ziel)?;
    let kanonisch = heldenreferenz_aus_index(paket, Katalogart::Sonderfertigkeit, id)?;
    (ziel == &kanonisch
        && angebot
            .gruppe
            .optionen
            .iter()
            .any(|option| regeldatenreferenz_id(option) == Some(id)))
    .then_some(kanonisch)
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
                && sf.variante.is_none()
                && sf.freie_auspraegung.is_none()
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
            if !sonderfertigkeiten.iter().any(|enthalten| {
                enthalten.erworben
                    && enthalten.zahlungswaehrung == Zahlungswaehrung::Enthalten
                    && matches!(
                        enthalten.herkunft,
                        Sonderfertigkeitsherkunft::Rasse
                            | Sonderfertigkeitsherkunft::Kultur
                            | Sonderfertigkeitsherkunft::Profession
                    )
                    && enthalten.variante.is_none()
                    && enthalten.freie_auspraegung.is_none()
                    && heldenreferenz_id(&enthalten.katalog) == Some(id)
            }) || sonderfertigkeiten
                .iter()
                .filter(|weiterer| {
                    ist_kulturrabatt(weiterer) && heldenreferenz_id(&weiterer.katalog) == Some(id)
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
                    !enthaltene.contains(&(ziel.clone(), String::new()))
                        && paket
                            .kataloge
                            .sonderfertigkeit
                            .get(ziel)
                            .is_some_and(|definition| {
                                listenpreis(definition, &kontext)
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
                titel: Some(format!("Ersatzverbilligung: {}", quelle.anzeig_name)),
                gruppe: Wahlgruppe {
                    id: KatalogId::neu(format!("{WAHLGRUPPENPRAEFIX}{}", id.as_str()))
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
                if let Some(ziel) = einzeln
                    .then(|| ziel_der_wahl(wahl, &angebot, paket))
                    .flatten()
                {
                    let beleg = Rabattbeleg::neu(format!(
                        "ersatzverbilligung:{}:{}",
                        kultur.as_str(),
                        id.as_str()
                    ))
                    .expect("stabiler Rabattbeleg");
                    uebertragungen.push((ordinal, ziel, beleg));
                } else if !einzeln || !wahl.gewaehlt.is_empty() || wahl.punkteverteilung.is_some() {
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
        for (ordinal, ziel, beleg) in uebertragungen {
            let sf = &mut self.held.sonderfertigkeiten[ordinal];
            sf.katalog = ziel.clone();
            sf.rabattquellen.push(beleg.clone());
            kontext_held.sonderfertigkeiten[ordinal].katalog = ziel;
            kontext_held.sonderfertigkeiten[ordinal]
                .rabattquellen
                .push(beleg);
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
            && (wahl.gewaehlt.is_empty() && wahl.punkteverteilung.is_none()
                || ziel_der_wahl(wahl, angebot, paket).is_some())
    })
}
