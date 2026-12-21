//! Talentkampfwerte vor Waffenmodifikatoren und effektiver Behinderung.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn kampfmodus(definition: &Fertigkeitseintrag) -> Option<Kampfmodus> {
    match definition {
        Fertigkeitseintrag::Talent {
            gruppe: Talentgruppe::Kampf,
            probe: Talentprobe::Kampftechnik { kampfart },
            ..
        } => Some(match kampfart {
            Kampftalentart::BewaffneterNahkampf | Kampftalentart::WaffenloserKampf => {
                Kampfmodus::Nahkampf
            }
            Kampftalentart::Fernkampf => Kampfmodus::Fernkampf,
            Kampftalentart::ReineAttacketechnik => Kampfmodus::ReineAttacke,
        }),
        _ => None,
    }
}

fn aktiver_talentwert(
    held: &Heldenentwurf,
    id: &KatalogId,
    definition: &Fertigkeitseintrag,
) -> Option<i32> {
    let zustand = held.talente.as_ref().and_then(|talente| talente.get(id))
        .or_else(|| held.weitere_fertigkeiten.iter().find(|t| {
            matches!(&t.katalog, Katalogreferenz::Aufgeloest { katalogart: Katalogart::Fertigkeit, id: talent_id, .. } if talent_id == id)
        }));
    match zustand {
        Some(talent) if talent.endwert < 0 && !definition.basis_talent() => None,
        Some(talent) if talent.aktiviert || definition.basis_talent() => Some(talent.endwert),
        None if definition.basis_talent() => Some(0),
        _ => None,
    }
}

fn basiswerte(held: &Heldenentwurf) -> Option<(i32, i32, i32)> {
    held.abgeleitete_werte.as_ref().map(|a| {
        (
            a.at_basis.endwert.wert().round() as i32,
            a.pa_basis.endwert.wert().round() as i32,
            a.fk_basis.endwert.wert().round() as i32,
        )
    })
}

/// Alle aktiven Kampftalente einschließlich eindeutig aktiver Basistalente auf
/// TaW 0. Modus, Talentwert und Referenz sind kanonisch. Nur bereits eingegebene
/// Anteile werden erhalten; positive Nahkampf-TaW erhalten keine Vorauswahl.
pub fn kampfangebote(held: &Heldenentwurf, paket: &Regelpaket) -> Vec<Kampfwert> {
    let stilboni = waffenlose_stilboni(held, paket);
    paket.kataloge.fertigkeit.iter().filter_map(|(id, definition)| {
        let modus = kampfmodus(definition)?;
        let talentwert = aktiver_talentwert(held, id, definition)?;
        let talent = heldenreferenz_aus_index(paket, Katalogart::Fertigkeit, id)?;
        let bisher = held.kampfwerte.iter().flatten().find(|k| {
            matches!(&k.talent, Katalogreferenz::Aufgeloest { katalogart: Katalogart::Fertigkeit, id: vorher, .. } if vorher == id)
        });
        let (mut at_anteil, mut pa_anteil) = if modus == Kampfmodus::Nahkampf {
            bisher.map_or((None, None), |k| (k.at_anteil, k.pa_anteil))
        } else { (None, None) };
        if modus == Kampfmodus::Nahkampf && talentwert == 0 && at_anteil.is_none() && pa_anteil.is_none() {
            at_anteil = Some(0);
            pa_anteil = Some(0);
        }
        let mut zeile = Kampfwert { talent, modus, talentwert, at_anteil, pa_anteil, attacke: None, parade: None, fernkampf: None };
        berechne_zeile(&mut zeile, basiswerte(held), stilboni.get(id).copied().unwrap_or_default());
        Some(zeile)
    }).collect()
}

type Kampfdiagnose = (&'static str, &'static str);

