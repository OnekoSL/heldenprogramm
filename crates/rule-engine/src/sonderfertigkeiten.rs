use std::collections::BTreeSet;

use super::*;

pub(super) fn doppelte_lernkosten(h: &Heldenentwurf, p: &Regelpaket, sf: &KatalogId) -> bool {
    p.manifest.schema_version.wert() >= 50
        && h.nachteile
            .iter()
            .flatten()
            .filter(|m| m.voraussetzungen_erfuellt)
            .filter_map(|m| {
                p.kataloge
                    .merkmal
                    .get(heldenreferenz_id(&m.katalog)?)?
                    .doppelte_lernkosten()
            })
            .flatten()
            .any(|r| regeldatenreferenz_id(r) == Some(sf))
}

/// Wirkungen für die Ausgabe und explizite Anwendungsabfragen. Kurzregeln
/// bleiben beschreibend und werden nicht als ausgeführte Mechanik ausgegeben.
#[derive(Debug, Clone, PartialEq)]
pub struct AngewandteSonderfertigkeitswirkung {
    pub sonderfertigkeit: KatalogId,
    pub variante: Option<KatalogId>,
    pub wirkung: Sonderfertigkeitswirkung,
}

pub fn sonderfertigkeitswirkungen(
    held: &Heldenentwurf,
    paket: &Regelpaket,
) -> Vec<AngewandteSonderfertigkeitswirkung> {
    let mut gesehen = BTreeSet::new();
    held.sonderfertigkeiten
        .iter()
        .enumerate()
        .filter(|(i, sf)| {
            sf.erworben && sf.einsetzbar && ist_einsetzbar(*i, held, paket, &mut BTreeSet::new())
        })
        .filter_map(|(_, sf)| {
            heldenreferenz_id(&sf.katalog)
                .map(|id| (id, sf.variante.as_ref().and_then(heldenreferenz_id)))
        })
        .filter(|(id, variante)| gesehen.insert(((*id).clone(), variante.cloned())))
        .filter_map(|(id, variante)| {
            paket
                .kataloge
                .sonderfertigkeit
                .get(id)
                .map(|s| (id, variante, s))
        })
        .flat_map(|(id, variante, sf)| {
            sf.wirkungen
                .iter()
                .chain(
                    sf.varianten
                        .iter()
                        .filter(move |v| Some(&v.id) == variante)
                        .flat_map(|v| v.wirkungen.iter()),
                )
                .map(move |wirkung| AngewandteSonderfertigkeitswirkung {
                    sonderfertigkeit: id.clone(),
                    variante: variante.cloned(),
                    wirkung: wirkung.clone(),
                })
        })
        .collect()
}

/// Direkte Boni der erworbenen, einsetzbaren waffenlosen Stile. Der gemeinsame
/// Höchstbonus gilt je Talent und getrennt für Attacke und Parade.
pub fn waffenlose_stilboni(
    held: &Heldenentwurf,
    paket: &Regelpaket,
) -> BTreeMap<KatalogId, (i32, i32)> {
    let mut boni = BTreeMap::new();
    for wirkung in sonderfertigkeitswirkungen(held, paket) {
        if let Sonderfertigkeitswirkung::WaffenloserStilbonus {
            talent:
                RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Fertigkeit,
                    id,
                },
            attacke,
            parade,
        } = wirkung.wirkung
        {
            let bonus = boni.entry(id).or_insert((0, 0));
            bonus.0 = (bonus.0 + i32::from(attacke)).min(2);
            bonus.1 = (bonus.1 + i32::from(parade)).min(2);
        }
    }
    boni
}

pub fn ausweichbonus(held: &Heldenentwurf, paket: &Regelpaket) -> i32 {
    sonderfertigkeitswirkungen(held, paket)
        .iter()
        .filter_map(|w| match w.wirkung {
            Sonderfertigkeitswirkung::Ausweichbonus { wert } => Some(i32::from(wert)),
            _ => None,
        })
        .sum()
}

