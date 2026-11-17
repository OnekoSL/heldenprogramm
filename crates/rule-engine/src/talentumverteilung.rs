use super::*;
use std::collections::BTreeSet;

struct Block<'a> {
    ursprung: &'a Katalogreferenz,
    definition: &'a Talentumverteilung,
    aktiv: BTreeSet<(Katalogart, KatalogId)>,
}

fn schluessel(r: &Katalogreferenz) -> Option<(Katalogart, KatalogId)> {
    match r {
        Katalogreferenz::Aufgeloest { katalogart, id, .. } => Some((*katalogart, id.clone())),
        _ => None,
    }
}

fn bloecke<'a>(held: &'a Heldenentwurf, paket: &'a Regelpaket) -> Vec<Block<'a>> {
    let Some(a) = &held.auswahlen else {
        return vec![];
    };
    let Some(ursprung) = &a.profession else {
        return vec![];
    };
    let Some((Katalogart::Profession, id)) = schluessel(ursprung) else {
        return vec![];
    };
    let Some(p) = paket.kataloge.profession.get(&id) else {
        return vec![];
    };
    let gewaehlt = a
        .professionsvarianten
        .iter()
        .filter_map(schluessel)
        .chain(std::iter::once((Katalogart::Profession, id.clone())))
        .collect::<BTreeSet<_>>();
    let aktiv = gewaehlt
        .iter()
        .filter(|(art, v)| {
            professionspaketpfad(paket, *art, v).is_some_and(|pfad| {
                pfad.first() == Some(&(Katalogart::Profession, id.clone()))
                    && pfad.iter().all(|s| gewaehlt.contains(s))
            })
        })
        .cloned()
        .collect::<BTreeSet<_>>();
    p.operationen
        .iter()
        .filter_map(|o| match o {
            Paketoperation::TalentwahlUmverteilung { definition } => Some(Block {
                ursprung,
                definition,
                aktiv: aktiv.clone(),
            }),
            _ => None,
        })
        .collect()
}

fn wahlen<'a>(held: &'a Heldenentwurf, b: &Block<'_>, id: &KatalogId) -> Vec<&'a Paketwahl> {
    held.auswahlen
        .iter()
        .flat_map(|a| &a.paketwahlen)
        .filter(|w| schluessel(&w.ursprung) == schluessel(b.ursprung) && &w.wahlgruppen_id == id)
        .collect()
}

fn hauptziele(held: &Heldenentwurf, b: &Block<'_>) -> BTreeSet<KatalogId> {
    b.definition
        .stufen
        .iter()
        .flat_map(|s| wahlen(held, b, &s.id))
        .flat_map(|w| &w.gewaehlt)
        .filter_map(schluessel)
        .filter(|(art, id)| *art == Katalogart::Fertigkeit && b.definition.talente.contains(id))
        .map(|(_, id)| id)
        .collect()
}

fn quellboni(b: &Block<'_>) -> BTreeMap<KatalogId, i32> {
    let mut boni = BTreeMap::new();
    for q in &b.definition.quellboni {
        if let RegeldatenKatalogreferenz::Aufgeloest { katalogart, id } = &q.ursprung {
            if b.aktiv.contains(&(*katalogart, id.clone())) {
                *boni.entry(q.talent.clone()).or_default() += i32::from(q.bonus);
            }
        }
    }
    boni
}

fn verschiebe_id(d: &Talentumverteilung, talent: &KatalogId) -> KatalogId {
    KatalogId::neu(format!(
        "{}-umverteilung-{}",
        d.id.as_str(),
        talent.as_str()
    ))
    .expect("IDs wurden durch die Regeldatenprüfung geprüft")
}

fn gruppe(
    id: KatalogId,
    anzahl: u16,
    bonus: i16,
    optionen: impl Iterator<Item = KatalogId>,
) -> Wahlgruppe {
    Wahlgruppe {
        id,
        minimum: anzahl,
        maximum: anzahl,
        verschieden: true,
        ausschluss_wahlgruppen: BTreeSet::new(),
        ausgeschlossene_optionen: BTreeSet::new(),
        optionen: optionen
            .map(|id| RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Fertigkeit,
                id,
            })
            .collect(),
        wert_je_wahl: Wertausdruck::Ganzzahl {
            wert: i32::from(bonus),
        },
        punktebudget: None,
        maximum_pro_option: None,
        ziel_muss_aktiv_sein: false,
    }
}

