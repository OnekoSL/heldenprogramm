//! Der Besitz einer Merkmalskenntnis und das Angebot zum Kauf sind getrennt.
//! Eine Wahl speichert die konkrete SF, niemals eine errechnete Lernspalte.
use super::*;
use std::collections::BTreeSet;
use Sonderfertigkeitsvergabeart::{Automatisch, Verbilligt};
use Zaubermerkmalart::Elementar;

fn kenntnis<'a>(paket: &'a Regelpaket, id: &KatalogId) -> Option<&'a Zaubermerkmal> {
    paket
        .kataloge
        .sonderfertigkeit
        .get(id)?
        .merkmalskenntnis
        .as_ref()
}

fn gewaehlt<'a>(
    held: &Heldenentwurf,
    quelle: &Katalogreferenz,
    gruppe: &'a Wahlgruppe,
) -> Option<&'a RegeldatenKatalogreferenz> {
    let mut eingaben = held.auswahlen.as_ref()?.paketwahlen.iter().filter(|w| {
        w.wahlgruppen_id == gruppe.id && heldenreferenz_id(&w.ursprung) == heldenreferenz_id(quelle)
    });
    let eingabe = eingaben.next()?;
    if eingaben.next().is_some()
        || eingabe.punkteverteilung.is_some()
        || eingabe.sonderfertigkeitsvariante.is_some()
        || !matches!((&eingabe.ursprung, quelle),
            (Katalogreferenz::Aufgeloest{katalogart:a,..},Katalogreferenz::Aufgeloest{katalogart:b,..}) if a == b)
    {
        return None;
    }
    let [Katalogreferenz::Aufgeloest {
        katalogart: Katalogart::Sonderfertigkeit,
        id,
        ..
    }] = eingabe.gewaehlt.as_slice()
    else {
        return None;
    };
    gruppe
        .optionen
        .iter()
        .find(|r| regeldatenreferenz_id(r) == Some(id))
}

// Bei einer gekoppelten Wahl steht „eigenes Element“ für genau eine
// Alternative. Zwei verschiedene Elemente sind dort keine zwei Alternativen.
fn kollidiert(paket: &Regelpaket, a: &KatalogId, b: &KatalogId) -> bool {
    a == b
        || matches!((kenntnis(paket, a),kenntnis(paket,b)),(Some(x),Some(y))
        if x.merkmal == y.merkmal && x.aspekt.is_some() && y.aspekt.is_some())
}

pub(super) fn angebote(held: &Heldenentwurf, paket: &Regelpaket) -> Vec<Paketwahlangebot> {
    let mut result = Vec::new();
    for (quelle, profil) in reconciliation::ausbildungen(held, paket) {
        for w in &profil.merkmalskenntniswahlen {
            let mut gruppe = w.gruppe.clone();
            for andere in &profil.merkmalskenntniswahlen {
                if !gekoppelt(&gruppe, &andere.gruppe) {
                    continue;
                }
                if let Some(id) =
                    gewaehlt(held, quelle, &andere.gruppe).and_then(regeldatenreferenz_id)
                {
                    gruppe.ausgeschlossene_optionen.extend(
                        gruppe
                            .optionen
                            .iter()
                            .filter_map(regeldatenreferenz_id)
                            .filter(|x| kollidiert(paket, x, id))
                            .cloned(),
                    );
                }
            }
            let titel = match w.vergabe {
                Automatisch => "Enthaltene Merkmalskenntnis",
                Verbilligt => "Verbilligte Merkmalskenntnis",
            };
            let titel = w
                .alternative
                .as_ref()
                .and_then(|a| {
                    let sf = paket
                        .kataloge
                        .sonderfertigkeit
                        .get(regeldatenreferenz_id(&a.sonderfertigkeit)?)?;
                    Some(format!(
                        "{titel} ({} nur mit Zustimmung für {} Start-AP)",
                        sf.anzeig_name, a.start_ap
                    ))
                })
                .unwrap_or_else(|| titel.into());
            result.push(Paketwahlangebot {
                ursprung: quelle.clone(),
                gruppe,
                titel: Some(titel),
            });
        }
    }
    result
}