fn berechne_zeile(
    zeile: &mut Kampfwert,
    basis: Option<(i32, i32, i32)>,
    stilbonus: (i32, i32),
) -> Vec<Kampfdiagnose> {
    zeile.attacke = None;
    zeile.parade = None;
    zeile.fernkampf = None;
    let mut fehler = Vec::new();
    let (at, pa) = match zeile.modus {
        Kampfmodus::Nahkampf if zeile.talentwert < 0 => {
            fehler.push(("NEGATIVER_NAHKAMPF_TALENTWERT_UNGEKLAERT", "Für negative Nahkampf-Talentwerte ist keine belastbare AT/PA-Verteilungsregel hinterlegt. Die Anteile bleiben zur Klärung erhalten."));
            return fehler;
        }
        Kampfmodus::Nahkampf => {
            let (Some(at), Some(pa)) = (zeile.at_anteil, zeile.pa_anteil) else {
                fehler.push(("AT_PA_VERTEILUNG_FEHLT", "Für dieses Nahkampftalent müssen AT- und PA-Anteil ausdrücklich festgelegt werden."));
                return fehler;
            };
            if at < 0 || pa < 0 {
                fehler.push(("AT_PA_ANTEIL_NEGATIV", "Zuteilbare Talentpunkte dürfen nicht durch negative AT- oder PA-Anteile vermehrt werden."));
            }
            if i64::from(at) + i64::from(pa) != i64::from(zeile.talentwert) {
                fehler.push((
                    "AT_PA_SUMME_FALSCH",
                    "AT- und PA-Anteil ergeben nicht den Talentwert.",
                ));
            }
            if (i64::from(at) - i64::from(pa)).abs() > 5 {
                fehler.push((
                    "AT_PA_DIFFERENZ_UEBER_5",
                    "AT- und PA-Anteil unterscheiden sich um mehr als fünf Punkte.",
                ));
            }
            (at, pa)
        }
        _ => (0, 0),
    };
    if !fehler.is_empty() {
        return fehler;
    }
    let Some((at_basis, pa_basis, fk_basis)) = basis else {
        return fehler;
    };
    let addiere = |basis, anteil, bonus| {
        i32::try_from(i64::from(basis) + i64::from(anteil) + i64::from(bonus)).ok()
    };
    match zeile.modus {
        Kampfmodus::Nahkampf => {
            zeile.attacke = addiere(at_basis, at, stilbonus.0);
            zeile.parade = addiere(pa_basis, pa, stilbonus.1);
            if zeile.attacke.is_none() || zeile.parade.is_none() {
                fehler.push((
                    "KAMPFWERT_AUSSERHALB_BEREICH",
                    "Der berechnete Kampfwert liegt außerhalb des unterstützten Zahlenbereichs.",
                ));
            }
        }
        Kampfmodus::Fernkampf => {
            zeile.fernkampf = addiere(fk_basis, zeile.talentwert, 0);
            if zeile.fernkampf.is_none() {
                fehler.push((
                    "KAMPFWERT_AUSSERHALB_BEREICH",
                    "Der berechnete Kampfwert liegt außerhalb des unterstützten Zahlenbereichs.",
                ));
            }
        }
        Kampfmodus::ReineAttacke => {
            zeile.attacke = addiere(at_basis, zeile.talentwert, 0);
            if zeile.attacke.is_none() {
                fehler.push((
                    "KAMPFWERT_AUSSERHALB_BEREICH",
                    "Der berechnete Kampfwert liegt außerhalb des unterstützten Zahlenbereichs.",
                ));
            }
        }
    }
    if !fehler.is_empty() {
        zeile.attacke = None;
        zeile.parade = None;
        zeile.fernkampf = None;
    }
    fehler
}