/// Balance und ihre enthaltene schwächere SF sind Alternativen, keine
/// kumulierbaren Quellen derselben Erleichterung.
pub fn proben_erleichterung(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    anlass: Sonderfertigkeitsanlass,
    fertigkeit: Option<&KatalogId>,
    eigenschaft: Option<RegelEigenschaft>,
) -> i16 {
    if anlass == Sonderfertigkeitsanlass::Gelaende {
        return 0;
    }
    let mut werte = Vec::new();
    for wirkung in sonderfertigkeitswirkungen(held, paket) {
        if let Sonderfertigkeitswirkung::ProbenErleichterung {
            anlass: a,
            fertigkeiten,
            eigenschaften,
            wert,
        } = wirkung.wirkung
        {
            if a == anlass && ziel_passt(&fertigkeiten, &eigenschaften, fertigkeit, eigenschaft) {
                werte.push(wert);
            }
        }
    }
    for merkmal in held
        .vorteile
        .iter()
        .chain(held.nachteile.iter())
        .flatten()
        .filter(|m| m.voraussetzungen_erfuellt)
    {
        if let Some(definition) =
            heldenreferenz_id(&merkmal.katalog).and_then(|id| paket.kataloge.merkmal.get(id))
        {
            for wirkung in &definition.wirkungen {
                if let Merkmalswirkung::ProbenErleichterung {
                    anlass: a,
                    fertigkeiten,
                    eigenschaften,
                    wert,
                } = wirkung
                {
                    if *a == anlass
                        && ziel_passt(fertigkeiten, eigenschaften, fertigkeit, eigenschaft)
                    {
                        werte.push(*wert);
                    }
                }
            }
        }
    }
    werte.into_iter().max().unwrap_or(0)
}

fn ziel_passt(
    fertigkeiten: &[RegeldatenKatalogreferenz],
    eigenschaften: &[RegelEigenschaft],
    fertigkeit: Option<&KatalogId>,
    eigenschaft: Option<RegelEigenschaft>,
) -> bool {
    fertigkeit.is_some_and(|id| {
        fertigkeiten
            .iter()
            .any(|f| regeldatenreferenz_id(f) == Some(id))
    }) || eigenschaft.is_some_and(|e| eigenschaften.contains(&e))
}

pub(super) fn einsetzbare_auswahl(held: &Heldenentwurf) -> BTreeSet<(Katalogart, KatalogId)> {
    let mut ids = ausgewaehlte_ids(held);
    ids.retain(|(art, id)| {
        *art != Katalogart::Sonderfertigkeit
            || held
                .sonderfertigkeiten
                .iter()
                .any(|s| heldenreferenz_id(&s.katalog) == Some(id) && s.erworben && s.einsetzbar)
    });
    for m in held
        .vorteile
        .iter()
        .chain(held.nachteile.iter())
        .flatten()
        .filter(|m| !m.voraussetzungen_erfuellt)
    {
        if let Some(id) = heldenreferenz_id(&m.katalog) {
            ids.remove(&(Katalogart::Merkmal, id.clone()));
        }
    }
    ids
}

/// Bei einer enthaltenen Ortskenntnis begründet das Paket die Kenntnis.
/// Die konkrete Örtlichkeit bleibt als Auswahl oder Benennung erforderlich.
pub fn enthaltene_ortskenntnis(
    sf: &Sonderfertigkeitszustand,
    definition: &Sonderfertigkeitseintrag,
) -> bool {
    definition.freie_auspraegung.is_some()
        && sf.erworben
        && sf.zahlungswaehrung == Zahlungswaehrung::Enthalten
        && matches!(
            sf.herkunft,
            Sonderfertigkeitsherkunft::Rasse
                | Sonderfertigkeitsherkunft::Kultur
                | Sonderfertigkeitsherkunft::Profession
        )
}

