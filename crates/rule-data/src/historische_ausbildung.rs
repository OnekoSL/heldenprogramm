//! Konsistenz des Zeitfensters und der referenzierten Lehre.
use super::*;

fn ziele<T>(
    liste: &[RegeldatenKatalogreferenz],
    art: Katalogart,
    katalog: &BTreeMap<KatalogId, T>,
) -> bool {
    let mut einmal = BTreeSet::new();
    liste.iter().all(|r| {
        matches!(r,RegeldatenKatalogreferenz::Aufgeloest { katalogart, id }
        if *katalogart==art && katalog.contains_key(id) && einmal.insert(id))
    })
}

fn akademielehre_gueltig(
    l: &Akademielehre,
    m: &ProfessionsMagiepaket,
    e: &Professionseintrag,
    p: &Regelpaket,
) -> bool {
    let RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Merkmal,
        id,
    } = &l.vorteil
    else {
        return false;
    };
    let Some(Wertvergabe {
        referenz:
            RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Fertigkeit,
                id: rk,
            },
        wert: Wertausdruck::Ganzzahl { wert: 1..=20 },
    }) = &m.ritualkenntnis
    else {
        return false;
    };
    let [gruppe] = e.variantenwahlgruppen.as_slice() else {
        return false;
    };
    let k = &p.kataloge;
    e.paketrolle==Paketrolle::BasisMitPflichtprofil && gruppe.minimum==1&&gruppe.maximum==1
 && k.merkmal.get(id).is_some_and(|v|v.art==Merkmalsart::Vorteil&&v.auspraegung==Merkmalsdefinitionauspraegung::Binaer&&v.wirkungen.iter().any(|w|matches!(w,Merkmalswirkung::Paketgebunden)))
 && matches!(k.fertigkeit.get(rk),Some(Fertigkeitseintrag::Ritualkenntnis{..}))
 && !l.lerngruppen.is_empty() && l.lerngruppen.iter().collect::<BTreeSet<_>>().len()==l.lerngruppen.len()
 && l.bis_taw>0&&l.bis_taw<=l.mit_veteran_bis_taw&&l.mit_veteran_bis_taw<=20&&l.asp_bei_zukauf>0
 && ziele(&l.privatunterricht,Katalogart::Professionsvariante,&k.professionsvariante)
 && l.privatunterricht.iter().all(|r|matches!(r,RegeldatenKatalogreferenz::Aufgeloest{id,..} if gruppe.optionen.contains(id)))
 && gruppe.optionen.iter().all(|schule|{
 let Some(a)=k.professionsvariante.get(schule)else{return false};
 let privat=l.privatunterricht.iter().any(|r|matches!(r,RegeldatenKatalogreferenz::Aufgeloest{id,..}if id==schule));
 matches!(&a.basisreferenz,Some(RegeldatenKatalogreferenz::Aufgeloest{katalogart:Katalogart::Profession,id})if id==&e.id)
 && a.operationen.iter().filter(|o|matches!(o,Paketoperation::ReferenzHinzufuegen{ziel:Sammlungsziel::Vorteile,referenz} if referenz==&l.vorteil)).count()==usize::from(!privat)
 })
}

impl Wandelschulordnung {
    /// Leerzeichen und Bindestriche ändern bei der Eingabe die Tierart nicht.
    pub fn artenschluessel(art: &str) -> String {
        art.chars()
            .filter(|c| !c.is_whitespace() && *c != '-')
            .flat_map(char::to_lowercase)
            .collect()
    }
    pub fn tierart_verboten(&self, art: &str) -> bool {
        let name = Self::artenschluessel(art);
        self.verbotene_tierarten
            .iter()
            .any(|a| Self::artenschluessel(a) == name)
    }
}

fn wandelschulordnung_gueltig(
    o: &Wandelschulordnung,
    w: &Wandelschule,
    r: &HistorischeAusbildung,
    e: &Professionseintrag,
    p: &Regelpaket,
) -> bool {
    let Some(basis) = grundprofession(e, p) else {
        return false;
    };
    let mut arten = BTreeSet::new();
    !o.gegenueber.trim().is_empty()
        && !o.unterricht_hinweis.trim().is_empty()
        && !w.leiterzauber.is_empty()
        && matches!((r.ab_bf,r.schliessung_bf),(Some(ab), Some(ende)) if (ab..=ende).contains(&o.unterricht_fruehestens_bf))
        && r.lehrangebot
            .as_ref()
            .is_some_and(|l| l.gilde_ab_bf.is_none())
        && schulnachteil(&o.verpflichtungen, e, p)
        && w.nachteile.iter().all(|n| n.merkmal != o.verpflichtungen)
        && !o.verbotene_tierarten.is_empty()
        && w.tierarten.iter().chain(&o.verbotene_tierarten).all(|a| {
            let name = Wandelschulordnung::artenschluessel(a);
            (2..=48).contains(&a.trim().chars().count())
                && !name.is_empty()
                && name.chars().all(char::is_alphabetic)
                && arten.insert(name)
        })
        && kleidung_gueltig(
            basis,
            &[o.reisekleidung.clone(), o.kulturkleidung.clone()],
            p,
        )
}

fn wandelschule_gueltig(
    w: &Wandelschule,
    r: &HistorischeAusbildung,
    l: &Lehrangebot,
    e: &Professionseintrag,
    p: &Regelpaket,
) -> bool {
    let k = &p.kataloge;
    let Some(m) = &e.magiepaket else { return false };
    let sprueche = std::iter::once(&w.grundzauber)
        .chain(&w.formen)
        .chain(&w.ausnahmen)
        .chain(&w.ausgeschlossen)
        .chain(&w.besondere_lehre)
        .chain(&w.leiterzauber)
        .cloned()
        .collect::<Vec<_>>();
    let arten = w
        .tierarten
        .iter()
        .map(|s| s.trim().to_lowercase())
        .collect::<BTreeSet<_>>();
    if w.ordnung
        .as_ref()
        .is_some_and(|o| !wandelschulordnung_gueltig(o, w, r, e, p))
        || arten.len() < w.formen.len()
        || arten.len() != w.tierarten.len()
        || arten.contains("")
        || w.mu_minimum == 0
        || w.in_minimum == 0
        || w.verbotene_merkmale
            .iter()
            .any(|m| w.erschwerte_merkmale.contains(m))
        || !ziele(&sprueche, Katalogart::Zauber, &k.zauber)
        || !ziele(
            std::slice::from_ref(&w.leiterrepraesentation),
            Katalogart::Repraesentation,
            &k.repraesentation,
        )
        || w.leiterrepraesentation == l.repraesentation
        || l.ausgeschlossen.contains(&w.leiterrepraesentation)
        || w.nachteile[0].merkmal == w.nachteile[1].merkmal
    {
        return false;
    }
    for n in &w.nachteile {
        let RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Merkmal,
            id,
        } = &n.merkmal
        else {
            return false;
        };
        if n.bezug.trim().is_empty()
            || !k.merkmal.get(id).is_some_and(|d| {
                punktmerkmal_gueltig(p, d)
                    && d.punktebereich
                        .as_ref()
                        .is_some_and(|b| (b.minimum..=b.maximum).contains(&i16::from(n.wert)))
            })
        {
            return false;
        }
    }
    let RegeldatenKatalogreferenz::Aufgeloest { id, .. } = &w.grundzauber else {
        return false;
    };
    let grund = &k.zauber[id];
    let enthaelt = |r: &RegeldatenKatalogreferenz, rep| matches!(r,RegeldatenKatalogreferenz::Aufgeloest{id,..} if k.zauber[id].repraesentationen.contains(rep));
    if !w
        .leiterzauber
        .iter()
        .all(|r| enthaelt(r, &w.leiterrepraesentation))
        || !w
            .besondere_lehre
            .iter()
            .chain(&w.ausnahmen)
            .all(|r| enthaelt(r, &l.repraesentation))
    {
        return false;
    }
    w.formen.iter().enumerate().all(|(i,r)|{
        let RegeldatenKatalogreferenz::Aufgeloest{id,..}=r else{return false};
        let z=&k.zauber[id];
        z.komplexitaet.is_some() && z.komplexitaet==grund.komplexitaet && z.merkmale==grund.merkmale &&
        z.eigenschaftsprobe.is_some() && z.eigenschaftsprobe==grund.eigenschaftsprobe &&
        z.repraesentationen==grund.repraesentationen && enthaelt(r,&l.repraesentation) &&
        p.referenzindex.zauber.get(id).and_then(|i|i.ursprungs_schema_version).is_some_and(|v|v.wert()>=38) &&
        m.zauber.iter().filter(|v|matches!(v,WertOderWahlgruppe::Wert{vergabe:g} if g.referenz==*r && matches!(g.wert,Wertausdruck::Ganzzahl{wert:1..=20}))).count()==1 &&
        m.hauszauber.iter().filter(|v|matches!(v,ReferenzOderWahlgruppe::Referenz{referenz} if referenz==r)).count()==usize::from(i==0)
    })
}

impl Schmerzschulordnung {
    // Titel und Satzzeichen sollen einen ausgeschlossenen Namen nicht verdecken.
    fn namenswoerter(name: &str) -> Vec<String> {
        name.split(|c: char| !c.is_alphabetic())
            .filter(|s| !s.is_empty())
            .map(str::to_lowercase)
            .collect()
    }

    pub fn ausgeschlossen(&self, lehrer: &str) -> bool {
        let woerter = Self::namenswoerter(lehrer);
        self.ausgeschlossene_lehrmeister.iter().any(|name| {
            let folge = Self::namenswoerter(name);
            !folge.is_empty() && woerter.windows(folge.len()).any(|w| w == folge)
        })
    }

    fn gueltig(&self, e: &Professionseintrag, p: &Regelpaket) -> bool {
        let mut namen = BTreeSet::new();
        !self.fluchthinweis.trim().is_empty()
            && !self.ausgeschlossene_lehrmeister.is_empty()
            && self.ausgeschlossene_lehrmeister.iter().all(|n| {
                let key = Self::namenswoerter(n);
                !key.is_empty() && namen.insert(key)
            })
            && grundprofession(e, p).is_some_and(|basis| {
                kleidung_gueltig(
                    basis,
                    &[self.reisekleidung.clone(), self.kulturkleidung.clone()],
                    p,
                )
            })
    }
}