pub(super) fn angebote(held: &Heldenentwurf, paket: &Regelpaket) -> Vec<Paketwahlangebot> {
    let mut ergebnis = Vec::new();
    for b in bloecke(held, paket) {
        let d = b.definition;
        if !talentumverteilung_gueltig(paket, heldenreferenz_id(b.ursprung).expect("aufgelöst"), d)
        {
            continue;
        }
        for s in &d.stufen {
            let mut g = gruppe(s.id.clone(), s.anzahl, s.bonus, d.talente.iter().cloned());
            g.ausschluss_wahlgruppen = d
                .stufen
                .iter()
                .filter(|a| a.id != s.id)
                .map(|a| a.id.clone())
                .collect();
            ergebnis.push(Paketwahlangebot {
                ursprung: b.ursprung.clone(),
                gruppe: g,
                titel: Some(format!(
                    "{}: {} {} +{}",
                    d.beschreibung,
                    s.anzahl,
                    if s.anzahl == 1 {
                        "Talent"
                    } else {
                        "Talente jeweils"
                    },
                    s.bonus
                )),
            });
        }
        let ziele = hauptziele(held, &b);
        for (talent, bonus) in quellboni(&b).into_iter().filter(|(t, _)| ziele.contains(t)) {
            let name = paket
                .referenzindex
                .fertigkeit
                .get(&talent)
                .map_or(talent.as_str(), |i| i.anzeig_name.as_str());
            ergebnis.push(Paketwahlangebot {
                ursprung: b.ursprung.clone(),
                gruppe: gruppe(
                    verschiebe_id(d, &talent),
                    1,
                    0,
                    d.talente.iter().filter(|t| *t != &talent).cloned(),
                ),
                titel: Some(format!(
                    "{}: vorhandene +{bonus} aus {name} auf ein anderes Talent verschieben",
                    d.beschreibung
                )),
            });
        }
    }
    ergebnis
}

fn ausgewaehlt(
    held: &Heldenentwurf,
    b: &Block<'_>,
    id: &KatalogId,
    anzahl: usize,
) -> Result<Vec<KatalogId>, &'static str> {
    let w = wahlen(held, b, id);
    if w.is_empty() {
        return Err("TALENTWAHL_UNVOLLSTAENDIG");
    }
    if w.len() != 1 || w[0].punkteverteilung.is_some() || w[0].gewaehlt.len() != anzahl {
        return Err("TALENTWAHL_UNGUELTIG");
    }
    w[0].gewaehlt
        .iter()
        .map(|r| match schluessel(r) {
            Some((Katalogart::Fertigkeit, id)) if b.definition.talente.contains(&id) => Ok(id),
            _ => Err("TALENTWAHL_UNGUELTIG"),
        })
        .collect()
}

fn differenz(
    held: &Heldenentwurf,
    b: &Block<'_>,
) -> Result<BTreeMap<KatalogId, i32>, &'static str> {
    let d = b.definition;
    let mut ziele = BTreeSet::new();
    let mut erlaubt = BTreeSet::new();
    let mut delta = BTreeMap::new();
    for s in &d.stufen {
        erlaubt.insert(s.id.clone());
        for id in ausgewaehlt(held, b, &s.id, usize::from(s.anzahl))? {
            if !ziele.insert(id.clone()) {
                return Err("TALENTWAHL_DOPPELT");
            }
            *delta.entry(id).or_default() += i32::from(s.bonus);
        }
    }
    // Ein unveränderlicher Snapshot der Professionsboni: keine Kaskaden, keine
    // fremden Kultur-/Rassenboni und keine eigenen Steigerungen verschieben.
    for (quelle, bonus) in quellboni(b).into_iter().filter(|(t, _)| ziele.contains(t)) {
        let id = verschiebe_id(d, &quelle);
        erlaubt.insert(id.clone());
        let ziel = ausgewaehlt(held, b, &id, 1)?.remove(0);
        if ziel == quelle {
            return Err("TALENTUMVERTEILUNG_SELBSTZIEL");
        }
        *delta.entry(quelle).or_default() -= bonus;
        *delta.entry(ziel).or_default() += bonus;
    }
    let prefix = format!("{}-", d.id.as_str());
    if held.auswahlen.iter().flat_map(|a| &a.paketwahlen).any(|w| {
        schluessel(&w.ursprung) == schluessel(b.ursprung)
            && w.wahlgruppen_id.as_str().starts_with(&prefix)
            && !erlaubt.contains(&w.wahlgruppen_id)
            && (!w.gewaehlt.is_empty() || w.punkteverteilung.is_some())
    }) {
        return Err("TALENTWAHL_VERALTET");
    }
    Ok(delta)
}

impl Auswertung {
    pub(super) fn werte_talentumverteilungen_aus(&mut self, paket: &Regelpaket) {
        let eingabe = self.held.clone();
        for b in bloecke(&eingabe, paket) {
            let d = b.definition;
            if !talentumverteilung_gueltig(
                paket,
                heldenreferenz_id(b.ursprung).expect("aufgelöst"),
                d,
            ) {
                self.fehler(PROFESSION_REGEL, "TALENTUMVERTEILUNG_QUELLE_UNGUELTIG", "/auswahlen/paketwahlen", "Die Talentumverteilung ist für diese Quellversion oder diese Professionsboni nicht freigegeben.");
                continue;
            }
            match differenz(&eingabe, &b) {
                Ok(delta) => for (id, wert) in delta { self.fuege_fertigkeitswert_hinzu(&id, wert, false, paket); },
                Err(code) => self.fehler(PROFESSION_REGEL, code, "/auswahlen/paketwahlen", &format!("{}: Wähle die geforderten verschiedenen Talente und verteile jeden betroffenen Professionsbonus vollständig auf ein anderes Listentalent. Erst die vollständige gültige Wahl wird wirksam.", d.beschreibung)),
            }
        }
    }
}
