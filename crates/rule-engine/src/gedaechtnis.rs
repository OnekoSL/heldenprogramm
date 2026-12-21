//! Die GP-Staffel und die Rabatte auf Sonderfertigkeiten stehen im Paket.
//! Für die Bindung zählen nur die neu berechneten Startzauber des Profils.
use super::*;
use std::collections::BTreeSet;

const GEDAECHTNIS: &str = "gutes-gedaechtnis";

pub(super) fn pruefe(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    wahl: &Merkmalswahl,
) -> Result<Option<i32>, String> {
    match (
        heldenreferenz_id(&wahl.katalog).map(KatalogId::as_str),
        &wahl.auspraegung,
    ) {
        (Some(GEDAECHTNIS), Merkmalsauspraegung::Boolean(true)) => Ok(None),
        (Some(GEDAECHTNIS), _) => Err("Gutes Gedächtnis muss als Vorteil aktiviert sein.".into()),
        (Some("thesisgebunden"), Merkmalsauspraegung::Spezialisierung(text)) => {
            anzahl_thesen(text, |id| {
                held.zauber
                    .as_ref()
                    .and_then(|liste| liste.get(id))
                    .is_some_and(|zauber| {
                        zauber.aktiviert
                            && zauber.startwert_aus_paketen.is_some_and(|wert| wert > 0)
                            && !druidisch(&zauber.repraesentation)
                            && heldenreferenz_id(&zauber.katalog) == Some(id)
                            && paket.kataloge.zauber.contains_key(id)
                    })
            })
            .map(Some)
        }
        (Some("thesisgebunden"), _) => {
            Err("Für Thesisgebunden fehlt die Auswahl der Grundzauber.".into())
        }
        _ => Ok(None),
    }
}

fn anzahl_thesen(text: &str, grundzauber: impl Fn(&KatalogId) -> bool) -> Result<i32, String> {
    let mut ids = BTreeSet::new();
    for zeile in text.lines().map(str::trim).filter(|s| !s.is_empty()) {
        let id = KatalogId::neu(zeile).map_err(|_| "Bitte eine Zauber-ID je Zeile angeben.")?;
        if !grundzauber(&id) {
            return Err(format!(
                "„{zeile}“ gehört nicht zu den aktiven Grundzaubern der Ausbildung."
            ));
        }
        if !ids.insert(id) {
            return Err(format!("„{zeile}“ ist bereits an eine Thesis gebunden."));
        }
    }
    if ids.is_empty() {
        return Err("Für Thesisgebunden ist mindestens ein Grundzauber auszuwählen.".into());
    }
    i32::try_from(ids.len()).map_err(|_| "Zu viele Grundzauber.".into())
}

pub(super) fn aktiv(held: &Heldenentwurf, paket: &Regelpaket) -> bool {
    magiermerkmale_aktiv(paket)
        && held.vorteile.iter().flatten().any(|wahl| {
            wahl.voraussetzungen_erfuellt
                && wahl.auspraegung == Merkmalsauspraegung::Boolean(true)
                && heldenreferenz_id(&wahl.katalog).is_some_and(|id| id.as_str() == GEDAECHTNIS)
        })
}

pub(super) fn beguenstigt(paket: &Regelpaket, id: &KatalogId) -> bool {
    matches!(
        paket.kataloge.fertigkeit.get(id),
        Some(
            Fertigkeitseintrag::Talent {
                probe: Talentprobe::Sprache { .. },
                ..
            } | Fertigkeitseintrag::Liturgiekenntnis { .. }
                | Fertigkeitseintrag::Ritualkenntnis { .. }
        )
    )
}

#[derive(Clone, Copy)]
pub(super) enum Rabatt {
    Kein,
    Normal,
    Druidisch,
}

impl From<bool> for Rabatt {
    fn from(aktiv: bool) -> Self {
        if aktiv {
            Self::Normal
        } else {
            Self::Kein
        }
    }
}

fn druidisch(repraesentation: &Katalogreferenz) -> bool {
    matches!(repraesentation, Katalogreferenz::Aufgeloest {
        katalogart: Katalogart::Repraesentation, id, ..
    } if id.as_str() == "druidisch")
}