fn schmerzschule_gueltig(
    s: &Schmerzschule,
    r: &HistorischeAusbildung,
    l: &Lehrangebot,
    e: &Professionseintrag,
    p: &Regelpaket,
) -> bool {
    let k = &p.kataloge;
    if r.wandelschule.is_some()
        || r.ab_bf.is_none_or(|ab| Some(ab) >= r.schliessung_bf)
        || s.gebiet.trim().is_empty()
        || s.eroeffnung.trim().is_empty()
        || !ziele(
            std::slice::from_ref(&s.kanon),
            Katalogart::Repraesentation,
            &k.repraesentation,
        )
        || s.kanon == l.repraesentation
        || l.ausgeschlossen.contains(&s.kanon)
        || l.gilde_ab_bf.is_some()
        || s.weitere_zauber.is_empty()
        || s.gildenpflicht.is_empty()
    {
        return false;
    }
    if !schulnachteil(&s.gesuchter_nachteil, e, p)
        || s.ordnung.as_ref().is_some_and(|o| !o.gueltig(e, p))
    {
        return false;
    }
    let sprueche = s
        .weitere_zauber
        .iter()
        .chain(&s.gildenpflicht)
        .cloned()
        .collect::<Vec<_>>();
    ziele(&sprueche,Katalogart::Zauber,&k.zauber) && sprueche.iter().all(|z|
        matches!(z,RegeldatenKatalogreferenz::Aufgeloest{id,..} if k.zauber[id].komplexitaet.is_some() && k.zauber[id].repraesentationen.contains(&l.repraesentation)))
}

// Ein vergünstigter Aufbaukreis setzt den genau einmal gelehrten
// Grundkreis voraus. Ritual und SF bezeichnen denselben Kauf.
fn kreisunterricht_gueltig(
    u: &Kreisunterricht,
    e: &Professionseintrag,
    p: &Regelpaket,
    einzelpreis: Option<i32>,
) -> bool {
    use RegeldatenKatalogreferenz::Aufgeloest;
    let (
        Aufgeloest {
            katalogart: Katalogart::Ritual,
            id: grund,
        },
        Aufgeloest {
            katalogart: Katalogart::Ritual,
            id: ritual,
        },
        Aufgeloest {
            katalogart: Katalogart::Sonderfertigkeit,
            id: sf,
        },
    ) = (&u.grundkreis, &u.ritual, &u.sonderfertigkeit)
    else {
        return false;
    };
    let k = &p.kataloge;
    let (Some(rp), Some(g), Some(r), Some(s)) = (
        e.ritualpaket.as_ref(),
        k.ritual.get(grund),
        k.ritual.get(ritual),
        k.sonderfertigkeit.get(sf),
    ) else {
        return false;
    };
    let fest = ReferenzOderWahlgruppe::Referenz {
        referenz: u.grundkreis.clone(),
    };
    let angebot = ReferenzOderWahlgruppe::Referenz {
        referenz: u.ritual.clone(),
    };
    let rabatte = e.operationen.iter().filter(|o| {
        matches!(o, Paketoperation::ReferenzHinzufuegen {
            ziel: Sammlungsziel::VerbilligteSonderfertigkeiten, referenz
        } if referenz == &u.sonderfertigkeit)
    });
    grund != ritual
        && g.art == Ritualart::Bannkreis
        && r.art == Ritualart::Bannkreis
        && matches!(r.erwerb.ap_kosten, Ritualregelwert::Speziell { .. })
        && match einzelpreis {
            None => rp.rituale.iter().filter(|v| **v == fest).count() == 1,
            Some(preis) => !rp.rituale.contains(&fest)
                && matches!(s.kosten.ap_berechnung, Wertausdruck::Ganzzahl {wert} if preis>wert)
                && rp.rituale.iter().filter(|v| matches!(v,ReferenzOderWahlgruppe::Wahl{gruppe} if gruppe.minimum==1 && gruppe.maximum==1 && gruppe.optionen.contains(&u.grundkreis) && !gruppe.optionen.contains(&u.ritual))).count()==1,
        }
        && !rp.rituale.contains(&angebot)
        && !rp.verbilligte_rituale.contains(&fest)
        && rp
            .verbilligte_rituale
            .iter()
            .filter(|v| **v == angebot)
            .count()
            == 1
        && rabatte.count() == 1
        && !s.bei_generierung_waehlbar
        && !s.voraussetzungen.is_empty()
        && s.magische_ausbildung
            .as_ref()
            .is_some_and(|a| a.art == MagischeAusbildungsart::Standard)
        && matches!(s.kosten.ap_berechnung, Wertausdruck::Ganzzahl { wert } if wert > 0)
        && p.referenzindex
            .sonderfertigkeit
            .get(sf)
            .and_then(|i| i.ursprungs_schema_version)
            .is_some_and(|v| v.wert() >= 49)
}

fn gemeinsame_lehre_gueltig(
    g: &GemeinsameLehre,
    r: &HistorischeAusbildung,
    l: &Lehrangebot,
    e: &Professionseintrag,
    p: &Regelpaket,
) -> bool {
    if r.wandelschule.is_some()
        || r.schmerzschule.is_some()
        || g.kreisunterricht
            .as_ref()
            .is_some_and(|u| !kreisunterricht_gueltig(u, e, p, None))
        || g.gegenueber.trim().is_empty()
        || g.weitere_zauber.is_empty()
        || g.spaetere_zauber.is_empty()
        || !schulnachteil(&g.verpflichtungen, e, p)
    {
        return false;
    }
    let liste = g
        .weitere_zauber
        .iter()
        .chain(&g.spaetere_zauber)
        .cloned()
        .collect::<Vec<_>>();
    lehrformeln(&liste, l, p)
}

fn elementarschule_gueltig(
    s: &Elementarschule,
    r: &HistorischeAusbildung,
    l: &Lehrangebot,
    e: &Professionseintrag,
    p: &Regelpaket,
) -> bool {
    r.ab_bf == r.schliessung_bf
        && r.wandelschule.is_none()
        && r.schmerzschule.is_none()
        && r.gemeinsame_lehre.is_none()
        && !s.gegenueber.trim().is_empty()
        && !s.weitere_zauber.is_empty()
        && !s.selbststudium.is_empty()
        && s.selbststudium.iter().collect::<BTreeSet<_>>().len() == s.selbststudium.len()
        && schulnachteil(&s.verpflichtungen, e, p)
        && lehrformeln(&s.weitere_zauber, l, p)
}

fn lehrformeln(liste: &[RegeldatenKatalogreferenz], l: &Lehrangebot, p: &Regelpaket) -> bool {
    formeln_in_repraesentation(liste, &l.repraesentation, p)
}

fn formeln_in_repraesentation(
    liste: &[RegeldatenKatalogreferenz],
    rep: &RegeldatenKatalogreferenz,
    p: &Regelpaket,
) -> bool {
    ziele(liste, Katalogart::Zauber, &p.kataloge.zauber)
        && liste.iter().all(|referenz| {
            let RegeldatenKatalogreferenz::Aufgeloest { id, .. } = referenz else {
                return false;
            };
            let spruch = &p.kataloge.zauber[id];
            spruch.komplexitaet.is_some()
                && spruch.eigenschaftsprobe.is_some()
                && spruch.repraesentationen.contains(rep)
        })
}

fn schulnachteil(
    nachteil: &RegeldatenKatalogreferenz,
    e: &Professionseintrag,
    p: &Regelpaket,
) -> bool {
    let RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Merkmal,
        id,
    } = nachteil
    else {
        return false;
    };
    p.kataloge.merkmal.get(id).is_some_and(|m| m.art==Merkmalsart::Nachteil) &&
    e.operationen.iter().filter(|o| matches!(o,Paketoperation::ReferenzHinzufuegen{ziel:Sammlungsziel::Nachteile,referenz} if referenz==nachteil)).count()==1
}

fn ritualunterricht_gueltig(u: &Ritualunterricht, p: &Regelpaket, nur_kenntnis: bool) -> bool {
    use RegeldatenKatalogreferenz::Aufgeloest;
    let (
        Aufgeloest {
            katalogart: Katalogart::Fertigkeit,
            id: kenntnis,
        },
        Aufgeloest {
            katalogart: Katalogart::Ritual,
            id: ritual,
        },
        Aufgeloest {
            katalogart: Katalogart::Sonderfertigkeit,
            id: sf,
        },
    ) = (&u.kenntnis, &u.ritual, &u.sonderfertigkeit)
    else {
        return false;
    };
    let k = &p.kataloge;
    let (Some(r), Some(s)) = (k.ritual.get(ritual), k.sonderfertigkeit.get(sf)) else {
        return false;
    };
    let v = r
        .erwerb
        .voraussetzungen
        .iter()
        .filter_map(|v| v.bedingung.as_ref())
        .collect::<Vec<_>>();
    // Bei mehreren zugelassenen Traditionen genügt die Kenntnis der
    // eigenen Schule. Ein expliziter Mindestwert bleibt verbindlich.
    let passt = if nur_kenntnis {
        // Beim Unterricht auf Grundlage einer festen Bindung kommen zu
        // der Ritualkenntnis die Eigenschaftsgrenzen des Rituals hinzu.
        let zusatz = if u.bindungsritual.is_some() {
            !v.is_empty()
                && r.art == Ritualart::Objekt
                && v.iter().all(|b| {
                    matches!(
                        b,
                        Bedingung::Vergleich {
                            links: Wertausdruck::Eigenschaft { .. },
                            operator: Vergleichsoperator::Mindestens,
                            rechts: Wertausdruck::Ganzzahl { wert: 1.. },
                        }
                    )
                })
        } else {
            v.is_empty()
        };
        zusatz
            && r.zugang.ritualkenntnisse.contains(&u.kenntnis)
            && matches!(s.voraussetzungen.as_slice(), [Bedingung::Vergleich {
                links: Wertausdruck::Fertigkeitswert { fertigkeit },
                operator: Vergleichsoperator::Mindestens,
                rechts: Wertausdruck::Ganzzahl { wert: 1 },
            }, weitere @ ..] if fertigkeit == &u.kenntnis && weitere.iter().eq(v))
            && matches!((&r.verbreitung[..],&s.verbreitung),
                ([Ritualverbreitung { grad:Ritualregelwert::Fest{wert,..},.. }], Regelverbreitung::Fest{wert:grad}) if *wert == f64::from(*grad))
    } else {
        matches!(v.as_slice(),[Bedingung::Vergleich{links:Wertausdruck::Fertigkeitswert{fertigkeit},operator:Vergleichsoperator::Mindestens,rechts:Wertausdruck::Ganzzahl{wert}}] if *fertigkeit==u.kenntnis && *wert>0)
            && s.voraussetzungen.iter().eq(v)
    };
    passt
        && (nur_kenntnis || u.bindungsritual.is_none())
        && matches!(
            k.fertigkeit.get(kenntnis),
            Some(Fertigkeitseintrag::Ritualkenntnis { .. })
        )
        && s.magische_ausbildung
            .as_ref()
            .is_some_and(|a| a.art == MagischeAusbildungsart::Standard)
        && matches!((&r.erwerb.ap_kosten,&s.kosten.ap_berechnung),(Ritualregelwert::Fest{wert,einheit:Ritualeinheit::Ap,..},Wertausdruck::Ganzzahl{wert:preis}) if *wert==f64::from(*preis) && *preis>0)
        && p.referenzindex
            .sonderfertigkeit
            .get(sf)
            .and_then(|i| i.ursprungs_schema_version)
            .is_some_and(|v| {
                v.wert()
                    >= if u.bindungsritual.is_some() {
                        72
                    } else if nur_kenntnis {
                        46
                    } else {
                        43
                    }
            })
}