fn gekoppelt(a: &Wahlgruppe, b: &Wahlgruppe) -> bool {
    a.ausschluss_wahlgruppen.contains(&b.id) || b.ausschluss_wahlgruppen.contains(&a.id)
}

impl Auswertung {
    pub(super) fn vergebe_merkmalskenntnisse(&mut self, paket: &Regelpaket) {
        let held = &self.held;
        let mut vergaben = vec![];
        for (quelle, profil) in reconciliation::ausbildungen(held, paket) {
            for w in &profil.merkmalskenntniswahlen {
                let wahl = gewaehlt(held, quelle, &w.gruppe).filter(|r| {
                    let Some(id) = regeldatenreferenz_id(r) else {
                        return false;
                    };
                    kenntnis(paket, id).is_some()
                        && profil
                            .merkmalskenntniswahlen
                            .iter()
                            .filter(|a| gekoppelt(&w.gruppe, &a.gruppe))
                            // Bei einer ungültigen Rabattwahl bleibt der Besitz erhalten.
                            .filter(|a| w.vergabe == Verbilligt || a.vergabe == Automatisch)
                            .all(|a| {
                                gewaehlt(held, quelle, &a.gruppe)
                                    .and_then(regeldatenreferenz_id)
                                    .is_some_and(|x| !kollidiert(paket, x, id))
                            })
                });
                let tausch = w
                    .alternative
                    .as_ref()
                    .filter(|a| wahl == Some(&a.sonderfertigkeit));
                vergaben.push((profil.id.clone(), w.vergabe, wahl.cloned(), tausch.cloned()));
            }
        }
        let herkunft = Sonderfertigkeitsherkunft::Profession;
        for (quelle, art, wahl, tausch) in vergaben {
            if let Some(a) = tausch {
                if let Some(id) = regeldatenreferenz_id(&a.sonderfertigkeit) {
                    // Fester Aufpreis für den Austausch, unabhängig von Lernrabatten.
                    self.ap_buchung(
                        SF_REGEL,
                        id.as_str(),
                        -i32::from(a.start_ap),
                        "sonderfertigkeit",
                        &a.quelle,
                        None,
                    );
                    self.meldung(
                        PROFESSION_REGEL,
                        "MERKMALSKENNTNIS_TAUSCH",
                        Pruefschweregrad::FreigabeErforderlich,
                        "/auswahlen/profession",
                        &a.bedingung,
                        a.quelle.clone(),
                    );
                }
            }
            match (wahl.as_ref(), art) {
                (Some(r), Automatisch) => self.fuege_automatische_sf_hinzu(r,herkunft,paket),
                (Some(r), Verbilligt) => self.fuege_verbilligte_sf_hinzu(r,herkunft,Some(quelle.as_str()),paket),
                (None, _) => self.fehler(PROFESSION_REGEL, "MERKMALSKENNTNIS_WAHL_UNGUELTIG",
                    "/auswahlen/paketwahlen", match art {
                        Automatisch => "Wähle die enthaltene Merkmalskenntnis der Ausbildung.",
                        Verbilligt => "Wähle eine zulässige verbilligte Merkmalskenntnis. Bei gekoppelten Wahlen muss sie sich von der enthaltenen Kenntnis unterscheiden.",
                    }),
            }
        }
    }
}

fn kl_ab(n: usize) -> usize {
    match n {
        0 | 1 => 0,
        2 => 13,
        _ => n + 12,
    }
}

