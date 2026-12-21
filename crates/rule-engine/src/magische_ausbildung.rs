//! Die Ausbildung trennt den Einsatz von der Belegpflicht beim Erwerb.
//! Erst die fertigen Zauberwerte entscheiden über die Einsatzvoraussetzungen.
//! AP werden erst mit den endgültigen Lernspalten gebucht.
use super::*;
use std::collections::BTreeSet;
use MagischeAusbildungsart::*;

fn regel<'a>(s: &Sonderfertigkeitszustand, p: &'a Regelpaket) -> Option<&'a MagischeAusbildung> {
    p.kataloge
        .sonderfertigkeit
        .get(heldenreferenz_id(&s.katalog)?)?
        .magische_ausbildung
        .as_ref()
}

fn aktiv<'h, 'a: 'h>(
    h: &'h Heldenentwurf,
    p: &'a Regelpaket,
    art: MagischeAusbildungsart,
) -> impl Iterator<Item = &'a MagischeAusbildung> + 'h {
    h.sonderfertigkeiten
        .iter()
        .filter(|s| s.erworben && s.einsetzbar)
        .filter_map(|s| regel(s, p))
        .filter(move |r| r.art == art)
}

pub(super) fn harmonisiert<'a>(
    h: &Heldenentwurf,
    p: &'a Regelpaket,
) -> BTreeSet<&'a Zaubermerkmal> {
    aktiv(h, p, ElementarharmonisierteAura)
        .flat_map(|r| &r.elemente)
        .collect()
}

fn hat_merkmal(h: &Heldenentwurf, name: &str) -> bool {
    h.vorteile.iter().chain(&h.nachteile).flatten().any(|m| {
        m.voraussetzungen_erfuellt
            && heldenreferenz_id(&m.katalog).is_some_and(|id| id.as_str() == name)
    })
}

pub(super) fn repraesentationen<'a>(h: &'a Heldenentwurf, p: &'a Regelpaket) -> BTreeSet<&'a str> {
    h.sonderfertigkeiten
        .iter()
        .filter(|s| s.erworben && s.einsetzbar)
        .filter_map(|s| {
            if let Some(name) = heldenreferenz_id(&s.katalog)?
                .as_str()
                .strip_prefix("repraesentation-")
            {
                return Some(name);
            }
            regeldatenreferenz_id(regel(s, p)?.repraesentation.as_ref()?).map(KatalogId::as_str)
        })
        .collect()
}

pub(super) fn matrixrabatt(h: &Heldenentwurf, p: &Regelpaket) -> bool {
    let aktive = merkmalskenntnisse::aktive(h, p);
    aktive.len() >= 3
        || aktive
            .iter()
            .any(|m| m.merkmal == Zaubermerkmalart::Metamagie)
        || repraesentationen(h, p).len() >= 2
}

pub(super) fn listenpreis(
    art: Option<MagischeAusbildungsart>,
    preis: f64,
    kontext: &Auswertungskontext<'_>,
) -> f64 {
    match art {
        Some(ElementarharmonisierteAura)
            if hat_merkmal(kontext.held, "affinitaet-zu-elementaren") =>
        {
            500.0
        }
        Some(ZweiteRepraesentation) if kontext.magiestatus == Some(Magiestatus::Halbzauberer) => {
            3000.0
        }
        _ => preis,
    }
}

fn aura_erlaubt(r: &MagischeAusbildung, h: &Heldenentwurf, p: &Regelpaket) -> bool {
    let aktive = merkmalskenntnisse::aktive(h, p);
    if aktive
        .iter()
        .any(|m| m.merkmal == Zaubermerkmalart::Daemonisch)
        || [
            "schwache-ausstrahlung",
            "schwacher-astralkoerper",
            "paktierer",
        ]
        .iter()
        .any(|id| hat_merkmal(h, id))
    {
        return false;
    }
    r.elemente.iter().any(|m| {
        aktive.contains(m)
            || m.aspekt.as_ref().is_some_and(|a| {
                hat_merkmal(
                    h,
                    &format!("begabung-merkmal-elementar-{}", a.to_lowercase()),
                )
            })
    })
}