fn grundprofession<'a>(
    e: &Professionseintrag,
    p: &'a Regelpaket,
) -> Option<&'a Professionseintrag> {
    let RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Profession,
        id,
    } = e.basisreferenz.as_ref()?
    else {
        return None;
    };
    p.kataloge.profession.get(id)
}

fn kleidung_gueltig(
    basis: &Professionseintrag,
    liste: &[RegeldatenKatalogreferenz],
    p: &Regelpaket,
) -> bool {
    ziele(liste, Katalogart::Ausruestung, &p.kataloge.ausruestung)
        && basis.operationen.iter().any(|op| {
            matches!(op,Paketoperation::Grundausruestung { definition }
            if definition.gegenstaende.iter().any(|g| Some(&g.gegenstand)==liste.first()))
        })
}

fn schulordnung_gueltig(
    s: &Schulordnung,
    r: &HistorischeAusbildung,
    e: &Professionseintrag,
    p: &Regelpaket,
) -> bool {
    let Some(basis) = grundprofession(e, p) else {
        return false;
    };
    let Some(m) = &basis.magiepaket else {
        return false;
    };
    let u = &s.ritualunterricht;
    r.konzil.is_none()
        && r.wandelschule.is_none()
        && r.schmerzschule.is_none()
        && r.gemeinsame_lehre.is_none()
        && r.elementarschule.is_none()
        && matches!((r.ab_bf, r.lehrangebot.as_ref().and_then(|l| l.gilde_ab_bf)), (Some(ab), Some(wechsel)) if wechsel > ab)
        && s.prinzipientreue != s.verpflichtungen
        && !s.prinzipien.trim().is_empty()
        && !s.gegenueber.trim().is_empty()
        && schulnachteil(&s.prinzipientreue, e, p)
        && schulnachteil(&s.verpflichtungen, e, p)
        && kleidung_gueltig(
            basis,
            &[
                s.reisekleidung.clone(),
                s.vor_wechsel.clone(),
                s.ab_wechsel.clone(),
            ],
            p,
        )
        && u.bindungsritual.is_none()
        && zweigritual(u, m, e, p)
}

fn bindung_enthalten(u: &Ritualunterricht, basis: &Professionseintrag, p: &Regelpaket) -> bool {
    let Some(bindung) = &u.bindungsritual else {
        return true;
    };
    let RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Ritual,
        id,
    } = bindung
    else {
        return false;
    };
    let fest = ReferenzOderWahlgruppe::Referenz {
        referenz: bindung.clone(),
    };
    bindung != &u.ritual
        && p.kataloge.ritual.get(id).is_some_and(|r| {
            r.art == Ritualart::Objekt && r.zugang.ritualkenntnisse.contains(&u.kenntnis)
        })
        && basis
            .ritualpaket
            .as_ref()
            .is_some_and(|rp| rp.rituale.contains(&fest))
}

fn zweigritual(
    u: &Ritualunterricht,
    m: &ProfessionsMagiepaket,
    e: &Professionseintrag,
    p: &Regelpaket,
) -> bool {
    m.ritualkenntnis.as_ref().is_some_and(|v| v.referenz == u.kenntnis)
        && m.akademielehre.as_ref().is_some_and(|a| a.ritual_leiteigenschaft == u.leiteigenschaft)
        && e.ritualpaket.as_ref().is_some_and(|rp| matches!(rp.verbilligte_rituale.as_slice(),
            [ReferenzOderWahlgruppe::Referenz { referenz }] if referenz == &u.ritual))
        && e.operationen.iter().filter(|o| matches!(o,Paketoperation::ReferenzHinzufuegen {
            ziel:Sammlungsziel::VerbilligteSonderfertigkeiten, referenz } if referenz==&u.sonderfertigkeit)).count()==1
        && ritualunterricht_gueltig(u, p, true)
}

fn bordunterricht_gueltig(b: &Bordunterricht, e: &Professionseintrag, p: &Regelpaket) -> bool {
    !b.bordzauber.is_empty()
        && fremdsprachenwahl_gueltig(&b.fremdsprachenwahl, e, p, &b.sprachbedingungen)
}

fn fremdsprachenwahl_gueltig(
    wahl: &KatalogId,
    e: &Professionseintrag,
    p: &Regelpaket,
    bedingungen: &BTreeMap<KatalogId, String>,
) -> bool {
    let mut gruppen = e.wahlgruppen.iter().filter(|g| &g.id == wahl);
    let Some(g) = gruppen.next() else {
        return false;
    };
    gruppen.next().is_none() && g.minimum==1 && g.maximum==1 && !g.ziel_muss_aktiv_sein
        && matches!(g.wert_je_wahl,Wertausdruck::Ganzzahl{wert:1..=20})
        && g.optionen.len()>=2
        && ziele(&g.optionen,Katalogart::Fertigkeit,&p.kataloge.fertigkeit)
        && g.optionen.iter().all(|r| matches!(r,RegeldatenKatalogreferenz::Aufgeloest{id,..}
             if matches!(p.kataloge.fertigkeit.get(id),Some(Fertigkeitseintrag::Talent{gruppe:Talentgruppe::Sprache,..}))))
        && bedingungen.iter().all(|(id,text)| !text.trim().is_empty() &&
            g.optionen.iter().any(|r|matches!(r,RegeldatenKatalogreferenz::Aufgeloest{id:i,..} if id==i)))
}

// Die zweite Gruppe bezieht dieselben Sprachen mit einem eigenen Bonus.
// Beidseitige Ausschlüsse gelten auch beim Laden und bei Kulturwechseln.
fn sprachpaar_gueltig(
    w: &Fremdsprachenwahl,
    zweite: &KatalogId,
    e: &Professionseintrag,
    p: &Regelpaket,
) -> bool {
    if zweite == &w.gruppe
        || w.passende_schrift.is_some()
        || !w.sprachbedingungen.is_empty()
        || !fremdsprachenwahl_gueltig(zweite, e, p, &w.sprachbedingungen)
    {
        return false;
    }
    let gruppe = |id: &KatalogId| e.wahlgruppen.iter().find(|g| &g.id == id);
    let (Some(a), Some(b)) = (gruppe(&w.gruppe), gruppe(zweite)) else {
        return false;
    };
    a.optionen.len() >= 4
        && a.optionen == b.optionen
        && [a, b]
            .iter()
            .all(|g| g.punktebudget.is_none() && g.ausgeschlossene_optionen.is_empty())
        && a.ausschluss_wahlgruppen.contains(zweite)
        && b.ausschluss_wahlgruppen.contains(&w.gruppe)
}

fn schriftwahl_gueltig(
    sprache: &Fremdsprachenwahl,
    wahl: &PassendeSchriftwahl,
    e: &Professionseintrag,
    p: &Regelpaket,
) -> bool {
    let Some(sprachen) = e.wahlgruppen.iter().find(|g| g.id == sprache.gruppe) else {
        return false;
    };
    let mut gruppen = e.wahlgruppen.iter().filter(|g| g.id == wahl.gruppe);
    let Some(g) = gruppen.next() else {
        return false;
    };
    let bindungen = &wahl.schriftbindungen;
    if gruppen.next().is_some() || g.minimum!=1 || g.maximum!=1 || g.ziel_muss_aktiv_sein
        || !matches!(g.wert_je_wahl,Wertausdruck::Ganzzahl{wert:1..=20})
        || !ziele(&g.optionen,Katalogart::Fertigkeit,&p.kataloge.fertigkeit)
        || bindungen.len()!=sprachen.optionen.len()
        || !sprachen.optionen.iter().all(|r| matches!(r,RegeldatenKatalogreferenz::Aufgeloest{id,..}
             if bindungen.get(id).is_some_and(|b|b.status==Schriftbindungsstatus::Belegt && !b.schriften.is_empty())))
    {return false;}
    let schriften = bindungen
        .values()
        .flat_map(|b| &b.schriften)
        .collect::<BTreeSet<_>>();
    g.optionen.len()==schriften.len() && g.optionen.iter().all(|r|matches!(r,RegeldatenKatalogreferenz::Aufgeloest{id,..}
        if schriften.contains(id) && matches!(p.kataloge.fertigkeit.get(id),Some(Fertigkeitseintrag::Talent{gruppe:Talentgruppe::Schrift,..}))))
}