impl Auswertung {
    pub(super) fn werte_kampf_aus(&mut self, paket: &Regelpaket) {
        let Some(mut eingaben) = self.held.kampfwerte.take() else {
            return;
        };
        // Basistalente sind schon mit TaW 0 aktiv. Fehlende Zustände ergänzen,
        // ohne vorhandene Steigerungen oder berechnete Endwerte zurückzusetzen.
        for (id, definition) in &paket.kataloge.fertigkeit {
            if kampfmodus(definition).is_some()
                && definition.basis_talent()
                && self
                    .held
                    .talente
                    .as_ref()
                    .is_none_or(|t| !t.contains_key(id))
                && !self
                    .held
                    .weitere_fertigkeiten
                    .iter()
                    .any(|t| heldenreferenz_id(&t.katalog) == Some(id))
            {
                self.fuege_fertigkeitswert_hinzu(id, 0, false, paket);
            }
        }
        self.held.kampfwerte = Some(eingaben.clone());
        let angebote = kampfangebote(&self.held, paket)
            .into_iter()
            .map(|k| (heldenreferenz_id(&k.talent).unwrap().clone(), k))
            .collect::<BTreeMap<_, _>>();
        let mut gesehen = BTreeSet::new();
        let mut doppelte = BTreeSet::new();
        for k in &eingaben {
            if let Katalogreferenz::Aufgeloest {
                katalogart: Katalogart::Fertigkeit,
                id,
                ..
            } = &k.talent
            {
                if !gesehen.insert(id.clone()) {
                    doppelte.insert(id.clone());
                }
            }
        }
        for (id, angebot) in &angebote {
            if !gesehen.contains(id) {
                eingaben.push(angebot.clone());
            }
        }
        let mut diagnosen = Vec::new();
        let basis = basiswerte(&self.held);
        let stilboni = waffenlose_stilboni(&self.held, paket);
        for (ordinal, k) in eingaben.iter_mut().enumerate() {
            let angebot = match &k.talent {
                Katalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Fertigkeit,
                    id,
                    ..
                } => angebote.get(id),
                _ => None,
            };
            let Some(angebot) = angebot else {
                k.attacke = None;
                k.parade = None;
                k.fernkampf = None;
                diagnosen.push((
                    ordinal,
                    "KAMPFTALENT_UNGUELTIG",
                    "Der Kampfwert gehört nicht zu einer gültigen aktiven Kampftechnik.",
                ));
                continue;
            };
            let id = heldenreferenz_id(&angebot.talent).unwrap();
            let anteile_unzulaessig = angebot.modus != Kampfmodus::Nahkampf
                && (k.at_anteil.is_some() || k.pa_anteil.is_some());
            k.talent = angebot.talent.clone();
            k.modus = angebot.modus;
            k.talentwert = angebot.talentwert;
            if angebot.modus == Kampfmodus::Nahkampf
                && angebot.talentwert == 0
                && k.at_anteil.is_none()
                && k.pa_anteil.is_none()
            {
                k.at_anteil = Some(0);
                k.pa_anteil = Some(0);
            }
            let mut fehler =
                berechne_zeile(k, basis, stilboni.get(id).copied().unwrap_or_default());
            if anteile_unzulaessig {
                fehler.push(("KAMPFANTEILE_NICHT_ANWENDBAR", "Fernkampf- und reine Attacketechniken besitzen keine verteilbaren AT/PA-Anteile."));
            }
            if doppelte.contains(id) {
                fehler.push((
                    "KAMPFWERT_DOPPELT",
                    "Für dieselbe Kampftechnik wurden mehrere Verteilungen angegeben.",
                ));
            }
            if !fehler.is_empty() {
                k.attacke = None;
                k.parade = None;
                k.fernkampf = None;
            }
            diagnosen.extend(
                fehler
                    .into_iter()
                    .map(|(code, meldung)| (ordinal, code, meldung)),
            );
        }
        self.held.kampfwerte = Some(eingaben);
        for (ordinal, code, meldung) in diagnosen {
            self.fehler(
                KAMPF_REGEL,
                code,
                &format!("/kampfwerte/{ordinal}"),
                meldung,
            );
        }
    }
}