// Bei der Erschaffung zählt die niedrigste Probeneigenschaft. Die
// bisherige Zehnergrenze gehört nur zum Selbststudium.
pub(super) fn fremdmaximum(
    p: &Regelpaket,
    werte: Option<&BTreeMap<Eigenschaft, Wertzustand>>,
    id: &KatalogId,
) -> Option<i32> {
    if p.manifest.schema_version.wert() < 36 {
        return Some(10);
    }
    probengrenzen(p, werte, id).map(|(minimum, _)| minimum)
}

/// Für fremde Formeln zählt der niedrigste, für eigene der höchste
/// tatsächlich in der Probe vorkommende Eigenschaftswert.
pub(super) fn probengrenzen(
    p: &Regelpaket,
    werte: Option<&BTreeMap<Eigenschaft, Wertzustand>>,
    id: &KatalogId,
) -> Option<(i32, i32)> {
    let probe = p.kataloge.zauber.get(id)?.eigenschaftsprobe?;
    let werte = werte?;
    let (mut minimum, mut maximum) = (i32::MAX, 0);
    for eigenschaft in probe {
        use Zauberprobeneigenschaft::*;
        let e = match eigenschaft {
            Mu => Eigenschaft::Mut,
            Kl => Eigenschaft::Klugheit,
            In => Eigenschaft::Intuition,
            Ch => Eigenschaft::Charisma,
            Ff => Eigenschaft::Fingerfertigkeit,
            Ge => Eigenschaft::Gewandtheit,
            Ko => Eigenschaft::Konstitution,
            Kk => Eigenschaft::Koerperkraft,
            GesteigerteEigenschaft => return None,
        };
        let wert = werte.get(&e)?.endwert.wert().floor() as i32;
        minimum = minimum.min(wert);
        maximum = maximum.max(wert);
    }
    Some((minimum.max(0), maximum))
}

fn zweite_erlaubt(index: usize, r: &MagischeAusbildung, h: &Heldenentwurf, p: &Regelpaket) -> bool {
    let Some(ziel) = r.repraesentation.as_ref().and_then(regeldatenreferenz_id) else {
        return false;
    };
    let erste: BTreeSet<_> = h
        .sonderfertigkeiten
        .iter()
        .filter(|s| s.erworben && s.einsetzbar)
        .filter_map(|s| {
            heldenreferenz_id(&s.katalog)?
                .as_str()
                .strip_prefix("repraesentation-")
        })
        .collect();
    if erste.len() != 1
        || erste.contains(ziel.as_str())
        || h.sonderfertigkeiten.iter().enumerate().any(|(i, s)| {
            i != index
                && s.erworben
                && regel(s, p).is_some_and(|a| a.art == ZweiteRepraesentation)
                && if h.sonderfertigkeiten[index].erworben {
                    i < index
                } else {
                    heldenreferenz_id(&s.katalog)
                        != heldenreferenz_id(&h.sonderfertigkeiten[index].katalog)
                }
        })
    {
        return false;
    }
    // Nur schon vor dem Erwerb erreichbare Punkte zählen zur Schwelle.
    // Eine spätere Steigerung in eigener Repräsentation bleibt möglich.
    h.zauber
        .iter()
        .flatten()
        .filter(|(_, z)| z.aktiviert && heldenreferenz_id(&z.repraesentation) == Some(ziel))
        .filter_map(|(id, z)| {
            Some(
                z.endwert
                    .clamp(0, fremdmaximum(p, h.eigenschaften.as_ref(), id)?),
            )
        })
        .sum::<i32>()
        >= 50
}