impl Professionseintrag {
    pub fn talentboni(&self, gruppe: &KatalogId) -> Option<&BTreeMap<KatalogId, i16>> {
        let w = self
            .historische_ausbildung
            .as_ref()?
            .regulaere_lehre
            .as_ref()?
            .talentwahl
            .as_ref()?;
        (&w.gruppe == gruppe).then_some(&w.boni)
    }

    pub fn vorurteilsgruppen_namen(&self) -> Option<String> {
        Some(
            self.vorurteilsgruppen()?
                .iter()
                .map(|g| g.name.as_str())
                .collect::<Vec<_>>()
                .join(", "),
        )
    }
    pub fn vorurteilsgruppen(&self) -> Option<&[Vorurteilsgruppe]> {
        self.historische_ausbildung
            .as_ref()?
            .regulaere_lehre
            .as_ref()?
            .vorurteilsgruppen
            .as_deref()
    }
}

impl Gildenwechsel {
    pub fn stichtag(&self, jahr: u16) -> Option<&str> {
        if jahr == self.austritt_bf {
            Some(&self.austritt)
        } else if jahr == self.beitritt_bf {
            Some(&self.beitritt)
        } else {
            None
        }
    }

    /// Ohne Jahr gilt der aktuelle Stand. Im Ereignisjahr gibt es zwei mögliche Abschlüsse.
    pub fn stand(&self, jahr: Option<u16>, ab_stichtag: Option<bool>) -> Option<(&str, bool)> {
        let Some(jahr) = jahr else {
            return ab_stichtag.is_none().then_some((&self.danach, true));
        };
        if self.stichtag(jahr).is_some() != ab_stichtag.is_some() {
            return None;
        }
        let ab = |grenze| jahr > grenze || (jahr == grenze && ab_stichtag == Some(true));
        Some(if ab(self.beitritt_bf) {
            (&self.danach, true)
        } else if ab(self.austritt_bf) {
            ("gildenlos", true)
        } else {
            (&self.bisher, false)
        })
    }

    fn gueltig(&self) -> bool {
        self.austritt_bf > 0
            && self.austritt_bf < self.beitritt_bf
            && self.bisher.trim() != self.danach.trim()
            && [
                &self.bisher,
                &self.danach,
                &self.austritt,
                &self.beitritt,
                &self.neues_geloebnis,
            ]
            .iter()
            .all(|s| !s.trim().is_empty())
    }
}

impl RegulaereLehre {
    fn ritual_ohne_verpflichtung(&self) -> bool {
        self.ritualunterricht.is_some() && self.verpflichtungen.is_none()
    }

    fn freier_fremdunterricht(&self) -> bool {
        self.lehrliste.is_some()
            && self.fremdunterricht.is_some()
            && self.verpflichtungen.is_none()
            && self.kodex.is_none()
            && self.aufnahme.is_none()
            && self.lernerschwernis.is_none()
            && self.gastunterricht.is_none()
    }

    fn kodex_mit_fremdunterricht(&self) -> bool {
        self.kodex.is_some()
            && self.lehrliste.is_some()
            && self.fremdunterricht.is_some()
            && self.aufnahme.is_none()
            && self.lernerschwernis.is_none()
    }

    pub fn sprachwahl(&self) -> Option<(&KatalogId, &BTreeMap<KatalogId, String>)> {
        if let Some(wahl) = &self.fremdsprachenwahl {
            return Some((&wahl.gruppe, &wahl.sprachbedingungen));
        }
        let bord = self.bordunterricht.as_ref()?;
        Some((&bord.fremdsprachenwahl, &bord.sprachbedingungen))
    }

    pub fn abschlussjahr_erlaubt(&self, jahr: u16) -> bool {
        self.frueherer_unterricht.as_ref().map_or_else(
            || jahr > 0 && (self.lehrplanerweiterung.is_some() || self.gildenwechsel.is_some()),
            |alt| jahr >= alt.ab_bf,
        )
    }
}

impl HistorischeAusbildung {
    pub fn verpflichtungswahl(&self) -> Option<&[String]> {
        self.regulaere_lehre.as_ref()?.verpflichtungswahl.as_deref()
    }

    pub fn tiergestalt(&self) -> Option<&Tiergestalt> {
        let schule = self.regulaere_lehre.as_ref()?;
        schule
            .tiergestalt
            .as_ref()
            .or_else(|| schule.aufnahme.as_ref()?.tiergestalt.as_ref())
            .or_else(|| schule.lehrfreigabe.as_ref()?.tiergestalt.as_ref())
    }

    /// Eine Gestalt gehört entweder zum festen Startpaket, zu einer
    /// bestimmten Paketwahl oder zum aktuell gewählten Zusatzunterricht.
    pub fn aktive_tiergestalt(
        &self,
        held: &heldenprogramm_domain::Heldenentwurf,
        zusatz: &[KatalogId],
    ) -> Option<&Tiergestalt> {
        let form = self.tiergestalt()?;
        if let Some(gruppe) = &self.regulaere_lehre.as_ref()?.tiergestalt_wahlgruppe {
            let RegeldatenKatalogreferenz::Aufgeloest { id, .. } = &form.zauber else {
                return None;
            };
            return held.auswahlen.as_ref()?.paketwahlen.iter().any(|w| {
                &w.wahlgruppen_id == gruppe && matches!(w.gewaehlt.as_slice(),
                    [heldenprogramm_domain::Katalogreferenz::Aufgeloest {katalogart: Katalogart::Zauber, id: gewaehlt,..}] if gewaehlt == id)
            }).then_some(form);
        }
        let fest = self
            .regulaere_lehre
            .as_ref()?
            .lehrfreigabe
            .as_ref()
            .is_none_or(|f| f.tiergestalt.is_none());
        (fest || matches!(&form.zauber, RegeldatenKatalogreferenz::Aufgeloest {id, ..} if zusatz.contains(id))).then_some(form)
    }
}

fn tiergestalt_gueltig(
    form: &Tiergestalt,
    wahl: Option<&KatalogId>,
    freigabe: Option<&Lehrfreigabe>,
    e: &Professionseintrag,
    l: &Lehrangebot,
    p: &Regelpaket,
) -> bool {
    let arten = form
        .tierarten
        .iter()
        .map(|art| art.trim().to_lowercase())
        .collect::<BTreeSet<_>>();
    if arten.is_empty()
        || arten.contains("")
        || arten.len() != form.tierarten.len()
        || !lehrformeln(std::slice::from_ref(&form.zauber), l, p)
    {
        return false;
    }
    let Some(m) = e.magiepaket.as_ref() else {
        return false;
    };
    let mut fest = m.zauber.iter().filter_map(|v| match v {
        WertOderWahlgruppe::Wert { vergabe: g } if g.referenz == form.zauber => Some(&g.wert),
        _ => None,
    });
    if let Some(id) = wahl {
        let mut gruppen = m.zauber.iter().filter_map(|z| match z {
            WertOderWahlgruppe::Wahl { gruppe } if gruppe.optionen.contains(&form.zauber) => {
                Some(gruppe)
            }
            _ => None,
        });
        return freigabe.is_none()
            && fest.next().is_none()
            && gruppen.next().is_some_and(|g| {
                &g.id == id
                    && g.minimum == 1
                    && g.maximum == 1
                    && g.optionen.len() >= 2
                    && matches!(g.wert_je_wahl, Wertausdruck::Ganzzahl { wert: 1..=20 })
            })
            && gruppen.next().is_none();
    }
    let Some(f) = freigabe else {
        return matches!(fest.next(), Some(Wertausdruck::Ganzzahl { wert: 1..=20 }))
            && fest.next().is_none();
    };
    let RegeldatenKatalogreferenz::Aufgeloest { id, .. } = &form.zauber else {
        return false;
    };
    fest.next().is_none()
        && (f.seltene_zauber.contains(&form.zauber)
            || p.kataloge.zauber[id].verbreitung.iter().any(|v| {
                matches!((&v.tradition, &l.repraesentation),
                    (RegeldatenKatalogreferenz::Aufgeloest {id: quelle, ..},
                     RegeldatenKatalogreferenz::Aufgeloest {id: schule, ..}) if quelle == schule)
                    && v.repraesentation == l.repraesentation
                    && v.grad >= f.ab_verbreitung
            }))
}

fn vorurteilsgruppen_gueltig(gruppen: &[Vorurteilsgruppe], e: &Professionseintrag) -> bool {
    let mut begriffe = BTreeSet::new();
    !gruppen.is_empty()
        && e.operationen.iter().any(|o| {
            matches!(o, Paketoperation::ReferenzHinzufuegen {
            ziel: Sammlungsziel::UngeeigneteMerkmale,
            referenz: RegeldatenKatalogreferenz::Aufgeloest { katalogart: Katalogart::Merkmal, id },
        } if id.as_str() == "vorurteile")
        })
        && gruppen.iter().all(|g| {
            std::iter::once(&g.name)
                .chain(&g.weitere_bezeichnungen)
                .all(|wort| {
                    !wort.is_empty()
                        && wort.chars().all(char::is_alphabetic)
                        && begriffe.insert(wort.to_lowercase())
                })
        })
}

fn eindeutige_bezeichnungen(werte: &[String], minimum: usize) -> bool {
    let mut namen = BTreeSet::new();
    werte.len() >= minimum
        && werte.iter().all(|n| {
            !n.is_empty()
                && n.trim() == n
                && !n.chars().any(char::is_control)
                && namen.insert(n.to_lowercase())
        })
}