pub(super) fn lernbeleg_genuegt(
    sf: &Sonderfertigkeitszustand,
    definition: &Sonderfertigkeitseintrag,
) -> bool {
    if enthaltene_ortskenntnis(sf, definition) {
        return true;
    }
    if sf.lernbeleg.as_ref().is_some_and(|b| b.reisebeleg) {
        return definition.reisebeleg_erlaubt
            && sf
                .lernbeleg
                .as_ref()
                .is_some_and(|b| b.anerkannt && !b.begruendung.trim().is_empty());
    }
    definition.aufenthalt_monate.is_none_or(|minimum| {
        sf.lernbeleg.as_ref().is_some_and(|b| {
            b.monate >= minimum
                && (!b.laengere_unterbrechungen
                    || (b.anerkannt && !b.begruendung.trim().is_empty()))
        })
    })
}

pub(super) fn auspraegung_genuegt(
    sf: &Sonderfertigkeitszustand,
    definition: &Sonderfertigkeitseintrag,
) -> bool {
    if let Some(text) = &sf.freie_auspraegung {
        return definition.freie_auspraegung.is_some()
            && sf.variante.is_none()
            && !text.trim().is_empty()
            && text.chars().count() <= 200
            && !text.chars().any(char::is_control);
    }
    if let Some(id) = sf.variante.as_ref().and_then(heldenreferenz_id) {
        return definition.varianten.iter().any(|v| &v.id == id);
    }
    definition.freie_auspraegung.is_none()
        && !definition.exklusive_variantenwahl
        && (definition.varianten.is_empty()
            || (definition.aufenthalt_monate.is_none()
                && definition.kosten.erwerbsstaffel.is_none()))
}