pub(super) fn hindernis(index: usize, h: &Heldenentwurf, p: &Regelpaket) -> Option<&'static str> {
    let s = &h.sonderfertigkeiten[index];
    let r = regel(s, p)?;
    let monate = r.art.lernmonate()?;
    // Bei einer enthaltenen Lehre ist die Schule selbst der Nachweis.
    if r.art == Lernnachweis && s.herkunft != Sonderfertigkeitsherkunft::Gekauft {
        return None;
    }
    match r.art {
        ElementarharmonisierteAura if !aura_erlaubt(r,h,p) =>
            return Some("Die Aura benötigt eine passende Elementkenntnis oder Begabung und erlaubt keine dämonische Bindung."),
        ZweiteRepraesentation if !zweite_erlaubt(index,r,h,p) =>
            return Some("Die zweite Repräsentation erfordert genau eine bisherige Repräsentation und 50 ZfP in der neuen Repräsentation."),
        _ => {}
    }
    if s.erworben
        && !s.lernbeleg.as_ref().is_some_and(|b| {
            b.anerkannt
                && !b.reisebeleg
                && !b.laengere_unterbrechungen
                && b.monate >= monate
                && !b.begruendung.trim().is_empty()
        })
    {
        return Some("Der erforderliche Lernbeleg mit Dauer und begründeter Anerkennung fehlt oder ist unvollständig.");
    }
    None
}

// Die Lernspalte beeinflusst die Kosten, aber nicht das Ziel einer gültigen Steigerung.
pub(super) fn zauberziel(z: &Zauberzustand) -> Option<i32> {
    let mut wert = z.startwert_aus_paketen.unwrap_or_default();
    for s in &z.steigerungen {
        match s.grund {
            Steigerungsgrund::Wertsteigerung
                if s.auf > wert
                    && s.von.is_none_or(|von| von == wert)
                    && steigerungskosten(s.auf, z.effektive_steigerungsspalte).is_some() =>
            {
                wert = s.auf
            }
            Steigerungsgrund::Aktivierung | Steigerungsgrund::Negativausgleich
                if wert <= 0 && s.auf == 0 =>
            {
                wert = 0
            }
            _ => return None,
        }
    }
    Some(wert)
}

// Ältere Aktivierungsbelege außerhalb der neuen Ausbildungsregeln behalten
// ihre bisherige Wert- und Maximumprüfung.
pub(super) fn mit_ausbildung(h: &Heldenentwurf, p: &Regelpaket) -> bool {
    p.manifest.schema_version.wert() >= 35
        && h.sonderfertigkeiten.iter().any(|s| regel(s, p).is_some())
}

pub(super) fn vorbereiten(h: &mut Heldenentwurf, p: &Regelpaket) {
    if !mit_ausbildung(h, p) {
        return;
    }
    for (_, z) in h.zauber.iter_mut().flatten().filter(|(_, z)| z.aktiviert) {
        z.endwert = zauberziel(z)
            .or(z.startwert_aus_paketen)
            .unwrap_or_default();
    }
    // Kein gespeicherter Einsatzstatus darf seine eigenen Voraussetzungen erfüllen.
    for s in &mut h.sonderfertigkeiten {
        s.einsetzbar = false;
    }
}

