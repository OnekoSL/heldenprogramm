//! Kenntnisse bei Spielbeginn. Das gemeinsame Budget berücksichtigt auch
//! während der Erschaffung gekaufte Steigerungen der beiden Zauber.
use std::collections::BTreeSet;

use super::*;

/// Gemeinsame Ausgabe der Grundverteilung einschließlich der Ritualwahl.
pub fn namen_mit_integra(w: &Namenswahl) -> BTreeMap<String, u8> {
    let mut namen = w.grundwissen.clone();
    if let Some(name) = &w.integra {
        namen
            .entry(name.clone())
            .and_modify(|q| *q = q.saturating_add(2))
            .or_insert(1);
    }
    namen
}

fn zfw(held: &Heldenentwurf, id: &KatalogId) -> i32 {
    held.zauber
        .as_ref()
        .and_then(|z| z.get(id))
        .filter(|z| z.aktiviert)
        .map_or(0, |z| z.endwert.max(0))
}

pub(super) fn pruefe(
    held: &Heldenentwurf,
    n: &Namenslehre,
    wahl: Option<&Namenswahl>,
) -> Result<(), String> {
    use Daemonenrang::{Gehoernt, Nieder};
    let minor = zfw(held, &n.minor);
    let maior = zfw(held, &n.maior);
    let gesamt = minor + maior;
    let Some(w) = wahl else {
        return Err(format!("Verteile {gesamt} Qualitätspunkte auf Wahre Namen und wähle den Bonus für Invocatio Integra."));
    };
    let mut bekannt = BTreeSet::new();
    let mut punkte = 0;
    let mut hohe = 0;
    let regel = |name: &str| {
        n.namen
            .get(name)
            .ok_or_else(|| format!("Unbekannter Wahrer Name ({name})."))
    };
    for (name, &q) in &w.grundwissen {
        let r = regel(name)?;
        if r.verbreitung < 4 || !(1..=r.maximum).contains(&q) {
            return Err(format!(
                "{name} erfordert Verbreitung 4 oder höher und Qualität 1 bis {}.",
                r.maximum
            ));
        }
        bekannt.insert(name);
        punkte += i32::from(q);
        if r.rang == Gehoernt {
            hohe += i32::from(q);
        }
    }
    if punkte != gesamt || hohe > maior {
        return Err(format!("{punkte} von {gesamt} Qualitätspunkten verteilt. Mindestens {minor} müssen auf niedere Dämonen entfallen."));
    }
    let integra = held
        .sonderfertigkeiten
        .iter()
        .any(|sf| heldenreferenz_id(&sf.katalog) == Some(&n.integra));
    match (&w.integra, integra) {
        (Some(name), true) => {
            let r = regel(name)?;
            match w.grundwissen.get(name) {
                Some(q) if *q + 2 <= r.maximum => (),
                None if r.verbreitung == 3 => { bekannt.insert(name); }
                _ => return Err(format!("Für {name} ist der Bonus nicht möglich. Erhöhe einen bekannten Namen um zwei bis höchstens zum Maximum oder wähle einen neuen mit Verbreitung 3.")),
            }
        }
        (None, false) => (),
        _ => return Err("Die Bonuswahl muss zu Invocatio Integra passen.".into()),
    }
    let besitz = gewaehlter_besitzgegenstand(held).and_then(heldenreferenz_id) == Some(&n.besitz);
    if besitz {
        if besitzstufe(held).is_none()
            || w.niedere.len() != usize::from(n.niedere)
            || w.gehoernte.len() != usize::from(n.gehoernte)
        {
            return Err(format!(
                "Besonderer Besitz erfordert zusätzlich {} niedere und {} gehörnte Dämonen.",
                n.niedere, n.gehoernte
            ));
        }
        let mut summe = 0;
        for (liste, ausgeschlossen) in [(&w.niedere, Gehoernt), (&w.gehoernte, Nieder)] {
            for (name, &q) in liste {
                let r = regel(name)?;
                if !bekannt.insert(name)
                    || r.rang == ausgeschlossen
                    || r.verbreitung < 3
                    || !(1..=r.maximum).contains(&q)
                {
                    return Err(format!("{name} ist bereits bekannt oder passt in Rang, Verbreitung oder Qualität nicht zum Besonderen Besitz."));
                }
                summe += i32::from(q);
            }
        }
        if summe > i32::from(n.gesamtqualitaet) {
            return Err(format!(
                "Besonderer Besitz umfasst höchstens {} Qualitätspunkte. Gewählt sind {summe}.",
                n.gesamtqualitaet
            ));
        }
    } else if !w.niedere.is_empty() || !w.gehoernte.is_empty() {
        return Err("Wähle für zusätzliche Wahre Namen den Vorteil Besonderer Besitz und die dazugehörige Ausstattungsoption.".into());
    }
    let mut thesen = BTreeSet::new();
    let mut rest = BTreeMap::new();
    for t in &w.thesen {
        let name = t.name.trim();
        if !n.konstruktion.contains(&t.zauber)
            || name.is_empty()
            || name.chars().count() > 80
            || name.chars().any(char::is_control)
            || !thesen.insert((&t.zauber, name.to_lowercase()))
            || !(4..=7).contains(&t.verbreitung)
            || !(1..=7).contains(&t.qualitaet)
        {
            return Err("Jede Konstruktionsthese braucht einen eindeutigen Namen, Verbreitung 4 bis 7 und Qualität 1 bis 7.".into());
        }
        if let Some(v) = n
            .vorlagen
            .iter()
            .find(|v| v.zauber == t.zauber && v.name.to_lowercase() == name.to_lowercase())
        {
            if v.verbreitung != t.verbreitung || t.qualitaet > v.qualitaet {
                return Err(format!(
                    "Für {} gilt Verbreitung {} und höchstens Qualität {}.",
                    v.name, v.verbreitung, v.qualitaet
                ));
            }
        }
        let budget = rest
            .entry(&t.zauber)
            .or_insert_with(|| zfw(held, &t.zauber));
        *budget -= i32::from(t.qualitaet);
        if *budget < 0 {
            return Err(format!(
                "Die Gesamtqualität der Konstruktionsthesen übersteigt den ZfW von {}.",
                t.zauber.as_str()
            ));
        }
    }
    Ok(())
}