fn empfehlungen_gueltig(s: &RegulaereLehre, e: &Professionseintrag, p: &Regelpaket) -> bool {
    let empfohlen = |name| {
        e.operationen.iter().any(|o| {
            matches!(o,
        Paketoperation::ReferenzHinzufuegen {
            ziel: Sammlungsziel::EmpfohleneMerkmale,
            referenz: RegeldatenKatalogreferenz::Aufgeloest { katalogart: Katalogart::Merkmal, id },
        } if id.as_str() == name)
        })
    };
    if let Some(hinweise) = &s.merkmalszusatz {
        if hinweise.is_empty() || hinweise.iter().any(|(id, text)| {
            text.trim().is_empty() || !p.kataloge.merkmal.contains_key(id)
                || !e.operationen.iter().any(|o| matches!(o, Paketoperation::ReferenzHinzufuegen {
                    ziel: Sammlungsziel::Nachteile | Sammlungsziel::EmpfohleneMerkmale | Sammlungsziel::UngeeigneteMerkmale,
                    referenz: RegeldatenKatalogreferenz::Aufgeloest { katalogart: Katalogart::Merkmal, id: k },
                } if id == k))
        }) {
            return false;
        }
    }
    s.weltfremd_bereiche.as_ref().is_none_or(|bereiche|
        empfohlen("weltfremd") && eindeutige_bezeichnungen(bereiche, 1))
    && s.meisterhandwerk.as_ref().is_none_or(|talente| {
        empfohlen("meisterhandwerk") && !talente.is_empty()
        && ziele(talente, Katalogart::Fertigkeit, &p.kataloge.fertigkeit)
        && talente.iter().all(|r| matches!(r, RegeldatenKatalogreferenz::Aufgeloest{id,..}
            if matches!(p.kataloge.fertigkeit.get(id), Some(Fertigkeitseintrag::Talent {
                gruppe: Talentgruppe::Koerperlich | Talentgruppe::Gesellschaftlich | Talentgruppe::Natur | Talentgruppe::Handwerk | Talentgruppe::Wissen, ..
            }))))
    })
}

fn talentwahl_gueltig(w: &TalentwahlMitBoni, e: &Professionseintrag, p: &Regelpaket) -> bool {
    let mut gruppen = e.wahlgruppen.iter().filter(|g| g.id == w.gruppe);
    let Some(g) = gruppen.next() else {
        return false;
    };
    gruppen.next().is_none()
        && g.minimum == 1 && g.maximum == 1 && g.verschieden
        && g.punktebudget.is_none() && g.maximum_pro_option.is_none()
        && !g.ziel_muss_aktiv_sein
        && matches!(g.wert_je_wahl,Wertausdruck::Ganzzahl{wert:0})
        && g.optionen.len()>=2 && g.optionen.len()==w.boni.len()
        && ziele(&g.optionen,Katalogart::Fertigkeit,&p.kataloge.fertigkeit)
        && g.optionen.iter().all(|r| matches!(r, RegeldatenKatalogreferenz::Aufgeloest{id,..}
            if matches!(w.boni.get(id),Some(1..=20))
                && matches!(p.kataloge.fertigkeit.get(id), Some(Fertigkeitseintrag::Talent {
                    gruppe: Talentgruppe::Koerperlich | Talentgruppe::Gesellschaftlich | Talentgruppe::Natur | Talentgruppe::Handwerk | Talentgruppe::Wissen, ..
                }))))
}

