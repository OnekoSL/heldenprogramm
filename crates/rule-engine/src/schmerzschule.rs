//! Sonderfälle kurzer Schulzeit, persönlicher Eignung und des Lehrkanons.
use super::*;

/// Zusätzliche freie Wahlen für den geprüften Lehrplan. Hinweise zu anderen
/// Schulen sind keine pauschale Freigabe ihrer Merkmale.
pub const SCHMERZSCHULMERKMALE: [&str; 5] = [
    "affinitaet-zu-daemonen",
    "affinitaet-zu-elementaren",
    "einbildungen",
    "schlafstoerungen",
    "wahnvorstellungen",
];

pub(super) fn pruefe_weg(
    schule: &Schmerzschule,
    regel: &HistorischeAusbildung,
    zeit: &Ausbildungszeit,
    jahr: u16,
) -> Result<(), (&'static str, String)> {
    let Some(wahl) = &zeit.schmerzschule else {
        return Err(("SCHMERZSCHULE_WAHL_FEHLT","Bitte Vorbildung oder Fertigstellung nach der Flucht und die persönlichen Voraussetzungen angeben.".into()));
    };
    let Some(weg) = wahl.weg else {
        return Err((
            "SCHMERZSCHULE_WAHL_FEHLT",
            "Bitte den Ausbildungsweg für die kurze Betriebszeit der Schule angeben.".into(),
        ));
    };
    let flucht = weg == Schulabschlussweg::NachFlucht;
    if regel.ab_bf == Some(jahr) && wahl.nach_eroeffnung != Some(true) {
        let code = if wahl.nach_eroeffnung.is_none() {
            "AUSBILDUNGSZEIT_FEHLT"
        } else {
            "AUSBILDUNGSZEIT_UNGUELTIG"
        };
        return Err((
            code,
            format!(
                "Der Abschluss im Eröffnungsjahr muss nach der Eröffnung liegen ({}).",
                schule.eroeffnung
            ),
        ));
    }
    let nachher = match Some(jahr).cmp(&regel.schliessung_bf) {
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Equal => !zeit.vor_schliessung.ok_or_else(|| {
            (
                "AUSBILDUNGSZEIT_FEHLT",
                format!(
                    "Bitte angeben, ob der Abschluss vor der Schließung lag ({}).",
                    regel.ereignis
                ),
            )
        })?,
    };
    if nachher != flucht {
        return Err(("AUSBILDUNGSZEIT_UNGUELTIG","Vor der Auflösung ist der Schulabschluss mit privater Vorbildung möglich. Danach kommt nur die Fertigstellung beim geflohenen Lehrmeister infrage.".into()));
    }
    let lehrer = wahl.lehrmeister.as_deref().unwrap_or("").trim();
    if let Some(ordnung) = &schule.ordnung {
        if (regel.ab_bf != Some(jahr) && wahl.nach_eroeffnung.is_some())
            || (regel.schliessung_bf != Some(jahr) && zeit.vor_schliessung.is_some())
        {
            return Err(("AUSBILDUNGSZEIT_UNGUELTIG",
                "Die Einordnung zur Eröffnung oder Schließung gehört nur in das jeweilige Ereignisjahr.".into()));
        }
        if !flucht && wahl.lehrmeister.is_some() {
            return Err(("SCHMERZSCHULE_LEHRMEISTER",
                "Die Angabe eines Lehrmeisters nach der Flucht gehört nicht zum Abschluss an der Schule.".into()));
        }
        if flucht && ordnung.ausgeschlossen(lehrer) {
            return Err(("SCHMERZSCHULE_LEHRMEISTER", ordnung.fluchthinweis.clone()));
        }
    }
    if flucht
        && (lehrer.is_empty()
            || lehrer.chars().count() > 120
            || !lehrer.chars().any(char::is_alphabetic)
            || wahl
                .lehrmeister
                .as_deref()
                .is_some_and(|n| n.chars().any(char::is_control)))
    {
        return Err(("SCHMERZSCHULE_LEHRMEISTER","Für die bereits fast abgeschlossene Ausbildung fehlt die Angabe des Lehrmeisters nach der Flucht.".into()));
    }
    Ok(())
}

pub(super) fn eignung(
    zeit: Option<&Ausbildungszeit>,
    regel: &HistorischeAusbildung,
) -> Option<(&'static str, &'static str)> {
    let wahl = zeit?.schmerzschule.as_ref()?;
    if regel.schmerzschule.is_none() {
        return Some((
            "AUSBILDUNGSZEIT_PROFIL",
            "Die Angaben zur Schule der Schmerzen gehören zu einem anderen Ausbildungsprofil.",
        ));
    }
    let fragen = [
        wahl.kult_aufgeschlossen,
        wahl.skrupellos,
        wahl.gruppe_geeignet,
    ];
    if fragen.contains(&Some(false)) {
        return Some(("SCHMERZSCHULE_VORAUSSETZUNG","Die Ausbildung setzt damalige Aufgeschlossenheit gegenüber dem Belkelel-Kult und äußerste Skrupellosigkeit voraus. Die Figur muss für Gruppe und Abenteuer außerhalb des Einflussbereichs der zwölfgöttlichen Kirchen geeignet sein."));
    }
    fragen.contains(&None).then_some(("SCHMERZSCHULE_WAHL_FEHLT","Bitte die Haltung zum Kult, die Skrupellosigkeit während der Ausbildung und die Eignung für Gruppe und Abenteuer angeben."))
}

// Die Schule bevorzugt die eigene Fassung selbst dann, wenn die fremde
// Formel im Kanon verbreiteter ist.
pub(super) fn erlaubte_form<'a>(
    s: &'a Schmerzschule,
    l: &'a Lehrangebot,
    z: &Zaubereintrag,
) -> &'a RegeldatenKatalogreferenz {
    if z.repraesentationen.contains(&l.repraesentation) {
        &l.repraesentation
    } else {
        &s.kanon
    }
}

pub(super) fn elementare_herbeirufung(z: &Zaubereintrag, form: &RegeldatenKatalogreferenz) -> bool {
    let merkmale = z
        .merkmalsvarianten
        .iter()
        .find(|v| v.repraesentationen.contains(form))
        .map_or(&z.merkmale, |v| &v.merkmale);
    [Zaubermerkmalart::Elementar, Zaubermerkmalart::Herbeirufung]
        .iter()
        .all(|m| merkmale.iter().any(|e| e.merkmal == *m))
}
