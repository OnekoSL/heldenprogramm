use super::*;
use std::collections::BTreeSet;

/// Liefert die vollständige Vererbungskette in Auswertungsreihenfolge.
/// Fremde Basen, fehlende Eltern und Zyklen ergeben keinen gültigen Pfad.
pub fn professionspaketpfad(
    paket: &Regelpaket,
    art: Katalogart,
    id: &KatalogId,
) -> Option<Vec<(Katalogart, KatalogId)>> {
    let mut pfad = Vec::new();
    let mut aktuell = (art, id.clone());
    loop {
        if pfad.contains(&aktuell) {
            return None;
        }
        pfad.push(aktuell.clone());
        match aktuell.0 {
            Katalogart::Profession => {
                paket.kataloge.profession.get(&aktuell.1)?;
                pfad.reverse();
                return Some(pfad);
            }
            Katalogart::Professionsvariante => {
                let eltern = paket.kataloge.professionsvariante.get(&aktuell.1)?;
                let RegeldatenKatalogreferenz::Aufgeloest { katalogart, id } =
                    eltern.basisreferenz.as_ref()?
                else {
                    return None;
                };
                aktuell = (*katalogart, id.clone());
            }
            _ => return None,
        }
    }
}

/// Eine ausdrücklich am Elternprofil gebundene Wahl ist kein Haupteintrag.
pub fn ist_gebundene_professionsvariante(paket: &Regelpaket, id: &KatalogId) -> bool {
    if !paketursprung_ab_schema_24(paket, Katalogart::Professionsvariante, id) {
        return false;
    }
    paket
        .kataloge
        .professionsvariante
        .get(id)
        .and_then(|variante| variante.basisreferenz.as_ref())
        .and_then(|referenz| match referenz {
            RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Professionsvariante,
                id,
            } => paket.kataloge.professionsvariante.get(id),
            _ => None,
        })
        .is_some_and(|eltern| {
            eltern
                .variantenwahlgruppen
                .iter()
                .any(|gruppe| gruppe.optionen.contains(id))
        })
}

pub(super) fn pruefe_gebundene_professionsvarianten(
    auswertung: &mut Auswertung,
    paket: &Regelpaket,
) -> Result<Option<Vec<Katalogreferenz>>, Regelenginefehler> {
    let Some(auswahlen) = auswertung.held.auswahlen.as_ref() else {
        return Ok(None);
    };
    if !auswahlen.professionsvarianten.iter().any(|referenz| {
        heldenreferenz_id(referenz).is_some_and(|id| ist_gebundene_professionsvariante(paket, id))
    }) {
        return Ok(None);
    }
    let vorher = voraussetzungen::zustand_vor_profession_geprueft(&auswertung.held, paket)?;
    let auswahlen = auswahlen.clone();
    let basis = auswahlen.profession.as_ref().and_then(heldenreferenz_id);
    let mut erreichbar = basis
        .map(|id| (Katalogart::Profession, id.clone()))
        .into_iter()
        .collect::<BTreeSet<_>>();
    let mut gesperrt = BTreeSet::new();
    let mut geprueft = BTreeSet::new();
    for referenz in sortierte_professionsvarianten(&auswahlen.professionsvarianten, paket) {
        let Some(id) = heldenreferenz_id(&referenz) else {
            continue;
        };
        let Some(pfad) = professionspaketpfad(paket, Katalogart::Professionsvariante, id) else {
            continue;
        };
        let eltern_fehlen = pfad[..pfad.len() - 1]
            .iter()
            .any(|eltern| !erreichbar.contains(eltern));
        if !ist_gebundene_professionsvariante(paket, id) {
            if !eltern_fehlen {
                erreichbar.insert((Katalogart::Professionsvariante, id.clone()));
            }
            continue;
        }
        let pruefpfad = "/auswahlen/professionsvarianten";
        if !geprueft.insert(id.clone()) {
            gesperrt.insert(id.clone());
            erreichbar.remove(&(Katalogart::Professionsvariante, id.clone()));
            auswertung.fehler(
                PROFESSION_REGEL,
                "PROFESSION_VARIANTE_MEHRFACH",
                pruefpfad,
                "Die gebundene Professionsvariante wurde mehrfach gewählt.",
            );
            continue;
        }
        if eltern_fehlen || auswahlen.professionshauptvariante.as_ref() == Some(id) {
            gesperrt.insert(id.clone());
            auswertung.fehler(
                PROFESSION_REGEL,
                "PROFESSION_VARIANTE_ELTERNPROFIL_FEHLT",
                pruefpfad,
                "Die gebundene Professionsvariante muss innerhalb ihres gewählten Elternprofils ausgewählt werden.",
            );
            continue;
        }
        let anforderungen = professionsanforderungen_im_pfad(&vorher, paket, &pfad);
        let hinweise = rkp_zugangshinweise(&vorher, paket, Katalogart::Professionsvariante, id);
        let fehlt = anforderungen
            .iter()
            .any(|a| a.status != Anforderungsstatus::Erfuellt);
        if fehlt
            || hinweise
                .iter()
                .any(|h| h.status == RkpZugangsstatus::Gesperrt)
        {
            gesperrt.insert(id.clone());
            for anforderung in anforderungen
                .iter()
                .filter(|a| a.status != Anforderungsstatus::Erfuellt)
            {
                for code in [
                    "PROFESSIONSVORAUSSETZUNG_NICHT_ERFUELLT",
                    "PROFESSION_VORAUSSETZUNG_NICHT_ERFUELLT",
                ] {
                    auswertung.fehler(PROFESSION_REGEL, code, pruefpfad, &anforderung.meldung);
                }
            }
            auswertung.uebernehme_rkp_zugangshinweise(hinweise, PROFESSION_REGEL, pruefpfad);
        } else {
            erreichbar.insert((Katalogart::Professionsvariante, id.clone()));
        }
    }
    if gesperrt.is_empty() {
        return Ok(None);
    }
    let wirksam = auswertung
        .held
        .auswahlen
        .as_mut()
        .expect("vorhandene Auswahl");
    wirksam
        .professionsvarianten
        .retain(|referenz| !heldenreferenz_id(referenz).is_some_and(|id| gesperrt.contains(id)));
    Ok(Some(auswahlen.professionsvarianten))
}

pub(super) fn sortierte_professionsvarianten(
    referenzen: &[Katalogreferenz],
    paket: &Regelpaket,
) -> Vec<Katalogreferenz> {
    let mut sortiert = referenzen.to_vec();
    sortiert.sort_by_key(|referenz| {
        let tiefe = heldenreferenz_id(referenz)
            .and_then(|id| professionspaketpfad(paket, Katalogart::Professionsvariante, id))
            .map_or(usize::MAX, |p| p.len());
        (tiefe, referenz_sortierschluessel(referenz))
    });
    sortiert
}