fn regulaere_lehre_gueltig(
    s: &RegulaereLehre,
    r: &HistorischeAusbildung,
    e: &Professionseintrag,
    p: &Regelpaket,
) -> bool {
    if s.lehrlistenbedingung.as_ref().is_some_and(|t| {
        t.trim().is_empty() || s.lehrliste.is_none() || p.manifest.schema_version.wert() < 78
    }) {
        return false;
    }
    if s.kreiswahl.as_ref().is_some_and(|k| {
        s.ritualunterricht.is_some()
            || !kreisunterricht_gueltig(&k.unterricht, e, p, Some(k.einzelpreis_ap))
    }) {
        return false;
    }
    if let Some(n) = &s.namenslehre {
        let k = &p.kataloge;
        let mut zauber = BTreeSet::new();
        if ![&n.minor, &n.maior]
            .into_iter()
            .chain(&n.konstruktion)
            .all(|id| k.zauber.contains_key(id) && zauber.insert(id))
            || !k.sonderfertigkeit.contains_key(&n.integra)
            || !k.ausruestung.contains_key(&n.besitz)
            || n.niedere == 0
            || n.gehoernte == 0
            || u16::from(n.gesamtqualitaet) < u16::from(n.niedere) + u16::from(n.gehoernte)
            || n.vorlagen.iter().any(|v| {
                v.name.trim().is_empty()
                    || !n.konstruktion.contains(&v.zauber)
                    || !(4..=7).contains(&v.verbreitung)
                    || !(1..=7).contains(&v.qualitaet)
            })
            || n.namen.is_empty()
            || n.namen.iter().any(|(name, r)| {
                name.trim().is_empty()
                    || name.trim() != name
                    || !(1..=7).contains(&r.verbreitung)
                    || !(1..=7).contains(&r.maximum)
            })
        {
            return false;
        }
    }
    if s.gildenwechsel.as_ref().is_some_and(|g| {
        !g.gueltig()
            || r.ab_bf.is_some()
            || s.frueherer_unterricht.is_some()
            || s.lehrplanerweiterung.is_some()
            || s.kodex.is_none()
            || s.gegenueber.is_none()
            || s.lehrliste.is_none()
            || s.aufnahme.as_ref().is_none_or(|o| o.bekenntnis.is_none())
    }) {
        return false;
    }
    if s.talentwahl
        .as_ref()
        .is_some_and(|w| !talentwahl_gueltig(w, e, p))
        || !empfehlungen_gueltig(s, e, p)
        || s.vorurteilsgruppen
            .as_ref()
            .is_some_and(|g| !vorurteilsgruppen_gueltig(g, e))
    {
        return false;
    }
    // Ein eigener Kodex kann auch ohne zusätzliche Bindung an einen
    // Auftraggeber gelten. Die geschlossene Lehrliste gilt nur für die eigene Tradition.
    if let Some(zuschlag) = &s.erschwerte_zauber {
        // Ein Zuschlag darf weder einen Lernweg eröffnen noch einen
        // Start- oder Wahlzauber unbeabsichtigt verteuern.
        if zuschlag.is_empty()
            || !ziele(zuschlag, Katalogart::Zauber, &p.kataloge.zauber)
            || !zuschlag.iter().all(|z| {
                s.weitere_zauber.contains(z)
                    || s.gastunterricht
                        .as_ref()
                        .is_some_and(|g| g.zauber.contains(z))
                    || s.fremdunterricht
                        .iter()
                        .flatten()
                        .any(|g| g.zauber.contains(z))
            })
            || e.magiepaket
                .iter()
                .flat_map(|m| &m.zauber)
                .any(|z| match z {
                    WertOderWahlgruppe::Wert { vergabe } => zuschlag.contains(&vergabe.referenz),
                    WertOderWahlgruppe::Wahl { gruppe } => {
                        gruppe.optionen.iter().any(|o| zuschlag.contains(o))
                    }
                })
        {
            return false;
        }
    }
    if let Some(gast) = &s.gastunterricht {
        if gast.bedingung.trim().is_empty()
            || gast.zauber.is_empty()
            || s.lehrliste.is_none()
            || s.aufnahme.is_some()
            || e.magiepaket
                .iter()
                .flat_map(|m| &m.zauber)
                .any(|z| match z {
                    WertOderWahlgruppe::Wert { vergabe } => gast.zauber.contains(&vergabe.referenz),
                    WertOderWahlgruppe::Wahl { gruppe } => {
                        gruppe.optionen.iter().any(|o| gast.zauber.contains(o))
                    }
                })
        {
            return false;
        }
    }
    let eigenstaendig = s.kodex_mit_fremdunterricht()
        || s.gastunterricht.is_some()
        || s.freier_fremdunterricht()
        || s.namenslehre.is_some();
    if let Some(empfaenger) = &s.verpflichtungswahl {
        if !eindeutige_bezeichnungen(empfaenger, 2)
            || s.gegenueber.is_some()
            || (s.aufnahme.is_some() && p.manifest.schema_version.wert() < 65)
            || s.lehrliste.is_none()
            || !matches!(&s.verpflichtungen,Some(RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Merkmal, id
            }) if id.as_str() == "verpflichtungen")
        {
            return false;
        }
    }
    // Der Schulnachteil liegt am gemeinsamen Profil oder bei einer
    // direkten Ausbildung am Abschlussprofil selbst.
    let schule = match &e.basisreferenz {
        Some(RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Professionsvariante,
            id,
        }) => {
            let Some(s) = p.kataloge.professionsvariante.get(id) else {
                return false;
            };
            s
        }
        Some(RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Profession,
            ..
        }) if s.aufnahme.is_some()
            || s.lernerschwernis.is_some()
            || s.bordunterricht.is_some()
            || eigenstaendig
            || s.ritual_ohne_verpflichtung()
            || s.verpflichtungswahl.is_some()
            || s.frueherer_unterricht.is_some()
            || s.lehrfreigabe.is_some() =>
        {
            e
        }
        _ => return false,
    };
    let Some(basis) = grundprofession(schule, p) else {
        return false;
    };
    let Some(m) = &basis.magiepaket else {
        return false;
    };
    if let Some(k) = &s.schulkleidung {
        // Nur eine Quelle für den Austausch der Reisekleidung zulassen.
        if s.aufnahme.is_some()
            || k.reisekleidung == k.reisegewand
            || !kleidung_gueltig(basis, &[k.reisekleidung.clone(), k.reisegewand.clone()], p)
        {
            return false;
        }
    }
    if let Some(o) = &s.aufnahme {
        // Die Aufnahme allein bewirkt keine Ordensbindung und keinen
        // Wechsel der Reisekleidung. Vollständige ältere Ordnungen bleiben gültig.
        let persoenlich = match (&o.aufnahmefrage, &o.bekenntnis) {
            (Some(frage), None) if !frage.trim().is_empty() => true,
            (None, Some(glaube)) if !glaube.trim().is_empty() => false,
            _ => return false,
        };
        let ordnung = match (&o.zusatzbindung, &o.reisekleidung, &o.reisegewand) {
            (None, None, None) if persoenlich => {
                schule.id == e.id
                    && s.lehrliste.is_some()
                    && s.verpflichtungen.is_some()
                    && s.gegenueber.is_some()
                    && s.verpflichtungswahl.is_none()
                    && s.ritualunterricht.is_some()
            }
            _ if persoenlich => false,
            (None, None, None) => {
                s.verpflichtungen.is_none()
                    || s.verpflichtungswahl.is_some()
                    || s.gildenwechsel.is_some()
            }
            // Eine Pflichtwahl ersetzt die optionale Ordensbindung. Die
            // Gildenkleidung hängt nicht vom gewählten Dienstherrn ab.
            (None, Some(alt), Some(neu)) => {
                s.verpflichtungswahl.is_some()
                    && kleidung_gueltig(basis, &[alt.clone(), neu.clone()], p)
            }
            (Some(bindung), Some(alt), Some(neu)) => {
                s.verpflichtungen.is_some()
                    && s.verpflichtungswahl.is_none()
                    && !bindung.trim().is_empty()
                    && kleidung_gueltig(basis, &[alt.clone(), neu.clone()], p)
            }
            _ => false,
        };
        let bedingung = match o.lehrbedingung.as_deref() {
            Some(text) => !text.trim().is_empty() && !o.bedingte_zauber.is_empty(),
            None => o.bedingte_zauber.is_empty(),
        };
        if !ordnung || !bedingung {
            return false;
        }
    }
    let Some(l) = &r.lehrangebot else {
        return false;
    };
    let pflichtzweig = schule.id != e.id
        && schule
            .variantenwahlgruppen
            .iter()
            .any(|g| g.minimum == 1 && g.maximum == 1 && g.optionen.contains(&e.id));
    let vergaben = match (
        &s.verpflichtungen,
        &s.gegenueber,
        &s.ritualunterricht,
        &s.bordunterricht,
    ) {
        (Some(pflicht), Some(text), Some(ritual), None) => {
            !text.trim().is_empty()
                && schulnachteil(pflicht, schule, p)
                && ritual.bindungsritual.is_none()
                && zweigritual(ritual, m, e, p)
        }
        // Persönliche Lehrmeister können ein Ritual verbilligen, ohne
        // dafür eine Verpflichtung zu verlangen.
        (None, None, Some(ritual), None) => {
            schule.id == e.id
                && s.lehrliste.is_some()
                && bindung_enthalten(ritual, basis, p)
                && zweigritual(ritual, m, e, p)
        }
        (None, None, None, None) => {
            (eigenstaendig || (s.lernerschwernis.is_some() != s.aufnahme.is_some()))
                && schule.id == e.id
        }
        (Some(pflicht), None, ritual, None) => {
            // Der gemeinsame Nachteil wird erst mit dem Pflichtzweig konkret.
            s.verpflichtungswahl.is_some()
                && schulnachteil(pflicht, schule, p)
                && if schule.id == e.id {
                    ritual.is_none()
                } else {
                    pflichtzweig
                        && s.aufnahme.is_none()
                        && ritual
                            .as_ref()
                            .is_none_or(|u| u.bindungsritual.is_none() && zweigritual(u, m, e, p))
                }
        }
        (Some(pflicht), Some(text), None, None) => {
            let direkte_schule = schule.id == e.id
                && (s.lehrfreigabe.is_some()
                    || s.fremdunterricht.is_some()
                    || s.gildenwechsel.is_some());
            (direkte_schule
                || (pflichtzweig
                    && p.manifest.schema_version.wert() >= 64
                    && s.lehrliste.is_some()
                    && s.lehrfreigabe.is_none()
                    && s.fremdunterricht.is_none()))
                && !text.trim().is_empty()
                && schulnachteil(pflicht, schule, p)
        }
        // Die Verpflichtung gilt gegenüber Schule und Schiff zusammen.
        // Ein im Paket enthaltenes Ritual ist kein vergünstigter Zukauf.
        (Some(pflicht), Some(text), None, Some(b)) => {
            !text.trim().is_empty()
                && schulnachteil(pflicht, schule, p)
                && schule.id == e.id
                && s.aufnahme.is_none()
                && s.lernerschwernis.is_none()
                && bordunterricht_gueltig(b, e, p)
        }
        _ => false,
    };
    let erschwernis = s.lernerschwernis.as_ref().is_none_or(|a| {
        !a.merkmale.is_empty()
            && a.merkmale
                .iter()
                .chain(&a.ausnahmen)
                .collect::<BTreeSet<_>>()
                .len()
                == a.merkmale.len() + a.ausnahmen.len()
    });
    if s.ausnahmepruefung
        .as_ref()
        .is_some_and(|text| text.trim().is_empty())
    {
        return false;
    }
    if s.fremdsprachenwahl.as_ref().is_some_and(|wahl| {
        s.bordunterricht.is_some()
            || !fremdsprachenwahl_gueltig(&wahl.gruppe, e, p, &wahl.sprachbedingungen)
            || wahl
                .zweite_fremdsprache
                .as_ref()
                .is_some_and(|id| !sprachpaar_gueltig(wahl, id, e, p))
            || wahl
                .passende_schrift
                .as_ref()
                .is_some_and(|bindung| !schriftwahl_gueltig(wahl, bindung, e, p))
    }) {
        return false;
    }
    if let Some(alt) = &s.frueherer_unterricht {
        let rep = &alt.repraesentation;
        // Nur reguläre Formeln dürfen ihre Lehrform wechseln. Ein
        // Zeitfenster umgeht keine Sperre, Freigabe oder Buchpflicht.
        if alt.ab_bf == 0 || alt.ab_bf > alt.bis_bf
            || s.lehrplanerweiterung.is_some() || s.bordunterricht.is_some()
            || s.aufnahme.is_some() || s.lehrfreigabe.is_some()
            || rep == &l.repraesentation || l.ausgeschlossen.contains(rep)
            || !ziele(std::slice::from_ref(rep), Katalogart::Repraesentation, &p.kataloge.repraesentation)
            || alt.zauber.is_empty()
            || !formeln_in_repraesentation(&alt.zauber, rep, p)
            || s.ausgeschlossen.iter().chain(&s.bester_ruf)
                .chain(s.selbststudium.iter().flatten())
                .chain(s.fremdunterricht.iter().flatten().flat_map(|g| &g.zauber))
                .any(|z| alt.zauber.contains(z))
            || e.magiepaket.iter().flat_map(|m| &m.zauber).any(|z|
                matches!(z,WertOderWahlgruppe::Wahl { gruppe } if gruppe.optionen.iter().any(|o| alt.zauber.contains(o))))
        {
            return false;
        }
    }
    if let Some(neu) = &s.lehrplanerweiterung {
        if neu.ab_bf == 0
            || neu.zauber.is_empty()
            || s.bordunterricht.is_some()
            || s.lehrliste.is_some()
            || s.aufnahme.is_some()
            || s.tiergestalt.is_some()
            || s.lehrfreigabe
                .as_ref()
                .is_some_and(|f| f.tiergestalt.is_some())
            || e.magiepaket
                .iter()
                .flat_map(|m| &m.zauber)
                .any(|z| match z {
                    WertOderWahlgruppe::Wert { vergabe } => neu.zauber.contains(&vergabe.referenz),
                    WertOderWahlgruppe::Wahl { gruppe } => {
                        gruppe.optionen.iter().any(|o| neu.zauber.contains(o))
                    }
                })
        {
            return false;
        }
    }
    if s.tiergestalt_wahlgruppe.is_some() && s.tiergestalt.is_none() {
        return false;
    }
    if s.tiergestalt.is_some()
        && (s.aufnahme.is_some()
            || s.lehrfreigabe
                .as_ref()
                .is_some_and(|f| f.tiergestalt.is_some() || s.lehrliste.is_none()))
    {
        return false;
    }
    if r.tiergestalt().is_some_and(|form| {
        !tiergestalt_gueltig(
            form,
            s.tiergestalt_wahlgruppe.as_ref(),
            s.lehrfreigabe.as_ref().filter(|f| f.tiergestalt.is_some()),
            e,
            l,
            p,
        )
    }) {
        return false;
    }
    if s.kodex.as_ref().is_some_and(|k| {
        k.prinzipien.trim().is_empty()
            || Some(&k.prinzipientreue) == s.verpflichtungen.as_ref()
            || !schulnachteil(&k.prinzipientreue, schule, p)
    }) {
        return false;
    }
    if let Some(freigabe) = &s.lehrfreigabe {
        if !(1..l.ab_verbreitung).contains(&freigabe.ab_verbreitung)
            || freigabe.bedingung.trim().is_empty()
            // Bei einer abschließenden Liste gilt der Vorbehalt nur
            // für die ausdrücklich genannten Zusatzformeln.
            || (s.lehrliste.is_some() && (freigabe.seltene_zauber.is_empty() || freigabe.tiergestalt.is_some()))
            || s.aufnahme.is_some()
            || s.bordunterricht.is_some()
            || s.lernerschwernis.is_some()
            || (s.ritualunterricht.is_some() && s.lehrliste.is_none())
            || !s.bester_ruf.is_empty()
        {
            return false;
        }
    }
    if let Some(liste) = &s.lehrliste {
        if liste.is_empty()
            || liste.iter().any(|r| {
                let RegeldatenKatalogreferenz::Aufgeloest { id, .. } = r else {
                    return true;
                };
                !p.kataloge.zauber.get(id).is_some_and(|z| {
                    z.verbreitung.iter().any(|v| {
                        v.repraesentation == l.repraesentation && v.grad >= l.ab_verbreitung
                    })
                })
            })
        {
            return false;
        }
    }
    let liste = s
        .weitere_zauber
        .iter()
        .chain(s.selbststudium.iter().flatten())
        .chain(s.lehrplanerweiterung.iter().flat_map(|l| &l.zauber))
        .chain(s.lehrliste.iter().flatten())
        .chain(s.gastunterricht.iter().flat_map(|g| &g.zauber))
        .chain(s.lehrfreigabe.iter().flat_map(|f| &f.seltene_zauber))
        .chain(&s.ausgeschlossen)
        .chain(&s.bester_ruf)
        .chain(s.aufnahme.iter().flat_map(|o| &o.bedingte_zauber))
        .chain(s.bordunterricht.iter().flat_map(|b| &b.bordzauber))
        .cloned()
        .collect::<Vec<_>>();
    r.konzil.is_none()
        && r.schulordnung.is_none()
        && r.elementarschule.is_none()
        && r.wandelschule.is_none()
        && r.schmerzschule.is_none()
        && r.gemeinsame_lehre.is_none()
        && match s.bordunterricht {
            Some(_) => r.ab_bf.is_some_and(|ab| ab > 0),
            None => r.ab_bf.is_none_or(|jahr| {
                jahr > 0
                    && s.lehrliste.is_some()
                    && s.frueherer_unterricht.is_none()
                    && s.lehrplanerweiterung.is_none()
            }),
        }
        && r.schliessung_bf.is_none()
        && l.gilde_ab_bf.is_none()
        && vergaben
        && erschwernis
        && lehrformeln(&liste, l, p)
        && s.selbststudium.as_ref().is_none_or(|z| !z.is_empty())
        && fremdunterricht_gueltig(s, l, e, p, &liste)
}