/// Die enthaltenen Kenntnisse sind vor allen Käufen erworben. Ein Angebot
/// prüft den hypothetischen nächsten Erwerb bzw. seinen vorhandenen Kauf.
pub(super) fn hindernis(index: usize, held: &Heldenentwurf, paket: &Regelpaket) -> Option<String> {
    let sf = &held.sonderfertigkeiten[index];
    let ziel = kenntnis(paket, heldenreferenz_id(&sf.katalog)?)?;
    let aura =
        ziel.merkmal == Elementar && magische_ausbildung::harmonisiert(held, paket).contains(ziel);
    let mut frueher = BTreeSet::new();
    for enthalten in [true, false] {
        for s in &held.sonderfertigkeiten {
            if !s.erworben || (s.zahlungswaehrung == Zahlungswaehrung::Enthalten) != enthalten {
                continue;
            }
            let Some(m) = heldenreferenz_id(&s.katalog).and_then(|id| kenntnis(paket, id)) else {
                continue;
            };
            if m == ziel {
                return voraussetzung(held, ziel, &frueher, aura);
            }
            frueher.insert(m);
        }
    }
    voraussetzung(held, ziel, &frueher, aura)
}

fn voraussetzung(
    held: &Heldenentwurf,
    ziel: &Zaubermerkmal,
    frueher: &BTreeSet<&Zaubermerkmal>,
    aura: bool,
) -> Option<String> {
    if !aura && ziel.merkmal == Elementar {
        if let Some(gegen) = ziel.aspekt.as_deref().and_then(gegenelement) {
            if frueher
                .iter()
                .any(|m| m.merkmal == Elementar && m.aspekt.as_deref() == Some(gegen))
            {
                return Some(format!("Die Kenntnis des Gegenelements {gegen} erfordert für dieses Elementpaar eine belegte Elementarharmonisierte Aura."));
            }
        }
    }
    let n = frueher.len() + 1;
    let minimum = kl_ab(n);
    let kl = held
        .eigenschaften
        .as_ref()
        .and_then(|e| e.get(&Eigenschaft::Klugheit))
        .map_or(0.0, |e| e.endwert.wert());
    (kl < minimum as f64)
        .then(|| format!("Für die {n}. Merkmalskenntnis wird KL {minimum} benötigt."))
}

pub(super) fn aktive<'a>(
    held: &Heldenentwurf,
    paket: &'a Regelpaket,
) -> BTreeSet<&'a Zaubermerkmal> {
    held.sonderfertigkeiten
        .iter()
        .filter(|s| s.erworben && s.einsetzbar)
        .filter_map(|s| kenntnis(paket, heldenreferenz_id(&s.katalog)?))
        .collect()
}

pub(super) fn ist_gegenelement(m: &Zaubermerkmal, merkmale: &[Zaubermerkmal]) -> bool {
    m.merkmal == Elementar
        && m.aspekt
            .as_deref()
            .and_then(gegenelement)
            .is_some_and(|gegen| {
                merkmale
                    .iter()
                    .any(|z| z.merkmal == Elementar && z.aspekt.as_deref() == Some(gegen))
            })
}

pub(super) fn effektive_merkmale<'a>(
    spruch: &'a Zaubereintrag,
    rep: Option<&KatalogId>,
) -> &'a [Zaubermerkmal] {
    spruch
        .merkmalsvarianten
        .iter()
        .find(|v| {
            v.repraesentationen
                .iter()
                .filter_map(regeldatenreferenz_id)
                .any(|id| Some(id) == rep)
        })
        .map_or(&spruch.merkmale, |v| &v.merkmale)
}

pub(super) fn verschiebung(
    kenntnisse: &BTreeSet<&Zaubermerkmal>,
    harmonisiert: &BTreeSet<&Zaubermerkmal>,
    spruch: &Zaubereintrag,
    rep: &Katalogreferenz,
) -> i16 {
    let merkmale = effektive_merkmale(spruch, heldenreferenz_id(rep));
    let mut delta = 0;
    for m in kenntnisse {
        if merkmale
            .iter()
            .any(|z| z.merkmal == m.merkmal && (m.aspekt.is_none() || z.aspekt == m.aspekt))
        {
            delta -= 1;
        }
        if !harmonisiert.contains(m) && ist_gegenelement(m, merkmale) {
            delta += 1;
        }
    }
    delta
}
