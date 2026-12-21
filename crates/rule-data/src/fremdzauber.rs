//! Eine abweichende Repräsentation bindet genau einen bereits gewährten
//! Spruch im selben Profil. Zwei komplementäre Wahlen dürfen ihn anbieten.
use super::*;

fn ziel(r: &RegeldatenKatalogreferenz, art: Katalogart) -> Option<&KatalogId> {
    match r {
        RegeldatenKatalogreferenz::Aufgeloest { katalogart, id } if *katalogart == art => Some(id),
        _ => None,
    }
}

fn gueltig(m: &ProfessionsMagiepaket, p: &Regelpaket) -> bool {
    let Some(basis) = m
        .repraesentation
        .as_ref()
        .and_then(|r| ziel(r, Katalogart::Repraesentation))
    else {
        return false;
    };
    if basis.as_str() != "gildenmagisch" || !p.kataloge.repraesentation.contains_key(basis) {
        return false;
    }
    let mut gesehen = BTreeSet::new();
    m.fremdzauber.iter().all(|f| {
        let (Some(id), Some(rep)) = (
            ziel(&f.zauber, Katalogart::Zauber),
            ziel(&f.repraesentation, Katalogart::Repraesentation),
        ) else {
            return false;
        };
        gesehen.insert(id)
            && p.kataloge.repraesentation.contains_key(rep)
            && fremdaufschlag(rep).is_some()
            && m.zauber.iter().any(|e| match e {
                WertOderWahlgruppe::Wert { vergabe } => vergabe.referenz == f.zauber,
                WertOderWahlgruppe::Wahl { gruppe } => gruppe.optionen.contains(&f.zauber),
            })
            && p.kataloge.zauber.get(id).is_some_and(|z| {
                z.komplexitaet.is_some()
                    && z.eigenschaftsprobe.is_some_and(|probe| {
                        !probe.contains(&Zauberprobeneigenschaft::GesteigerteEigenschaft)
                    })
                    && z.repraesentationen.contains(&f.repraesentation)
            })
    })
}

/// Unterstützte Fremdformeln der gildenmagischen Ausbildung ab Schema 36.
pub fn fremdaufschlag(rep: &KatalogId) -> Option<i16> {
    match rep.as_str() {
        "elfisch" | "druidisch" | "hexisch" => Some(2),
        // WdH S. 19 und WdZ S. 73. Die Ausnahme für Scharlatane gilt
        // nicht für die hier geprüfte gildenmagische Ausbildung.
        "schelmisch" => Some(3),
        "borbaradianisch" => Some(1),
        _ => None,
    }
}

pub(super) fn pruefe(p: &Regelpaket, probleme: &mut Vec<Regeldatenproblem>) {
    for (art, katalog, index) in [
        (
            "profession",
            &p.kataloge.profession,
            &p.referenzindex.profession,
        ),
        (
            "professionsvariante",
            &p.kataloge.professionsvariante,
            &p.referenzindex.professionsvariante,
        ),
    ] {
        for (id, eintrag) in katalog {
            let Some(m) = eintrag
                .magiepaket
                .as_ref()
                .filter(|m| !m.fremdzauber.is_empty())
            else {
                continue;
            };
            let v36 = p.manifest.schema_version.wert() >= 36
                && index
                    .get(id)
                    .and_then(|i| i.ursprungs_schema_version)
                    .is_some_and(|v| v.wert() >= 36);
            if !v36 || !gueltig(m, p) {
                validation::problem(probleme, "FREMDZAUBER_UNGUELTIG",
                    &format!("/kataloge/{art}/{}/magiepaket/fremdzauber", id.as_str()),
                    &eintrag.quelle, "Eine Fremdformel benötigt Schema 36, eine eindeutige Startvergabe im gildenmagischen Profil und eine belegte andere Repräsentation mit Probe und Komplexität.");
            }
        }
    }
}

#[test]
fn fremdspalten_fuer_gildenmagische_ausbildung() {
    let aufschlag = |id| fremdaufschlag(&KatalogId::neu(id).unwrap());
    assert_eq!(aufschlag("schelmisch"), Some(3));
    assert_eq!(aufschlag("elfisch"), Some(2));
    assert_eq!(aufschlag("borbaradianisch"), Some(1));
    assert_eq!(aufschlag("unbekannt"), None);
}