fn fremdunterricht_gueltig(
    s: &RegulaereLehre,
    l: &Lehrangebot,
    e: &Professionseintrag,
    p: &Regelpaket,
    liste: &[RegeldatenKatalogreferenz],
) -> bool {
    if let Some(wahl) = &s.fremdzauber_einzelwahl {
        let Some(lehre) = &s.fremdunterricht else {
            return false;
        };
        if wahl.len() < 2
            || !ziele(wahl, Katalogart::Zauber, &p.kataloge.zauber)
            || wahl
                .iter()
                .any(|z| !lehre.iter().any(|gruppe| gruppe.zauber.contains(z)))
        {
            return false;
        }
    }
    if s.fremdunterricht.is_none() && s.selbststudium.is_none() {
        return true;
    }
    if s.fremdunterricht.as_ref().is_some_and(Vec::is_empty)
        || (s.lehrfreigabe.is_some()
            && (s.lehrliste.is_none()
                || s.selbststudium.is_some()
                || (p.manifest.schema_version.wert() < 76
                    && s.fremdunterricht
                        .iter()
                        .flatten()
                        .any(|g| g.bedingung.is_none()))))
    {
        return false;
    }
    // Je Formel ist nur ein Lernweg speicherbar. Auch eine andere
    // Repräsentation darf keine zweite Version des Startzaubers anbieten.
    fn id(r: &RegeldatenKatalogreferenz) -> Option<&KatalogId> {
        match r {
            RegeldatenKatalogreferenz::Aufgeloest { id, .. } => Some(id),
            _ => None,
        }
    }
    let mut belegt = liste.iter().filter_map(id).collect::<BTreeSet<_>>();
    for v in e.magiepaket.iter().flat_map(|m| &m.zauber) {
        if let WertOderWahlgruppe::Wert { vergabe: g } = v {
            if let Some(start) = id(&g.referenz) {
                if s.selbststudium
                    .iter()
                    .flatten()
                    .any(|r| id(r) == Some(start))
                {
                    return false;
                }
                belegt.insert(start);
            }
        }
    }
    s.fremdunterricht.iter().flatten().all(|g| {
        let rep = &g.repraesentation;
        rep != &l.repraesentation
            && !l.ausgeschlossen.contains(rep)
            && ziele(
                std::slice::from_ref(rep),
                Katalogart::Repraesentation,
                &p.kataloge.repraesentation,
            )
            && g.bedingung.as_ref().is_none_or(|b| !b.trim().is_empty())
            && !g.zauber.is_empty()
            && formeln_in_repraesentation(&g.zauber, rep, p)
            && g.zauber.iter().filter_map(id).all(|r| belegt.insert(r))
    })
}

fn konzil_gueltig(
    s: &Konzilslehre,
    r: &HistorischeAusbildung,
    e: &Professionseintrag,
    p: &Regelpaket,
) -> bool {
    let Some(l) = &r.lehrangebot else {
        return false;
    };
    let k = &p.kataloge;
    let listen = s
        .weitere_zauber
        .iter()
        .chain(&s.druidische_zauber)
        .chain(&s.ausgeschlossen)
        .cloned()
        .collect::<Vec<_>>();
    let gruppen = s.hexalogien.iter().flatten().cloned().collect::<Vec<_>>();
    let merkmale = s.verbotene_merkmale.iter().chain(&s.abgeratene_merkmale);
    r.ab_bf.is_none()
        && r.schliessung_bf.is_none()
        && r.wandelschule.is_none()
        && r.schmerzschule.is_none()
        && r.gemeinsame_lehre.is_none()
        && r.elementarschule.is_none()
        && l.gilde_ab_bf.is_none()
        && s.ritualunterricht
            .as_ref()
            .is_none_or(|u| ritualunterricht_gueltig(u, p, false))
        && s.mindestjahre > 0
        && s.uebliche_jahre >= s.mindestjahre
        && !s.prinzipien.trim().is_empty()
        && schulnachteil(&s.prinzipientreue, e, p)
        && s.druidisch != l.repraesentation
        && !l.ausgeschlossen.contains(&s.druidisch)
        && ziele(
            std::slice::from_ref(&s.druidisch),
            Katalogart::Repraesentation,
            &k.repraesentation,
        )
        && !s.weitere_zauber.is_empty()
        && !s.druidische_zauber.is_empty()
        && s.hexalogien.iter().all(|g| (2..=6).contains(&g.len()))
        && ziele(&gruppen, Katalogart::Zauber, &k.zauber)
        && gruppen.iter().all(|r| !s.ausgeschlossen.contains(r))
        && ziele(&listen, Katalogart::Zauber, &k.zauber)
        && merkmale.collect::<BTreeSet<_>>().len()
            == s.verbotene_merkmale.len() + s.abgeratene_merkmale.len()
        && lehrformeln(&s.weitere_zauber, l, p)
        && lehrformeln(
            &s.druidische_zauber,
            &Lehrangebot {
                repraesentation: s.druidisch.clone(),
                ..l.clone()
            },
            p,
        )
        && ziele(
            &r.uebliche_kulturen,
            Katalogart::Kulturvariante,
            &k.kulturvariante,
        )
}

// Ein Zugang über eine Variante umfasst nicht automatisch deren Grundkultur.
fn kulturziele_gueltig(r: &HistorischeAusbildung, p: &Regelpaket) -> bool {
    let mut gesehen = BTreeSet::new();
    r.uebliche_kulturen.iter().all(|ziel| {
        let RegeldatenKatalogreferenz::Aufgeloest { katalogart, id } = ziel else {
            return false;
        };
        gesehen.insert((*katalogart, id))
            && match katalogart {
                Katalogart::Kultur => p.kataloge.kultur.contains_key(id),
                Katalogart::Kulturvariante => {
                    r.regulaere_lehre.is_some() && p.kataloge.kulturvariante.contains_key(id)
                }
                _ => false,
            }
    })
}