pub(super) fn einsatz(h: &mut Heldenentwurf, p: &Regelpaket) {
    // Die erste Auswertung läuft ohne Aura. So kann keine Kenntnis des
    // Gegenelements den Erwerb ihrer eigenen Voraussetzung begründen.
    let pruefe =
        |h: &Heldenentwurf, i| sonderfertigkeiten::ist_einsetzbar(i, h, p, &mut Default::default());
    let belegpflicht = |s: &Sonderfertigkeitszustand| {
        s.erworben && regel(s, p).is_some_and(|r| r.art.lernmonate().is_some())
    };
    let mut mit_beleg = false;
    for i in 0..h.sonderfertigkeiten.len() {
        if belegpflicht(&h.sonderfertigkeiten[i]) {
            mit_beleg = true;
            continue;
        }
        h.sonderfertigkeiten[i].einsetzbar = pruefe(h, i);
    }
    if !mit_beleg {
        return;
    }
    // Jetzt stehen die unabhängigen Kenntnisse und die erste Repräsentation fest.
    for i in 0..h.sonderfertigkeiten.len() {
        if belegpflicht(&h.sonderfertigkeiten[i]) {
            h.sonderfertigkeiten[i].einsetzbar = pruefe(h, i);
        }
    }
    // Nur mit einer belegten Aura kann eine weitere Kenntnis aktiv werden.
    if aktiv(h, p, ElementarharmonisierteAura).next().is_some() {
        for i in 0..h.sonderfertigkeiten.len() {
            if !h.sonderfertigkeiten[i].einsetzbar && h.sonderfertigkeiten[i].erworben {
                h.sonderfertigkeiten[i].einsetzbar = pruefe(h, i);
            }
        }
    }
}

pub(super) fn runenkenntnis(p: &Regelpaket) -> Option<&KatalogId> {
    if p.manifest.schema_version.wert() < 35
        || !p.kataloge.sonderfertigkeit.values().any(|sf| {
            sf.magische_ausbildung
                .as_ref()
                .is_some_and(|r| r.art == Runenkunde)
        })
    {
        return None;
    }
    p.kataloge
        .fertigkeit
        .get_key_value(&KatalogId::neu("ritualkenntnis-runenzauberei").unwrap())
        .map(|(id, _)| id)
}

fn ziele<'a>(h: &Heldenentwurf, p: &'a Regelpaket) -> BTreeSet<&'a KatalogId> {
    // Die elfische oder druidische Erstrepräsentation anderer Traditionen
    // bleibt außerhalb dieses Ausbildungspfads.
    if h.zauber.is_none()
        || !h.sonderfertigkeiten.iter().any(|s| {
            s.erworben
                && heldenreferenz_id(&s.katalog)
                    .is_some_and(|id| id.as_str() == "repraesentation-gildenmagisch")
        })
    {
        return BTreeSet::new();
    }
    p.kataloge
        .sonderfertigkeit
        .values()
        .filter_map(|d| {
            regeldatenreferenz_id(d.magische_ausbildung.as_ref()?.repraesentation.as_ref()?)
        })
        .collect()
}

impl Auswertung {
    // Für die beiden zusätzlichen Repräsentationen sind freie Formeln erst
    // nach einer gültigen Aktivierung als Nachweis verwendbar. Hauszauber
    // und Komplexität sind abgeleitete Felder, keine Benutzereingaben.
    pub(super) fn pruefe_fremdformeln(&mut self, p: &Regelpaket) {
        if p.manifest.schema_version.wert() < 35 {
            return;
        }
        let fremde = ziele(&self.held, p);
        if fremde.is_empty() {
            return;
        }
        let mut fehler = vec![];
        for (id, z) in self.held.zauber.iter_mut().flatten() {
            if z.startwert_aus_paketen.unwrap_or_default() > 0 {
                continue;
            }
            let Some(rep) = heldenreferenz_id(&z.repraesentation).filter(|r| fremde.contains(r))
            else {
                continue;
            };
            z.hauszauber = false;
            let komplexitaet = p
                .kataloge
                .zauber
                .get(id)
                .filter(|spruch| {
                    spruch
                        .repraesentationen
                        .iter()
                        .any(|r| regeldatenreferenz_id(r) == Some(rep))
                })
                .and_then(|spruch| spruch.komplexitaet);
            let korrekt = matches!(&z.katalog,Katalogreferenz::Aufgeloest{
                katalogart:Katalogart::Zauber,id:spruch,katalogversion,..
            } if spruch==id && p.referenzindex.zauber.get(id).is_some_and(|i|&i.katalogversion==katalogversion))
                && matches!(&z.repraesentation, Katalogreferenz::Aufgeloest{
                katalogart:Katalogart::Repraesentation,katalogversion,..
            } if p.referenzindex.repraesentation.get(rep).is_some_and(|i|&i.katalogversion==katalogversion));
            let aktiviert = z.steigerungen.split_first().is_some_and(|(erste, rest)| {
                erste.grund == Steigerungsgrund::Aktivierung
                    && erste.auf == 0
                    && rest
                        .iter()
                        .all(|s| s.grund == Steigerungsgrund::Wertsteigerung)
            });
            if let Some(k) = komplexitaet.filter(|_| korrekt && aktiviert) {
                z.komplexitaet = k;
            } else if z.aktiviert || !z.steigerungen.is_empty() {
                z.aktiviert = false;
                fehler.push(id.clone());
            }
        }
        for id in fehler {
            self.fehler(TALENT_REGEL,"FREMDZAUBER_NICHT_BELEGT",&format!("/zauber/{}",id.as_str()),
                "Die freie Formel braucht eine passende Repräsentation im Katalog und genau eine Aktivierung vor den Steigerungen.");
        }
    }

