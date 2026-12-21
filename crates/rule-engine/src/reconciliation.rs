use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::*;

const VERWERFUNGS_CODE: &str = "FOLGEENTSCHEIDUNG_VERWORFEN";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Erstellungsschritt {
    Konzept,
    Rasse,
    Kultur,
    Profession,
    EigenschaftenUndSozialstatus,
    VorNachteileUndSonderfertigkeiten,
    StartApFertigkeitenZauberUndAlter,
    AbgeleiteteWerte,
    Kampfwerte,
    Ausruestung,
    Persoenlichkeit,
    Abschluss,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Folgeentscheidungsart {
    Katalogauswahl,
    Variantenwahl,
    WeitereProfession,
    Paketwahl,
    Paketwahloption,
    Aussehenswurf,
    AutomatischesMerkmal,
    Sonderfertigkeitsvariante,
    Sonderfertigkeitslernbeleg,
    Kampfwert,
    Spielleiterentscheidung,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Verwerfungsgrund {
    BasisEntfallen,
    UrsprungEntfallen,
    NichtMehrKompatibel,
    OptionNichtMehrZulaessig,
    ReferenzNichtMehrGueltig,
    FreigabegrundEntfallen,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VerworfeneFolgeentscheidung {
    pub schritt: Erstellungsschritt,
    pub art: Folgeentscheidungsart,
    pub grund: Verwerfungsgrund,
    pub urspruenglicher_pfad: Pruefpfad,
    pub anzeig_name: String,
    pub regel_id: RegelId,
    pub quelle: Quellenreferenz,
    pub meldung: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Entwurfsabgleich {
    pub heldenentwurf: Heldenentwurf,
    pub verworfene_folgeentscheidungen: Vec<VerworfeneFolgeentscheidung>,
}

pub fn gleiche_heldenentwurf_nach_aenderung_ab(
    entwurf: &Heldenentwurf,
    regelpaket: &Regelpaket,
    geaenderter_schritt: Erstellungsschritt,
) -> Result<Entwurfsabgleich, Regelenginefehler> {
    // Auch vor dem Bereinigen müssen ungültige Ausgangsreferenzen auffallen.
    // Alle Folgestände verwenden dasselbe unveränderliche Paket und dieselbe Regelversion.
    werte_heldenentwurf_aus(entwurf, regelpaket)?;

    let mut arbeitsstand = entwurf.clone();
    let mut verworfen = Vec::new();

    loop {
        let runde = bereinige_strukturelle_folgeentscheidungen(
            &mut arbeitsstand,
            regelpaket,
            geaenderter_schritt,
        )?;
        if runde.is_empty() {
            break;
        }
        verworfen.extend(runde);
    }

    verworfen.extend(bereinige_spielleiterentscheidungen(
        &mut arbeitsstand,
        regelpaket,
    )?);
    sortiere_verwerfungen(&mut verworfen);

    let mut heldenentwurf = werte_geprueftes_paket_aus(&arbeitsstand, regelpaket, false)?.held;
    for eintrag in &verworfen {
        heldenentwurf.pruefergebnisse.push(Pruefergebnis {
            regel_id: eintrag.regel_id.clone(),
            code: Pruefcode::neu(VERWERFUNGS_CODE).expect("stabiler Prüfcode"),
            schweregrad: Pruefschweregrad::Hinweis,
            pfad: eintrag.urspruenglicher_pfad.clone(),
            meldung: eintrag.meldung.clone(),
            quelle: eintrag.quelle.clone(),
        });
    }
    heldenentwurf.pruefergebnisse.sort_by(|links, rechts| {
        (
            links.pfad.as_str(),
            links.code.as_str(),
            links.regel_id.as_str(),
            links.meldung.as_str(),
        )
            .cmp(&(
                rechts.pfad.as_str(),
                rechts.code.as_str(),
                rechts.regel_id.as_str(),
                rechts.meldung.as_str(),
            ))
    });

    Ok(Entwurfsabgleich {
        heldenentwurf,
        verworfene_folgeentscheidungen: verworfen,
    })
}

fn bereinige_strukturelle_folgeentscheidungen(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    geaenderter_schritt: Erstellungsschritt,
) -> Result<Vec<VerworfeneFolgeentscheidung>, Regelenginefehler> {
    let mut verworfen = Vec::new();
    bereinige_auswahlen(held, paket, geaenderter_schritt, &mut verworfen);
    bereinige_aussehenswuerfe(held, paket, &mut verworfen);
    bereinige_sonderfertigkeitsvarianten(held, paket, &mut verworfen);

    let kanonisch = werte_geprueftes_paket_aus(held, paket, false)?;
    bereinige_ersatzverbilligungen(
        held,
        &kanonisch.ersatzverbilligungsangebote,
        paket,
        &mut verworfen,
    );
    if let Some(werte) = &mut held.nachteile {
        let mut behalten = Vec::new();
        for (ordinal, w) in werte.drain(..).enumerate() {
            if w.automatisch
                && w.instanz_id.as_str().starts_with("auto-punkte:")
                && !kanonisch.held.nachteile.iter().flatten().any(|n| {
                    n.instanz_id == w.instanz_id
                        && heldenreferenz_id(&n.katalog) == heldenreferenz_id(&w.katalog)
                        && n.auspraegung == w.auspraegung
                })
            {
                verworfen.push(verwerfung_fuer_referenz(
                    Erstellungsschritt::VorNachteileUndSonderfertigkeiten, Folgeentscheidungsart::AutomatischesMerkmal,
                    Verwerfungsgrund::UrsprungEntfallen, &format!("/nachteile/{ordinal}"), &w.katalog, MERKMAL_REGEL,
                    "Der automatische Punkteanteil ist entfallen; eigene Punkte und andere Paketanteile bleiben erhalten."));
            } else {
                behalten.push(w);
            }
        }
        *werte = behalten;
    }
    bereinige_aufgehobene_paket_sf(held, paket, &kanonisch, &mut verworfen);
    bereinige_kampfwerte(held, &kanonisch.held, paket, &mut verworfen);
    Ok(verworfen)
}

fn bereinige_aufgehobene_paket_sf(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    kanonisch: &Auswertung,
    verworfen: &mut Vec<VerworfeneFolgeentscheidung>,
) {
    let mut behalten = Vec::new();
    for (ordinal, sf) in held.sonderfertigkeiten.drain(..).enumerate() {
        let instanz = sf.instanz_id.as_str();
        if !kanonisch.paket_sf_alternativen.contains_key(instanz)
            && held
                .auswahlen
                .as_ref()
                .is_some_and(|a| paket_sf_aufloesung::entfallene_rabattalternative(paket, a, &sf))
        {
            verworfen.push(verwerfung_fuer_referenz(
                Erstellungsschritt::Profession,
                Folgeentscheidungsart::Sonderfertigkeitsvariante,
                Verwerfungsgrund::UrsprungEntfallen,
                &format!("/sonderfertigkeiten/{ordinal}/variante"),
                &sf.katalog,
                SF_REGEL,
                "Die gewählte Verbilligung entfällt mit dem früheren Berufsprofil.",
            ));
            continue;
        }
        let zuordnung = kanonisch
            .paket_sf_aufhebbar
            .get(instanz)
            .filter(|v| v.passt_zu(&sf));
        if kanonisch.paket_sf_bindungen.contains_key(instanz)
            || zuordnung.is_none()
            || sf.erworben && sf.zahlungswaehrung != Zahlungswaehrung::Enthalten
        {
            behalten.push(sf);
            continue;
        }
        let zuordnung = zuordnung.expect("oben geprüft");
        if !zuordnung.feste_variante_passt(&sf) || !zuordnung.unbezahlter_zustand_passt(&sf) {
            behalten.push(sf);
            continue;
        }
        if let Some(variante) = &sf.variante {
            if matches!(
                zuordnung.bindung,
                Sonderfertigkeitsparameterbindung::Auswahl { .. }
            ) {
                verworfen.push(verwerfung_fuer_referenz(
                    Erstellungsschritt::VorNachteileUndSonderfertigkeiten,
                    Folgeentscheidungsart::Sonderfertigkeitsvariante,
                    Verwerfungsgrund::UrsprungEntfallen,
                    &format!("/sonderfertigkeiten/{ordinal}/variante"),
                    variante,
                    SF_REGEL,
                    "Die Auswahl der aufgehobenen Paketvergabe wurde entfernt; sie wird nicht auf den Ersatzplatz übertragen.",
                ));
            }
        }
        if sf.lernbeleg.is_some() {
            verworfen.push(verwerfung_fuer_referenz(
                Erstellungsschritt::VorNachteileUndSonderfertigkeiten,
                Folgeentscheidungsart::Sonderfertigkeitslernbeleg,
                Verwerfungsgrund::UrsprungEntfallen,
                &format!("/sonderfertigkeiten/{ordinal}/lernbeleg"),
                sf.variante.as_ref().unwrap_or(&sf.katalog),
                SF_REGEL,
                "Der Lernbeleg der aufgehobenen Paketvergabe wurde entfernt; er gilt nicht für die Ersatzvergabe.",
            ));
        }
    }
    held.sonderfertigkeiten = behalten;
}

fn bereinige_auswahlen(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    _geaenderter_schritt: Erstellungsschritt,
    verworfen: &mut Vec<VerworfeneFolgeentscheidung>,
) {
    let Some(mut auswahlen) = held.auswahlen.take() else {
        return;
    };

    let rasse_id = auswahlen
        .rasse
        .as_ref()
        .and_then(heldenreferenz_id)
        .cloned();
    filtere_varianten(
        &mut auswahlen.rassenvarianten,
        rasse_id.as_ref(),
        |id| {
            paket
                .kataloge
                .rassenvariante
                .get(id)
                .map(|wert| &wert.basis_id)
        },
        Erstellungsschritt::Rasse,
        RASSE_REGEL,
        "/auswahlen/rassenvarianten",
        verworfen,
    );

    let kultur_id = auswahlen
        .kultur
        .as_ref()
        .and_then(heldenreferenz_id)
        .cloned();
    filtere_varianten(
        &mut auswahlen.kulturvarianten,
        kultur_id.as_ref(),
        |id| {
            paket
                .kataloge
                .kulturvariante
                .get(id)
                .map(|wert| &wert.basis_id)
        },
        Erstellungsschritt::Kultur,
        KULTUR_REGEL,
        "/auswahlen/kulturvarianten",
        verworfen,
    );

    let profession_id = auswahlen
        .profession
        .as_ref()
        .and_then(heldenreferenz_id)
        .cloned();
    filtere_professionsvarianten(
        &mut auswahlen.professionsvarianten,
        profession_id.as_ref(),
        paket,
        "/auswahlen/professionsvarianten",
        verworfen,
    );
    if auswahlen
        .professionshauptvariante
        .as_ref()
        .is_some_and(|id| {
            !auswahlen
                .professionsvarianten
                .iter()
                .any(|v| heldenreferenz_id(v) == Some(id))
        })
    {
        auswahlen.professionshauptvariante = None;
    }

    let erlaubte_weitere_gruende = erlaubte_weitere_professionsgruende(held, paket);
    let mut weitere = Vec::new();
    for (ordinal, mut auswahl) in auswahlen.weitere_professionen.drain(..).enumerate() {
        let pfad = format!("/auswahlen/weitere_professionen/{ordinal}");
        if !erlaubte_weitere_gruende.contains(&auswahl.grund) {
            verworfen.push(verwerfung_fuer_referenz(
                Erstellungsschritt::Profession,
                Folgeentscheidungsart::WeitereProfession,
                Verwerfungsgrund::UrsprungEntfallen,
                &pfad,
                &auswahl.profession,
                PROFESSION_REGEL,
                "Die zusätzliche Profession wurde entfernt, weil ihr Vorteil nicht mehr gewählt ist.",
            ));
            continue;
        }
        let basis = heldenreferenz_id(&auswahl.profession).cloned();
        filtere_professionsvarianten(
            &mut auswahl.varianten,
            basis.as_ref(),
            paket,
            &format!("{pfad}/varianten"),
            verworfen,
        );
        weitere.push(auswahl);
    }
    auswahlen.weitere_professionen = weitere;

    let mut kontext_held = held.clone();
    kontext_held.auswahlen = Some(auswahlen.clone());
    let gruppen = sammle_aktive_wahlgruppen(&kontext_held, &auswahlen, paket);
    bereinige_paketwahlen(&mut auswahlen.paketwahlen, &gruppen, verworfen);
    held.auswahlen = Some(auswahlen);
}

fn filtere_varianten<'a, F>(
    varianten: &mut Vec<Katalogreferenz>,
    basis: Option<&KatalogId>,
    basis_fuer: F,
    schritt: Erstellungsschritt,
    regel: &str,
    pfad: &str,
    verworfen: &mut Vec<VerworfeneFolgeentscheidung>,
) where
    F: Fn(&KatalogId) -> Option<&'a KatalogId>,
{
    let mut behalten = Vec::new();
    for (ordinal, referenz) in varianten.drain(..).enumerate() {
        let gueltig = heldenreferenz_id(&referenz)
            .and_then(&basis_fuer)
            .zip(basis)
            .is_some_and(|(variantenbasis, gewaehlt)| variantenbasis == gewaehlt);
        if gueltig {
            behalten.push(referenz);
        } else {
            verworfen.push(verwerfung_fuer_referenz(
                schritt,
                Folgeentscheidungsart::Variantenwahl,
                Verwerfungsgrund::BasisEntfallen,
                &format!("{pfad}/{ordinal}"),
                &referenz,
                regel,
                "Die Variante wurde entfernt, weil ihre Basis nicht mehr gewählt ist.",
            ));
        }
    }
    *varianten = behalten;
}

fn filtere_professionsvarianten(
    varianten: &mut Vec<Katalogreferenz>,
    basis: Option<&KatalogId>,
    paket: &Regelpaket,
    pfad: &str,
    verworfen: &mut Vec<VerworfeneFolgeentscheidung>,
) {
    let mut erreichbar = basis.into_iter().cloned().collect::<BTreeSet<_>>();
    loop {
        let vorher = erreichbar.len();
        for referenz in varianten.iter() {
            if let Some(id) = heldenreferenz_id(referenz) {
                if paket
                    .kataloge
                    .professionsvariante
                    .get(id)
                    .and_then(|v| v.basisreferenz.as_ref())
                    .and_then(regeldatenreferenz_id)
                    .is_some_and(|parent| erreichbar.contains(parent))
                {
                    erreichbar.insert(id.clone());
                }
            }
        }
        if erreichbar.len() == vorher {
            break;
        }
    }
    let mut behalten = Vec::new();
    for (ordinal, referenz) in varianten.drain(..).enumerate() {
        let gueltig = heldenreferenz_id(&referenz).is_some_and(|id| erreichbar.contains(id));
        if gueltig {
            behalten.push(referenz);
        } else {
            verworfen.push(verwerfung_fuer_referenz(
                Erstellungsschritt::Profession,
                Folgeentscheidungsart::Variantenwahl,
                Verwerfungsgrund::BasisEntfallen,
                &format!("{pfad}/{ordinal}"),
                &referenz,
                PROFESSION_REGEL,
                "Die Professionsvariante wurde entfernt, weil ihre Basis nicht mehr gewählt ist.",
            ));
        }
    }
    *varianten = behalten;
}

fn erlaubte_weitere_professionsgruende(
    held: &Heldenentwurf,
    paket: &Regelpaket,
) -> BTreeSet<WeitereProfessionsgrund> {
    held.vorteile
        .iter()
        .flat_map(|werte| werte.iter())
        .chain(held.nachteile.iter().flat_map(|werte| werte.iter()))
        .filter_map(|merkmal| heldenreferenz_id(&merkmal.katalog))
        .filter_map(|id| paket.kataloge.merkmal.get(id))
        .flat_map(|merkmal| merkmal.wirkungen.iter())
        .filter_map(|wirkung| match wirkung {
            Merkmalswirkung::WeitereProfession { grund } => Some(*grund),
            _ => None,
        })
        .collect()
}

type Wahlgruppenschluessel = (KatalogId, KatalogId);

#[derive(Clone)]
struct AktiveWahlgruppe {
    optionen: BTreeSet<KatalogId>,
    gruppe: Wahlgruppe,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Paketwahlangebot {
    pub ursprung: Katalogreferenz,
    pub gruppe: Wahlgruppe,
    pub titel: Option<String>,
}

pub fn ausgeschlossene_paketwahloptionen(
    held: &Heldenentwurf,
    angebote: &[Paketwahlangebot],
    ursprung: &KatalogId,
    gruppe: &Wahlgruppe,
) -> BTreeSet<KatalogId> {
    // Ein Ausschluss wirkt in beiden Richtungen innerhalb desselben Pakets.
    let mut gruppen = gruppe.ausschluss_wahlgruppen.clone();
    for angebot in angebote {
        if heldenreferenz_id(&angebot.ursprung) == Some(ursprung)
            && angebot.gruppe.ausschluss_wahlgruppen.contains(&gruppe.id)
        {
            gruppen.insert(angebot.gruppe.id.clone());
        }
    }
    let mut gesperrt = gruppe.ausgeschlossene_optionen.clone();
    gesperrt.extend(
        held.auswahlen
            .iter()
            .flat_map(|a| &a.paketwahlen)
            .filter(|wahl| {
                heldenreferenz_id(&wahl.ursprung) == Some(ursprung)
                    && gruppen.contains(&wahl.wahlgruppen_id)
            })
            .flat_map(|wahl| &wahl.gewaehlt)
            .filter_map(heldenreferenz_id)
            .cloned(),
    );
    gesperrt
}

pub(super) fn ausbildungen<'a>(
    held: &'a Heldenentwurf,
    paket: &'a Regelpaket,
) -> impl Iterator<Item = (&'a Katalogreferenz, &'a Professionseintrag)> {
    held.auswahlen
        .iter()
        .flat_map(|a| a.profession.iter().chain(&a.professionsvarianten))
        .filter_map(|r| {
            let Katalogreferenz::Aufgeloest { katalogart, id, .. } = r else {
                return None;
            };
            let e = match katalogart {
                Katalogart::Profession => paket.kataloge.profession.get(id),
                Katalogart::Professionsvariante => paket.kataloge.professionsvariante.get(id),
                _ => None,
            }?;
            Some((r, e))
        })
}

pub fn aktive_paketwahlgruppen(held: &Heldenentwurf, paket: &Regelpaket) -> Vec<Paketwahlangebot> {
    let Some(auswahlen) = &held.auswahlen else {
        return Vec::new();
    };
    let kontext = Auswertungskontext {
        held,
        gewaehlt: ausgewaehlte_ids(held),
        magiestatus: magiestatus(paket, held),
    };
    let mut ergebnis = Vec::new();
    for ursprung in auswahlen
        .kultur
        .iter()
        .chain(auswahlen.profession.iter())
        .chain(auswahlen.professionsvarianten.iter())
    {
        let Some(id) = heldenreferenz_id(ursprung) else {
            continue;
        };
        let mut gruppen = BTreeMap::new();
        match referenz_katalogart(ursprung) {
            Katalogart::Kultur => {
                if let Some(kultur) = paket.kataloge.kultur.get(id) {
                    sammle_kulturwahlgruppen(held, paket, id, kultur, &mut gruppen);
                }
            }
            Katalogart::Profession | Katalogart::Professionsvariante => {
                if let Some(profession) = paket
                    .kataloge
                    .profession
                    .get(id)
                    .or_else(|| paket.kataloge.professionsvariante.get(id))
                {
                    sammle_professionswahlgruppen(id, profession, &kontext, paket, &mut gruppen);
                }
            }
            _ => {}
        }
        ergebnis.extend(gruppen.into_values().map(|wahl| Paketwahlangebot {
            ursprung: ursprung.clone(),
            gruppe: wahl.gruppe,
            titel: None,
        }));
    }
    ergebnis.extend(super::talentumverteilung::angebote(held, paket));
    ergebnis.extend(super::sprachrollen::angebote(held, paket));
    ergebnis.extend(super::merkmalskenntnisse::angebote(held, paket));
    ergebnis.extend(super::sprachschriftwahl::angebote(held, paket));
    ergebnis.extend(super::regionale_sprachschriftwahl::angebote(held, paket));
    ergebnis.extend(super::grundausruestung::angebote(held, paket));
    ergebnis.extend(super::punktmerkmale::angebote(held, paket));
    ergebnis.extend(super::kulturvarianten::talentwahlen(held, paket));
    ergebnis
}

fn sammle_aktive_wahlgruppen(
    held: &Heldenentwurf,
    auswahlen: &Auswahlen,
    paket: &Regelpaket,
) -> BTreeMap<Wahlgruppenschluessel, AktiveWahlgruppe> {
    let mut gruppen = BTreeMap::new();
    let kontext = Auswertungskontext {
        held,
        gewaehlt: ausgewaehlte_ids(held),
        magiestatus: magiestatus(paket, held),
    };
    if let Some(id) = auswahlen.kultur.as_ref().and_then(heldenreferenz_id) {
        if let Some(kultur) = paket.kataloge.kultur.get(id) {
            sammle_kulturwahlgruppen(held, paket, id, kultur, &mut gruppen);
        }
    }
    for referenz in auswahlen
        .profession
        .iter()
        .chain(auswahlen.professionsvarianten.iter())
    {
        let Some(id) = heldenreferenz_id(referenz) else {
            continue;
        };
        let eintrag = paket
            .kataloge
            .profession
            .get(id)
            .or_else(|| paket.kataloge.professionsvariante.get(id));
        if let Some(eintrag) = eintrag {
            sammle_professionswahlgruppen(id, eintrag, &kontext, paket, &mut gruppen);
        }
    }
    for weitere in &auswahlen.weitere_professionen {
        for referenz in std::iter::once(&weitere.profession).chain(weitere.varianten.iter()) {
            let Some(id) = heldenreferenz_id(referenz) else {
                continue;
            };
            let eintrag = paket
                .kataloge
                .profession
                .get(id)
                .or_else(|| paket.kataloge.professionsvariante.get(id));
            if let Some(eintrag) = eintrag {
                sammle_professionswahlgruppen(id, eintrag, &kontext, paket, &mut gruppen);
            }
        }
    }
    for angebot in super::talentumverteilung::angebote(held, paket)
        .into_iter()
        .chain(super::kulturvarianten::talentwahlen(held, paket))
        .chain(super::punktmerkmale::angebote(held, paket))
        .chain(super::sprachrollen::angebote(held, paket))
        .chain(super::merkmalskenntnisse::angebote(held, paket))
        .chain(super::sprachschriftwahl::angebote(held, paket))
        .chain(super::regionale_sprachschriftwahl::angebote(held, paket))
        .chain(super::grundausruestung::angebote(held, paket))
        .chain(besitzwahl_angebot(held, paket))
    {
        if let Some(id) = heldenreferenz_id(&angebot.ursprung) {
            fuege_wahlgruppe_hinzu(id, &angebot.gruppe, &mut gruppen);
        }
    }
    gruppen
}

fn sammle_kulturwahlgruppen(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    id: &KatalogId,
    kultur: &Kultureintrag,
    gruppen: &mut BTreeMap<Wahlgruppenschluessel, AktiveWahlgruppe>,
) {
    let profil = super::sprachrollen::profil(held, paket).ok().flatten();
    for wert in &kultur.talentwerte {
        if profil
            .as_ref()
            .is_some_and(|p| super::sprachrollen::entfaellt(p.daten, wert))
        {
            continue;
        }
        if let WertOderWahlgruppe::Wahl { gruppe } = wert {
            if let Some(gruppe) = super::kulturvarianten::kulturwahlgruppe(held, paket, gruppe) {
                if super::kulturvarianten::wahl_entfaellt(held, paket, id, gruppe) {
                    continue;
                }
                fuege_wahlgruppe_hinzu(id, gruppe, gruppen);
            }
        }
    }
    sammle_referenzwahlgruppen(id, &kultur.ausruestung, gruppen);
    sammle_referenzwahlgruppen(id, &kultur.besonderer_besitz, gruppen);
    if let Some(magie) = &kultur.magiepaket {
        sammle_referenzwahlgruppen(id, &magie.zauberlisten, gruppen);
        for gruppe in magie
            .hauszauber_wahlen
            .iter()
            .chain(magie.leittalent_wahlen.iter())
        {
            fuege_wahlgruppe_hinzu(id, gruppe, gruppen);
        }
        sammle_referenzwahlgruppen(id, &magie.ausruestung, gruppen);
        sammle_referenzwahlgruppen(id, &magie.besonderer_besitz, gruppen);
    }
}

fn sammle_professionswahlgruppen(
    id: &KatalogId,
    profession: &Professionseintrag,
    kontext: &Auswertungskontext<'_>,
    paket: &Regelpaket,
    gruppen: &mut BTreeMap<Wahlgruppenschluessel, AktiveWahlgruppe>,
) {
    for gruppe in &profession.wahlgruppen {
        let auswahl = sprachschriftwahl::professionswahl(kontext.held, paket, profession, gruppe);
        fuege_wahlgruppe_hinzu(id, &auswahl, gruppen);
    }
    sammle_referenzwahlgruppen(id, &profession.ausruestung, gruppen);
    if ![Katalogart::Profession, Katalogart::Professionsvariante]
        .into_iter()
        .any(|art| besitzwahl_ursprung(paket, art, id))
    {
        sammle_referenzwahlgruppen(id, &profession.besonderer_besitz, gruppen);
    }
    if let Some(magie) = &profession.magiepaket {
        sammle_referenzwahlgruppen(id, &magie.merkmale, gruppen);
        sammle_referenzwahlgruppen(id, &magie.hauszauber, gruppen);
        for wert in &magie.zauber {
            if let WertOderWahlgruppe::Wahl { gruppe } = wert {
                fuege_wahlgruppe_hinzu(id, gruppe, gruppen);
            }
        }
        sammle_referenzwahlgruppen(id, &magie.sonderfertigkeiten, gruppen);
    }
    if let Some(liturgie) = &profession.liturgiepaket {
        sammle_referenzwahlgruppen(id, &liturgie.liturgien, gruppen);
        sammle_referenzwahlgruppen(id, &liturgie.verbilligte_liturgien, gruppen);
    }
    if let Some(ritual) = &profession.ritualpaket {
        sammle_referenzwahlgruppen(id, &ritual.rituale, gruppen);
        sammle_referenzwahlgruppen(id, &ritual.verbilligte_rituale, gruppen);
        for bedingt in &ritual.bedingte_rituale {
            if !bedingt
                .bedingungen
                .iter()
                .all(|b| matches!(pruefe_bedingung(b, kontext), Ok(true)))
            {
                continue;
            }
            sammle_referenzwahlgruppen(id, &bedingt.rituale, gruppen);
            sammle_referenzwahlgruppen(id, &bedingt.verbilligte_rituale, gruppen);
        }
        sammle_referenzwahlgruppen(id, &ritual.ritualgegenstaende, gruppen);
    }
}

fn sammle_referenzwahlgruppen(
    id: &KatalogId,
    werte: &[ReferenzOderWahlgruppe],
    gruppen: &mut BTreeMap<Wahlgruppenschluessel, AktiveWahlgruppe>,
) {
    for wert in werte {
        if let ReferenzOderWahlgruppe::Wahl { gruppe } = wert {
            fuege_wahlgruppe_hinzu(id, gruppe, gruppen);
        }
    }
}

fn fuege_wahlgruppe_hinzu(
    ursprung: &KatalogId,
    gruppe: &Wahlgruppe,
    gruppen: &mut BTreeMap<Wahlgruppenschluessel, AktiveWahlgruppe>,
) {
    gruppen.insert(
        (ursprung.clone(), gruppe.id.clone()),
        AktiveWahlgruppe {
            gruppe: gruppe.clone(),
            optionen: gruppe
                .optionen
                .iter()
                .filter_map(regeldatenreferenz_id)
                .cloned()
                .collect(),
        },
    );
}

fn bereinige_paketwahlen(
    paketwahlen: &mut Vec<Paketwahl>,
    gruppen: &BTreeMap<Wahlgruppenschluessel, AktiveWahlgruppe>,
    verworfen: &mut Vec<VerworfeneFolgeentscheidung>,
) {
    let mut behalten = Vec::new();
    for (ordinal, mut wahl) in paketwahlen.drain(..).enumerate() {
        if ist_ersatzverbilligungswahl(&wahl) {
            behalten.push(wahl);
            continue;
        }
        let pfad = format!("/auswahlen/paketwahlen/{ordinal}");
        let besitzwahl = ist_besitzwahl(&wahl);
        let schritt = if besitzwahl {
            Erstellungsschritt::Ausruestung
        } else {
            schritt_fuer_ursprung(&wahl.ursprung)
        };
        let schluessel =
            heldenreferenz_id(&wahl.ursprung).map(|id| (id.clone(), wahl.wahlgruppen_id.clone()));
        let Some(gruppe) = schluessel.as_ref().and_then(|wert| gruppen.get(wert)) else {
            if besitzwahl {
                for (index, referenz) in wahl.gewaehlt.iter().enumerate() {
                    verworfen.push(verwerfung_fuer_referenz(
                        schritt,
                        Folgeentscheidungsart::Paketwahloption,
                        Verwerfungsgrund::UrsprungEntfallen,
                        &format!("{pfad}/gewaehlt/{index}"),
                        referenz,
                        regel_fuer_ursprung(&wahl.ursprung),
                        "Die Wahl für Besonderen Besitz entfällt, weil der Vorteil oder das Berufsangebot nicht mehr aktiv ist.",
                    ));
                }
                continue;
            }
            verworfen.push(verwerfung_fuer_referenz(
                schritt,
                Folgeentscheidungsart::Paketwahl,
                Verwerfungsgrund::UrsprungEntfallen,
                &pfad,
                &wahl.ursprung,
                regel_fuer_ursprung(&wahl.ursprung),
                "Die Paketwahl wurde entfernt, weil ihr Ursprung oder ihre Wahlgruppe nicht mehr aktiv ist.",
            ));
            continue;
        };

        let mut optionen = Vec::new();
        let mut behaltene_ids = BTreeSet::new();
        for (optionsordinal, referenz) in wahl.gewaehlt.drain(..).enumerate() {
            let gueltig =
                heldenreferenz_id(&referenz).is_some_and(|id| gruppe.optionen.contains(id));
            if gueltig {
                if let Some(id) = heldenreferenz_id(&referenz) {
                    behaltene_ids.insert(id.clone());
                }
                optionen.push(referenz);
            } else {
                let meldung = if let Katalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Ausruestung,
                    anzeig_name,
                    ..
                } = &referenz
                {
                    format!("Die Ausrüstungswahl „{anzeig_name}“ entfällt, weil sie nicht mehr zur aktiven Wahlgruppe gehört.")
                } else {
                    "Die Paketwahloption wurde entfernt, weil sie nicht mehr zur aktiven Wahlgruppe gehört.".into()
                };
                verworfen.push(verwerfung_fuer_referenz(
                    schritt,
                    Folgeentscheidungsart::Paketwahloption,
                    Verwerfungsgrund::OptionNichtMehrZulaessig,
                    &format!("{pfad}/gewaehlt/{optionsordinal}"),
                    &referenz,
                    regel_fuer_ursprung(&wahl.ursprung),
                    &meldung,
                ));
            }
        }
        wahl.gewaehlt = optionen;
        if let Some(verteilung) = &mut wahl.punkteverteilung {
            verteilung.retain(|id, _| gruppe.optionen.contains(id) && behaltene_ids.contains(id));
        }
        behalten.push(wahl);
    }
    *paketwahlen = behalten;
}

fn bereinige_ersatzverbilligungen(
    held: &mut Heldenentwurf,
    angebote: &[Paketwahlangebot],
    paket: &Regelpaket,
    verworfen: &mut Vec<VerworfeneFolgeentscheidung>,
) {
    let Some(auswahlen) = &mut held.auswahlen else {
        return;
    };
    let schluessel = |wahl: &Paketwahl| {
        (
            referenz_katalogart(&wahl.ursprung),
            heldenreferenz_id(&wahl.ursprung).cloned(),
            wahl.wahlgruppen_id.clone(),
        )
    };
    let mut anzahl = BTreeMap::new();
    for wahl in auswahlen
        .paketwahlen
        .iter()
        .filter(|w| ist_ersatzverbilligungswahl(w))
    {
        *anzahl.entry(schluessel(wahl)).or_insert(0) += 1;
    }
    let mut behalten = Vec::new();
    for (ordinal, wahl) in auswahlen.paketwahlen.drain(..).enumerate() {
        if !ist_ersatzverbilligungswahl(&wahl)
            || (anzahl[&schluessel(&wahl)] == 1
                && super::ersatzverbilligung::aktive_ersatzverbilligungswahl(
                    &wahl, angebote, paket,
                ))
        {
            behalten.push(wahl);
            continue;
        }
        verworfen.push(verwerfung_fuer_referenz(
            Erstellungsschritt::VorNachteileUndSonderfertigkeiten,
            Folgeentscheidungsart::Paketwahl,
            Verwerfungsgrund::OptionNichtMehrZulaessig,
            &format!("/auswahlen/paketwahlen/{ordinal}"),
            wahl.gewaehlt.first().unwrap_or(&wahl.ursprung),
            SF_REGEL,
            "Die Ersatzverbilligungswahl ist im aktuellen Profil nicht mehr gültig.",
        ));
    }
    auswahlen.paketwahlen = behalten;
}

fn bereinige_aussehenswuerfe(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    verworfen: &mut Vec<VerworfeneFolgeentscheidung>,
) {
    let tabellen = aussehenswuerfe(held, paket)
        .into_iter()
        .map(|w| w.id)
        .collect::<BTreeSet<_>>();
    let Some(aussehen) = &mut held.aussehen else {
        return;
    };
    let mut behalten = Vec::new();
    for (ordinal, wurf) in aussehen.wuerfe.drain(..).enumerate() {
        if tabellen.contains(&wurf.tabelle_id) {
            behalten.push(wurf);
        } else {
            verworfen.push(verwerfung(
                Erstellungsschritt::Rasse,
                Folgeentscheidungsart::Aussehenswurf,
                Verwerfungsgrund::UrsprungEntfallen,
                &format!("/aussehen/wuerfe/{ordinal}"),
                format!("Würfeltabelle {}", wurf.tabelle_id.as_str()),
                RASSE_REGEL,
                quelle_fuer(RASSE_REGEL),
                "Der Aussehenswurf wurde entfernt, weil seine Tabelle für die gewählte Rasse nicht mehr aktiv ist.",
            ));
        }
    }
    aussehen.wuerfe = behalten;
}

fn bereinige_sonderfertigkeitsvarianten(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    verworfen: &mut Vec<VerworfeneFolgeentscheidung>,
) {
    for (ordinal, sf) in held.sonderfertigkeiten.iter_mut().enumerate() {
        let Some(variante) = sf.variante.as_ref() else {
            continue;
        };
        let sf_definition =
            heldenreferenz_id(&sf.katalog).and_then(|id| paket.kataloge.sonderfertigkeit.get(id));
        let varianten_id = heldenreferenz_id(variante);
        let gueltig = sf_definition.is_some_and(|definition| {
            varianten_id.is_some_and(|id| definition.varianten.iter().any(|wert| &wert.id == id))
        });
        if !gueltig {
            // Paketvergabe und Benutzereingaben werden gemeinsam abgeglichen.
            // Ein Lernbeleg darf bei veränderter fester Vergabe nicht auf eine
            // andere Variante übergehen; die Engine erhält das Paar als Konflikt.
            if sf.herkunft != Sonderfertigkeitsherkunft::Gekauft {
                continue;
            }
            let entfernt = sf.variante.take().expect("oben vorhanden");
            verworfen.push(verwerfung_fuer_referenz(
                Erstellungsschritt::VorNachteileUndSonderfertigkeiten,
                Folgeentscheidungsart::Sonderfertigkeitsvariante,
                Verwerfungsgrund::BasisEntfallen,
                &format!("/sonderfertigkeiten/{ordinal}/variante"),
                &entfernt,
                SF_REGEL,
                "Die Sonderfertigkeitsvariante wurde entfernt, weil sie nicht mehr zur gewählten Sonderfertigkeit gehört.",
            ));
            if sf.lernbeleg.take().is_some() {
                verworfen.push(verwerfung_fuer_referenz(
                    Erstellungsschritt::VorNachteileUndSonderfertigkeiten,
                    Folgeentscheidungsart::Sonderfertigkeitslernbeleg,
                    Verwerfungsgrund::BasisEntfallen,
                    &format!("/sonderfertigkeiten/{ordinal}/lernbeleg"),
                    &entfernt,
                    SF_REGEL,
                    "Der Lernbeleg wurde zusammen mit seiner nicht mehr gültigen Variante entfernt; er gilt nicht für eine andere Variante.",
                ));
            }
        }
    }
}

fn bereinige_kampfwerte(
    held: &mut Heldenentwurf,
    kanonisch: &Heldenentwurf,
    paket: &Regelpaket,
    verworfen: &mut Vec<VerworfeneFolgeentscheidung>,
) {
    let Some(kampfwerte) = &mut held.kampfwerte else {
        return;
    };
    let aktive_talente = kampfangebote(kanonisch, paket)
        .iter()
        .filter_map(|k| heldenreferenz_id(&k.talent).cloned())
        .collect::<BTreeSet<_>>();
    let mut behalten = Vec::new();
    for (ordinal, wert) in kampfwerte.drain(..).enumerate() {
        if matches!(&wert.talent, Katalogreferenz::Aufgeloest { katalogart: Katalogart::Fertigkeit, id, .. } if aktive_talente.contains(id))
        {
            behalten.push(wert);
        } else {
            verworfen.push(verwerfung_fuer_referenz(
                Erstellungsschritt::Kampfwerte,
                Folgeentscheidungsart::Kampfwert,
                Verwerfungsgrund::UrsprungEntfallen,
                &format!("/kampfwerte/{ordinal}"),
                &wert.talent,
                KAMPF_REGEL,
                "Der Kampfwert wurde entfernt, weil das zugehörige Talent nicht mehr aktiv ist.",
            ));
        }
    }
    *kampfwerte = behalten;
}

fn bereinige_spielleiterentscheidungen(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
) -> Result<Vec<VerworfeneFolgeentscheidung>, Regelenginefehler> {
    if held.regelprofil.spielleiterentscheidungen.is_empty() || held.entscheidungen.is_empty() {
        return Ok(Vec::new());
    }
    let mut ohne_entscheidungen = held.clone();
    ohne_entscheidungen.entscheidungen.clear();
    ohne_entscheidungen
        .regelprofil
        .spielleiterentscheidungen
        .clear();
    let ausgewertet = werte_geprueftes_paket_aus(&ohne_entscheidungen, paket, false)?.held;
    let mut verworfen = Vec::new();
    for (ordinal, entscheidung) in held.entscheidungen.iter().enumerate() {
        if !held
            .regelprofil
            .spielleiterentscheidungen
            .contains(&entscheidung.id)
        {
            continue;
        }
        let gilt = ausgewertet
            .pruefergebnisse
            .iter()
            .any(|ergebnis| entscheidung_gilt(held, entscheidung, ergebnis));
        if !gilt {
            held.regelprofil
                .spielleiterentscheidungen
                .remove(&entscheidung.id);
            let regel = entscheidung.regel_id.as_str();
            verworfen.push(verwerfung(
                Erstellungsschritt::Abschluss,
                Folgeentscheidungsart::Spielleiterentscheidung,
                Verwerfungsgrund::FreigabegrundEntfallen,
                &format!("/entscheidungen/{ordinal}"),
                format!("SL-Entscheidung {}", entscheidung.id.as_str()),
                regel, quelle_fuer(regel),
                "Die Freigabe gilt für diese Auswahl nicht mehr. Das Protokoll bleibt erhalten; eine erneute Bestätigung ist erforderlich.",
            ));
        }
    }
    Ok(verworfen)
}

fn schritt_fuer_ursprung(referenz: &Katalogreferenz) -> Erstellungsschritt {
    match referenz_katalogart(referenz) {
        Katalogart::Rasse | Katalogart::Rassenvariante => Erstellungsschritt::Rasse,
        Katalogart::Kultur | Katalogart::Kulturvariante => Erstellungsschritt::Kultur,
        _ => Erstellungsschritt::Profession,
    }
}

fn regel_fuer_ursprung(referenz: &Katalogreferenz) -> &'static str {
    match referenz_katalogart(referenz) {
        Katalogart::Rasse | Katalogart::Rassenvariante => RASSE_REGEL,
        Katalogart::Kultur | Katalogart::Kulturvariante => KULTUR_REGEL,
        _ => PROFESSION_REGEL,
    }
}

fn referenz_katalogart(referenz: &Katalogreferenz) -> Katalogart {
    match referenz {
        Katalogreferenz::Aufgeloest { katalogart, .. }
        | Katalogreferenz::Ausstehend { katalogart, .. } => *katalogart,
    }
}

fn verwerfung_fuer_referenz(
    schritt: Erstellungsschritt,
    art: Folgeentscheidungsart,
    grund: Verwerfungsgrund,
    pfad: &str,
    referenz: &Katalogreferenz,
    regel: &str,
    meldung: &str,
) -> VerworfeneFolgeentscheidung {
    let (anzeig_name, quelle) = match referenz {
        Katalogreferenz::Aufgeloest {
            anzeig_name,
            quelle,
            ..
        } => (anzeig_name.clone(), quelle.clone()),
        Katalogreferenz::Ausstehend {
            anzeig_name,
            quelle,
            ..
        } => (
            anzeig_name.clone(),
            quelle.clone().unwrap_or_else(|| quelle_fuer(regel)),
        ),
    };
    verwerfung(
        schritt,
        art,
        grund,
        pfad,
        anzeig_name,
        regel,
        quelle,
        meldung,
    )
}

#[allow(clippy::too_many_arguments)]
fn verwerfung(
    schritt: Erstellungsschritt,
    art: Folgeentscheidungsart,
    grund: Verwerfungsgrund,
    pfad: &str,
    anzeig_name: String,
    regel: &str,
    quelle: Quellenreferenz,
    meldung: &str,
) -> VerworfeneFolgeentscheidung {
    VerworfeneFolgeentscheidung {
        schritt,
        art,
        grund,
        urspruenglicher_pfad: Pruefpfad::neu(pfad).expect("stabiler JSON-Pfad"),
        anzeig_name,
        regel_id: RegelId::neu(regel).expect("stabile Regel-ID"),
        quelle,
        meldung: meldung.to_owned(),
    }
}

fn sortiere_verwerfungen(werte: &mut [VerworfeneFolgeentscheidung]) {
    werte.sort_by(|links, rechts| {
        (
            links.schritt,
            links.urspruenglicher_pfad.as_str(),
            links.art,
            links.anzeig_name.as_str(),
        )
            .cmp(&(
                rechts.schritt,
                rechts.urspruenglicher_pfad.as_str(),
                rechts.art,
                rechts.anzeig_name.as_str(),
            ))
    });
}