fn gueltig(r: &HistorischeAusbildung, e: &Professionseintrag, p: &Regelpaket) -> bool {
    let k = &p.kataloge;
    let kontext = match &r.konzil {
        Some(s) => r.regulaere_lehre.is_none() && konzil_gueltig(s, r, e, p),
        None => {
            (match &r.regulaere_lehre {
                Some(s) => regulaere_lehre_gueltig(s, r, e, p),
                None => r
                    .schliessung_bf
                    .is_some_and(|ende| ende > 0 && r.ab_bf.is_none_or(|ab| ab > 0 && ab <= ende)),
            }) && kulturziele_gueltig(r, p)
        }
    };
    if !kontext
        || r.schulordnung
            .as_ref()
            .is_some_and(|s| !schulordnung_gueltig(s, r, e, p))
        || r.ereignis.trim().is_empty()
        || r.hinweis.trim().is_empty()
        || (r.uebliche_kulturen.is_empty() && r.schmerzschule.is_none())
    {
        return false;
    }
    let Some(l) = &r.lehrangebot else {
        return r.wandelschule.is_none()
            && r.schmerzschule.is_none()
            && r.gemeinsame_lehre.is_none()
            && r.elementarschule.is_none();
    };
    let rep = &l.repraesentation;
    r.elementarschule
        .as_ref()
        .is_none_or(|s| elementarschule_gueltig(s, r, l, e, p))
        && r.gemeinsame_lehre
            .as_ref()
            .is_none_or(|g| gemeinsame_lehre_gueltig(g, r, l, e, p))
        && r.schmerzschule
            .as_ref()
            .is_none_or(|s| schmerzschule_gueltig(s, r, l, e, p))
        && r.wandelschule
            .as_ref()
            .is_none_or(|w| wandelschule_gueltig(w, r, l, e, p))
        && (1..=7).contains(&l.ab_verbreitung)
        && !l.hinweis.trim().is_empty()
        && e.magiepaket
            .as_ref()
            .and_then(|m| m.repraesentation.as_ref())
            == Some(rep)
        && ziele(
            std::slice::from_ref(rep),
            Katalogart::Repraesentation,
            &k.repraesentation,
        )
        && ziele(
            &l.ausgeschlossen,
            Katalogart::Repraesentation,
            &k.repraesentation,
        )
        && !l.ausgeschlossen.contains(rep)
        && l.gilde_ab_bf.is_none() == l.gildenzauber.is_empty()
        && l.gilde_ab_bf
            .is_none_or(|ab| ab > 0 && Some(ab) <= r.schliessung_bf)
        && ziele(&l.gildenzauber, Katalogart::Zauber, &k.zauber)
        && l.gildenzauber.iter().all(|s| {
            matches!(s,RegeldatenKatalogreferenz::Aufgeloest {id,..}
            if k.zauber[id].repraesentationen.contains(rep))
        })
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
            if let Some((m, l)) = eintrag
                .magiepaket
                .as_ref()
                .and_then(|m| Some((m, m.akademielehre.as_ref()?)))
            {
                if art != "profession"
                    || p.manifest.schema_version.wert() < 44
                    || index
                        .get(id)
                        .and_then(|i| i.ursprungs_schema_version)
                        .is_none_or(|v| v.wert() < 44)
                    || !akademielehre_gueltig(l, m, eintrag, p)
                {
                    validation::problem(probleme,"AKADEMIELEHRE_UNGUELTIG",&format!("/kataloge/{art}/{}/magiepaket/akademielehre",id.as_str()),&eintrag.quelle,"Ab Schema 44 müssen Ausbildungswege, Paketvorteil, Ritualkenntnis, Lernbereiche und Grenzen der Grundausbildung zusammenpassen.");
                }
            }
            let Some(r) = &eintrag.historische_ausbildung else {
                continue;
            };
            let minimum = if r.regulaere_lehre.as_ref().is_some_and(|s| {
                s.namenslehre.is_some() || s.lehrlistenbedingung.is_some() || s.kreiswahl.is_some()
            }) {
                78
            } else if r
                .regulaere_lehre
                .as_ref()
                .is_some_and(|s| s.gildenwechsel.is_some())
            {
                77
            } else if r.regulaere_lehre.as_ref().is_some_and(|s| {
                s.lehrfreigabe.is_some()
                    && s.fremdunterricht
                        .iter()
                        .flatten()
                        .any(|g| g.bedingung.is_none())
            }) {
                76
            } else if r.regulaere_lehre.as_ref().is_some_and(|s| {
                s.erschwerte_zauber.is_some()
                    || (s.verpflichtungswahl.is_some()
                        && matches!(
                            eintrag.basisreferenz,
                            Some(RegeldatenKatalogreferenz::Aufgeloest {
                                katalogart: Katalogart::Professionsvariante,
                                ..
                            })
                        ))
            }) {
                74
            } else if r
                .regulaere_lehre
                .as_ref()
                .and_then(|s| s.aufnahme.as_ref())
                .is_some_and(|o| o.aufnahmefrage.is_some())
            {
                73
            } else if r
                .regulaere_lehre
                .as_ref()
                .and_then(|s| s.ritualunterricht.as_ref())
                .is_some_and(|u| u.bindungsritual.is_some())
            {
                72
            } else if r
                .regulaere_lehre
                .as_ref()
                .is_some_and(RegulaereLehre::ritual_ohne_verpflichtung)
            {
                71
            } else if r.regulaere_lehre.as_ref().is_some_and(|s| {
                s.tiergestalt_wahlgruppe.is_some() || s.fremdzauber_einzelwahl.is_some()
            }) {
                70
            } else if r
                .regulaere_lehre
                .as_ref()
                .is_some_and(|s| s.talentwahl.is_some() || s.freier_fremdunterricht())
            {
                69
            } else if r
                .regulaere_lehre
                .as_ref()
                .is_some_and(|s| s.schulkleidung.is_some())
            {
                68
            } else if r.regulaere_lehre.as_ref().is_some_and(|s| {
                s.fremdsprachenwahl
                    .as_ref()
                    .is_some_and(|w| w.zweite_fremdsprache.is_some())
                    || (s.lehrfreigabe.is_some()
                        && (s.gastunterricht.is_some()
                            || s.fremdunterricht.is_some()
                            || s.ritualunterricht.is_some()))
            }) {
                67
            } else if r.regulaere_lehre.as_ref().is_some_and(|s| {
                (s.lehrliste.is_some() && s.lehrfreigabe.is_some())
                    || (s.bordunterricht.is_none() && r.ab_bf.is_some())
                    || r.uebliche_kulturen.iter().any(|k| {
                        matches!(
                            k,
                            RegeldatenKatalogreferenz::Aufgeloest {
                                katalogart: Katalogart::Kulturvariante,
                                ..
                            }
                        )
                    })
            }) {
                66
            } else if r
                .regulaere_lehre
                .as_ref()
                .is_some_and(|s| s.aufnahme.is_some() && s.verpflichtungswahl.is_some())
            {
                65
            } else if r.regulaere_lehre.as_ref().is_some_and(|s| {
                s.fremdsprachenwahl
                    .as_ref()
                    .is_some_and(|w| w.passende_schrift.is_some())
                    || (s.verpflichtungen.is_some()
                        && s.lehrliste.is_some()
                        && matches!(
                            eintrag.basisreferenz,
                            Some(RegeldatenKatalogreferenz::Aufgeloest {
                                katalogart: Katalogart::Professionsvariante,
                                ..
                            })
                        )
                        && s.ritualunterricht.is_none())
            }) {
                64
            } else if r
                .regulaere_lehre
                .as_ref()
                .is_some_and(|s| s.gastunterricht.is_some() || s.merkmalszusatz.is_some())
            {
                63
            } else if r.regulaere_lehre.as_ref().is_some_and(|s| {
                s.verpflichtungswahl.is_some()
                    || s.meisterhandwerk.is_some()
                    || s.weltfremd_bereiche.is_some()
            }) {
                62
            } else if r.regulaere_lehre.as_ref().is_some_and(|s| {
                s.vorurteilsgruppen.is_some()
                    || (s.kodex_mit_fremdunterricht() && s.verpflichtungen.is_none())
            }) {
                61
            } else if r
                .regulaere_lehre
                .as_ref()
                .is_some_and(|s| s.frueherer_unterricht.is_some() || s.fremdsprachenwahl.is_some())
            {
                60
            } else if r
                .regulaere_lehre
                .as_ref()
                .is_some_and(|s| s.ausnahmepruefung.is_some() || s.lehrplanerweiterung.is_some())
            {
                59
            } else if r.regulaere_lehre.as_ref().is_some_and(|s| {
                s.tiergestalt.is_some() || s.fremdunterricht.is_some() || s.selbststudium.is_some()
            }) {
                58
            } else if r
                .regulaere_lehre
                .as_ref()
                .is_some_and(|s| s.lehrfreigabe.is_some())
            {
                57
            } else if r.regulaere_lehre.as_ref().is_some_and(|s| {
                s.lehrliste.is_some()
                    || s.kodex.is_some()
                    || s.aufnahme
                        .as_ref()
                        .is_some_and(|o| o.lehrbedingung.is_none() || o.tiergestalt.is_some())
            }) {
                56
            } else if r
                .regulaere_lehre
                .as_ref()
                .and_then(|s| s.aufnahme.as_ref())
                .is_some_and(|o| o.zusatzbindung.is_none())
            {
                55
            } else if r
                .regulaere_lehre
                .as_ref()
                .is_some_and(|s| s.bordunterricht.is_some())
            {
                54
            } else if r
                .regulaere_lehre
                .as_ref()
                .is_some_and(|s| s.lernerschwernis.is_some())
            {
                53
            } else if r
                .regulaere_lehre
                .as_ref()
                .is_some_and(|s| s.aufnahme.is_some())
            {
                52
            } else if r.regulaere_lehre.is_some() {
                51
            } else if r
                .gemeinsame_lehre
                .as_ref()
                .is_some_and(|g| g.kreisunterricht.is_some())
            {
                49
            } else if r
                .schmerzschule
                .as_ref()
                .is_some_and(|s| s.ordnung.is_some())
            {
                48
            } else if r.wandelschule.as_ref().is_some_and(|w| w.ordnung.is_some()) {
                47
            } else if r.schulordnung.is_some() {
                46
            } else if r
                .konzil
                .as_ref()
                .is_some_and(|k| k.ritualunterricht.is_some())
            {
                43
            } else if r.konzil.is_some() {
                42
            } else if r.elementarschule.is_some() {
                41
            } else if r.gemeinsame_lehre.is_some() {
                40
            } else if r.schmerzschule.is_some() {
                39
            } else if r.wandelschule.is_some() {
                38
            } else {
                37
            };
            if p.manifest.schema_version.wert() < minimum
                || index
                    .get(id)
                    .and_then(|i| i.ursprungs_schema_version)
                    .is_none_or(|v| v.wert() < minimum)
                || !gueltig(r, eintrag, p)
            {
                validation::problem(probleme,"HISTORISCHE_AUSBILDUNG_UNGUELTIG",
                    &format!("/kataloge/{art}/{}/historische_ausbildung",id.as_str()),
                    &eintrag.quelle,"Die Ausbildung benötigt eindeutige Kultur- und Lehrverweise. Bei regulärer Lehre müssen Lehrlisten, Verpflichtung und Ritualrabatt zusammenpassen. Ab Schema 71 ist bei direkter Ausbildung mit geschlossener Lehrliste ein Ritualrabatt ohne Verpflichtung möglich. Ab Schema 72 müssen eine verlangte Bindung im Grundpaket enthalten und die Eigenschaftsgrenzen des Rituals beim Kauf hinterlegt sein. Ab Schema 73 kann bei einer persönlichen Ausbildung eine Aufnahmefrage an die Stelle des Bekenntnisses treten. Ab Schema 53 ist eine direkte Lehre ohne beide Vergaben mit getrennten erschwerten und ausgenommenen Merkmalen möglich. Historische Schulen benötigen ein gültiges Zeitfenster. Die Wandelschule erfordert Schema 38 und drei passende Gestalten. Ihre Zusatzregeln verlangen ab Schema 47 eine feste Verpflichtung, getrennte Tierlisten, passende Ausrüstung und einen gültigen Beginn für persönlichen Unterricht. Die Schmerzschule benötigt ab Schema 39 eindeutige Lehrverweise und einen gebundenen Nachteil. Ihre Ordnung ab Schema 48 verlangt Reiseausstattung und Angaben zu ausgeschlossenen Lehrpersonen. Gemeinsame Lehre verlangt ab Schema 40 getrennte Lehrlisten und genau eine zugeordnete Verpflichtung. Ein Kreisangebot ab Schema 49 braucht den festen Grundkreis und passende Ritual- und Kaufverweise. Die Elementarschule benötigt ab Schema 41 einen belegten Beginn, eindeutige Merkmale für das Selbststudium, Lehrformeln und eine Verpflichtung. Im Konzil müssen die Ritualkenntnis, die Voraussetzungen und der Preis des Rituals ab Schema 43 zur Sonderfertigkeit passen. Ab Schema 46 verlangt die Schulordnung zwei feste Nachteile, ein passendes Ritualangebot und eine eindeutige Reisekleidung vor und ab dem Gildenwechsel.");
            }
        }
    }
}
