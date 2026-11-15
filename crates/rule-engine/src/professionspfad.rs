use super::*;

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