    fn werte_runenkunde_aus(&mut self, p: &Regelpaket) {
        let Some(id) = runenkenntnis(p) else {
            return;
        };
        let bisher = self.held.talente.as_ref().and_then(|t| t.get(id));
        if bisher.is_some_and(|t| t.startwert_aus_paketen.unwrap_or_default() > 0) {
            return;
        }
        if aktiv(&self.held, p, Runenkunde).next().is_none() {
            if let Some(t) = self.held.talente.as_mut().and_then(|t| t.get_mut(id)) {
                t.aktiviert = false;
                if !t.steigerungen.is_empty() {
                    self.fehler(
                        SF_REGEL,
                        "RUNENKUNDE_FEHLT",
                        "/talente/ritualkenntnis-runenzauberei",
                        "Für die Steigerung der Runenzauberei fehlt eine einsetzbare Runenkunde.",
                    );
                }
            }
            return;
        }
        self.fuege_fertigkeitswert_hinzu(id, 3, false, p);
        let ged = gedaechtnis::aktiv(&self.held, p) && gedaechtnis::beguenstigt(p, id);
        if let Some(t) = self.held.talente.as_mut().and_then(|t| t.get_mut(id)) {
            t.aktiviert = true;
            berechne_steigerungen(
                id,
                t,
                Lernregeln {
                    maximum: None,
                    verlauf: None,
                    sprachwert_pruefen: false,
                    gedaechtnis: ged.into(),
                },
                &mut self.ap_buchungen,
                &quelle_fuer(AP_REGEL),
                &mut self.buchungsordinal,
                &mut self.held.pruefergebnisse,
            );
        }
    }

    pub(super) fn wende_magische_ausbildung_an(&mut self, p: &Regelpaket) {
        if p.manifest.schema_version.wert() < 35 {
            return;
        }
        self.werte_runenkunde_aus(p);
        if aktiv(&self.held, p, GefaessDerSterne).next().is_some() {
            self.werte_abgeleitete_werte_aus(true);
            self.werte_magierbasis_aus(p);
        }
        let fremde = ziele(&self.held, p);
        if fremde.is_empty() {
            return;
        }
        let eigene = repraesentationen(&self.held, p)
            .into_iter()
            .map(str::to_owned)
            .collect::<BTreeSet<_>>();
        for (_, z) in self.held.zauber.iter_mut().flatten() {
            if let Some(id) = heldenreferenz_id(&z.repraesentation).filter(|id| fremde.contains(id))
            {
                if p.manifest.schema_version.wert() >= 36
                    || z.startwert_aus_paketen.unwrap_or_default() <= 0
                {
                    z.eigene_repraesentation = eigene.contains(id.as_str());
                }
            }
        }
    }
}