/// WdZ2 S. 318. Die Sonderregel ersetzt den gewöhnlichen Faktor nur
/// beim Zusammentreffen von Kenntnis und Spruchrepräsentation.
pub(super) fn zauberrabatt(aktiv: bool, zauber: &Zauberzustand) -> Rabatt {
    if aktiv && zauber.eigene_repraesentation && druidisch(&zauber.repraesentation) {
        Rabatt::Druidisch
    } else {
        aktiv.into()
    }
}

/// Die Spaltenwahl ist bereits erfolgt. Jede einzelne Tabellenstufe wird
/// kaufmännisch gerundet, unabhängig von der Bündelung im Entwurf.
pub(super) fn kosten(ap: i32, rabatt: impl Into<Rabatt>) -> i32 {
    match rabatt.into() {
        Rabatt::Kein => ap,
        Rabatt::Normal => (3 * ap + 2) / 4,
        Rabatt::Druidisch => (2 * ap + 1) / 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eine_auswahl_zaehlt_jeden_grundzauber_genau_einmal() {
        let grundzauber = |id: &KatalogId| matches!(id.as_str(), "eins" | "zwei");
        assert_eq!(anzahl_thesen("eins", grundzauber), Ok(1));
        assert_eq!(anzahl_thesen(" eins \r\n zwei\n", grundzauber), Ok(2));
        for text in ["", "  ", "eins\neins", "eins\nfremd", "eins zwei"] {
            assert!(anzahl_thesen(text, grundzauber).is_err());
        }
    }

    #[test]
    fn sprache_und_kenntnisse_getrennt_von_schrift_und_anderen_talenten() {
        let paket = serde_json::from_slice(include_bytes!(
            "../tests/fixtures/sprachschriftwahl.rulepack.json"
        ))
        .unwrap();
        let rabatt = |name| beguenstigt(&paket, &KatalogId::neu(name).unwrap());
        for id in [
            "sprache-a",
            "neutrale-kenntnis",
            "neutrale-liturgiekenntnis",
        ] {
            assert!(rabatt(id));
        }
        for id in ["schrift-x", "neutrales-talent", "unbekannt"] {
            assert!(!rabatt(id));
        }
    }

    #[test]
    fn druidische_lernkosten_nur_mit_kenntnis_und_passender_repraesentation() {
        let p: Regelpaket =
            serde_json::from_slice(include_bytes!("../tests/fixtures/neutral.rulepack.json"))
                .unwrap();
        let referenz =
            |art, name| heldenreferenz_aus_index(&p, art, &KatalogId::neu(name).unwrap()).unwrap();
        let mut zauber = Zauberzustand {
            katalog: referenz(Katalogart::Zauber, "neutraler-zauber"),
            aktiviert: true,
            startwert_aus_paketen: Some(0),
            steigerungen: vec![],
            endwert: 0,
            komplexitaet: Zauberkomplexitaet::D,
            effektive_steigerungsspalte: Steigerungsspalte::D,
            repraesentation: referenz(Katalogart::Repraesentation, "neutrale-repraesentation"),
            eigene_repraesentation: true,
            hauszauber: false,
            merkmale: vec![],
            begabung_zauber: false,
        };
        let preise = |aktiv, z: &Zauberzustand| {
            let rabatt = zauberrabatt(aktiv, z);
            [
                aktivierungskosten(Steigerungsspalte::E),
                steigerungskosten(4, Steigerungsspalte::D).unwrap(),
            ]
            .map(|ap| kosten(ap, rabatt))
        };
        assert_eq!(preise(true, &zauber), [4, 13]);
        let Katalogreferenz::Aufgeloest { id, .. } = &mut zauber.repraesentation else {
            unreachable!()
        };
        *id = KatalogId::neu("druidisch").unwrap();
        assert_eq!(preise(false, &zauber), [5, 17]);
        assert_eq!(preise(true, &zauber), [3, 11]);
        zauber.eigene_repraesentation = false;
        assert_eq!(preise(true, &zauber), [4, 13]);
    }

    #[test]
    fn rundung_je_lernschritt_nach_der_spaltenwahl() {
        assert_eq!(
            [1, 2, 3, 4, 5, 6, 7, 8].map(|ap| kosten(ap, true)),
            [1, 2, 2, 3, 4, 5, 5, 6]
        );
        assert_eq!(kosten(20, false), 20);
    }
}