fn normalisiert(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub(super) fn auspraegungsschluessel(
    sf: &Sonderfertigkeitszustand,
    definition: &Sonderfertigkeitseintrag,
) -> String {
    if let Some(text) = &sf.freie_auspraegung {
        let name = normalisiert(text);
        if let Some(v) = definition
            .varianten
            .iter()
            .find(|v| normalisiert(&v.anzeig_name) == name)
        {
            return format!("variante:{}", v.id.as_str());
        }
        return format!("benannt:{name}");
    }
    sf.variante
        .as_ref()
        .and_then(heldenreferenz_id)
        .map(|id| format!("variante:{}", id.as_str()))
        .unwrap_or_default()
}

pub(super) fn variantenreferenz_genuegt(sf: &Sonderfertigkeitszustand, paket: &Regelpaket) -> bool {
    if sf.freie_auspraegung.is_some()
        && (sf.variante.is_some()
            || heldenreferenz_id(&sf.katalog)
                .and_then(|id| paket.kataloge.sonderfertigkeit.get(id))
                .is_none_or(|d| d.freie_auspraegung.is_none()))
    {
        return false;
    }
    sf.variante.as_ref().is_none_or(|variante| {
        matches!(variante, Katalogreferenz::Aufgeloest { katalogart: Katalogart::Sonderfertigkeit, katalogversion, .. }
            if heldenreferenz_id(&sf.katalog).and_then(|id| paket.referenzindex.sonderfertigkeit.get(id))
                .is_some_and(|index| &index.katalogversion == katalogversion))
    })
}

pub(super) fn ist_einsetzbar(
    index: usize,
    held: &Heldenentwurf,
    paket: &Regelpaket,
    besucht: &mut BTreeSet<usize>,
) -> bool {
    let sf = &held.sonderfertigkeiten[index];
    if !sf.erworben || !besucht.insert(index) {
        return false;
    }
    let gueltig = (|| {
        let id = heldenreferenz_id(&sf.katalog)?;
        let definition = paket.kataloge.sonderfertigkeit.get(id)?;
        if definition.merkmalskenntnis.is_some()
            && merkmalskenntnisse::hindernis(index, held, paket).is_some()
        {
            return Some(false);
        }
        if definition.magische_ausbildung.is_some()
            && magische_ausbildung::hindernis(index, held, paket).is_some()
        {
            return Some(false);
        }
        if !variantenreferenz_genuegt(sf, paket) {
            return Some(false);
        }
        let variante = sf.variante.as_ref().and_then(heldenreferenz_id);
        let profil = variante.and_then(|id| definition.varianten.iter().find(|v| &v.id == id));
        if !auspraegung_genuegt(sf, definition) {
            return Some(false);
        }
        if definition.exklusive_variantenwahl
            && held.sonderfertigkeiten.iter().any(|andere| {
                andere.erworben
                    && heldenreferenz_id(&andere.katalog) == Some(id)
                    && andere.variante.as_ref().and_then(heldenreferenz_id) != variante
            })
        {
            return Some(false);
        }
        if !lernbeleg_genuegt(sf, definition) {
            return Some(false);
        }
        let kontext = Auswertungskontext {
            held,
            gewaehlt: ausgewaehlte_ids(held),
            magiestatus: magiestatus(paket, held),
        };
        Some(
            definition
                .voraussetzungen
                .iter()
                .chain(profil.into_iter().flat_map(|v| v.voraussetzungen.iter()))
                .all(|b| bedingung_genuegt(b, held, paket, besucht, &kontext)),
        )
    })()
    .unwrap_or(false);
    besucht.remove(&index);
    gueltig
}

fn bedingung_genuegt(
    b: &Bedingung,
    held: &Heldenentwurf,
    paket: &Regelpaket,
    besucht: &mut BTreeSet<usize>,
    kontext: &Auswertungskontext<'_>,
) -> bool {
    match b {
        Bedingung::Alle { bedingungen } => bedingungen
            .iter()
            .all(|b| bedingung_genuegt(b, held, paket, besucht, kontext)),
        Bedingung::MindestensEine { bedingungen } => bedingungen
            .iter()
            .any(|b| bedingung_genuegt(b, held, paket, besucht, kontext)),
        Bedingung::Nicht { bedingung } => {
            !bedingung_genuegt(bedingung, held, paket, besucht, kontext)
        }
        Bedingung::Katalogauswahl {
            referenz:
                RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Sonderfertigkeit,
                    id,
                },
            gewaehlt,
        } => {
            held.sonderfertigkeiten.iter().enumerate().any(|(i, s)| {
                heldenreferenz_id(&s.katalog) == Some(id) && ist_einsetzbar(i, held, paket, besucht)
            }) == *gewaehlt
        }
        _ => matches!(pruefe_bedingung(b, kontext), Ok(true)),
    }
}

pub fn proben_erleichterung_im_gelaende(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    gelaende: &KatalogId,
    fertigkeit: &KatalogId,
) -> i16 {
    sonderfertigkeitswirkungen(held, paket)
        .iter()
        .filter(|w| w.variante.as_ref() == Some(gelaende))
        .filter_map(|w| match &w.wirkung {
            Sonderfertigkeitswirkung::ProbenErleichterung {
                anlass: Sonderfertigkeitsanlass::Gelaende,
                fertigkeiten,
                wert,
                ..
            } if fertigkeiten
                .iter()
                .any(|f| regeldatenreferenz_id(f) == Some(fertigkeit)) =>
            {
                Some(*wert)
            }
            _ => None,
        })
        .max()
        .unwrap_or(0)
}

pub(super) fn verschiebe_spalte(spalte: Steigerungsspalte, verschiebung: i16) -> Steigerungsspalte {
    let spalten = [
        Steigerungsspalte::APlus,
        Steigerungsspalte::A,
        Steigerungsspalte::B,
        Steigerungsspalte::C,
        Steigerungsspalte::D,
        Steigerungsspalte::E,
        Steigerungsspalte::F,
        Steigerungsspalte::G,
        Steigerungsspalte::H,
    ];
    let index = spalten.iter().position(|s| *s == spalte).unwrap() as i16;
    spalten[(index + verschiebung).clamp(0, 8) as usize]
}
