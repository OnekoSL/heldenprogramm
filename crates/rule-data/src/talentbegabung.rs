use super::*;

impl Merkmalseintrag {
    pub fn doppelte_lernkosten(&self) -> Option<&[RegeldatenKatalogreferenz]> {
        self.wirkungen.iter().find_map(|w| match w {
            Merkmalswirkung::DoppelteLernkosten { sonderfertigkeiten } => {
                Some(sonderfertigkeiten.as_slice())
            }
            _ => None,
        })
    }

    pub fn vereinbarte_gp(&self) -> Option<u8> {
        self.wirkungen.iter().find_map(|w| match w {
            Merkmalswirkung::VereinbarterGpWert { minimum } => Some(*minimum),
            _ => None,
        })
    }

    pub fn erschaffungsgrenzen(&self) -> Option<&Merkmalswirkung> {
        self.wirkungen
            .iter()
            .find(|w| matches!(w, Merkmalswirkung::Erschaffungsgrenzen { .. }))
    }
}

/// Ein einzelnes nichtsprachliches Talent mit Eigenschaftsprobe, ausdrücklich
/// durch den neuen Wirkungsvertrag gebunden. Keine Ableitung aus Anzeigenamen.
pub fn talentbegabung_ziel<'a>(m: &'a Merkmalseintrag, p: &Regelpaket) -> Option<&'a KatalogId> {
    let [Merkmalswirkung::Talentbegabung { talent }] = m.wirkungen.as_slice() else {
        return None;
    };
    let RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Fertigkeit,
        id,
    } = talent
    else {
        return None;
    };
    (p.manifest.schema_version.wert() >= 30
        && p.referenzindex
            .merkmal
            .get(&m.id)?
            .ursprungs_schema_version?
            .wert()
            >= 30
        && m.art == Merkmalsart::Vorteil
        && m.auspraegung == Merkmalsdefinitionauspraegung::Binaer
        && !m.marker.gabe
        && !m.marker.magisch
        && !m.marker.schlechte_eigenschaft
        && m.punktebereich.is_none()
        && matches!(m.gp_berechnung, Wertausdruck::Ganzzahl { wert } if wert > 0)
        && matches!(
            p.kataloge.fertigkeit.get(id),
            Some(Fertigkeitseintrag::Talent {
                probe: Talentprobe::Eigenschaftsprobe { .. },
                maximum: Talentmaximum::EigenschaftPlus { .. },
                ..
            })
        ))
    .then_some(id)
}

pub(crate) fn pruefe(p: &Regelpaket, probleme: &mut Vec<Regeldatenproblem>) {
    for m in p.kataloge.merkmal.values() {
        let mut budget = m.wirkungen.iter().filter_map(|wirkung| match wirkung {
            Merkmalswirkung::Ausruestungsbudget {
                silbertaler_pro_gp_und_so,
            } => Some(*silbertaler_pro_gp_und_so),
            _ => None,
        });
        if let Some(faktor) = budget.next() {
            if faktor == 0
                || budget.next().is_some()
                || p.manifest.schema_version.wert() < 55
                || p.referenzindex
                    .merkmal
                    .get(&m.id)
                    .and_then(|i| i.ursprungs_schema_version)
                    .is_none_or(|v| v.wert() < 55)
                || m.art != Merkmalsart::Vorteil
                || m.auspraegung != Merkmalsdefinitionauspraegung::Punkte
            {
                validation::problem(probleme,"AUSRUESTUNGSBUDGET_UNGUELTIG",
                    &format!("/kataloge/merkmal/{}/wirkungen",m.id.as_str()), &m.quelle,
                    "Ein Ausrüstungsbudget erfordert ab Schema 55 einen Punktevorteil mit genau einem positiven Faktor.");
            }
        }
        let ab_schema = |version| {
            p.manifest.schema_version.wert() >= version
                && p.referenzindex
                    .merkmal
                    .get(&m.id)
                    .and_then(|i| i.ursprungs_schema_version)
                    .is_some_and(|v| v.wert() >= version)
        };
        let mut boni = m.wirkungen.iter().filter_map(|wirkung| match wirkung {
            Merkmalswirkung::LebensenergieProPunkt { wert } => {
                Some(*wert > 0 && m.art == Merkmalsart::Vorteil)
            }
            Merkmalswirkung::AusdauerProPunkt {
                wert,
                erschoepfung_ab,
            } => Some(
                *wert > 0
                    && *erschoepfung_ab > 0
                    && (m.art == Merkmalsart::Vorteil
                        || (m.art == Merkmalsart::Nachteil && ab_schema(77))),
            ),
            _ => None,
        });
        if let Some(gueltig) = boni.next() {
            if !gueltig
                || boni.next().is_some()
                || !ab_schema(75)
                || m.auspraegung != Merkmalsdefinitionauspraegung::Punkte
            {
                validation::problem(probleme,"BASISBONUS_UNGUELTIG",
                    &format!("/kataloge/merkmal/{}/wirkungen",m.id.as_str()), &m.quelle,
                    "Ein Punktmerkmal erfordert einen positiven Betrag und bei Ausdauer eine positive Schwellenstufe. Ausdauerabzüge sind ab Schema 77 zulässig.");
            }
        }
        let mut abzug = m.wirkungen.iter().filter_map(|wirkung| match wirkung {
            Merkmalswirkung::Eigenschaftsmodifikator { wert, .. } => Some(*wert),
            _ => None,
        });
        if let Some(wert) = abzug.next() {
            if !ab_schema(77)
                || wert >= 0
                || abzug.next().is_some()
                || m.art != Merkmalsart::Nachteil
                || m.auspraegung != Merkmalsdefinitionauspraegung::Binaer
                || !m.voraussetzungen.is_empty()
            {
                validation::problem(probleme,"EIGENSCHAFTSABZUG_UNGUELTIG",
                  &format!("/kataloge/merkmal/{}/wirkungen",m.id.as_str()),&m.quelle,
                  "Nur binäre Nachteile ohne eigene Bedingungen erlauben ab Schema 77 einen einzelnen negativen Eigenschaftsmodifikator.");
            }
        }
        let mut schwelle = m.wirkungen.iter().filter_map(|wirkung| match wirkung {
            Merkmalswirkung::Wundschwellenmodifikator { wert } => Some(*wert),
            _ => None,
        });
        if let Some(wert) = schwelle.next() {
            if wert == 0
                || schwelle.next().is_some()
                || p.manifest.schema_version.wert() < 51
                || p.referenzindex
                    .merkmal
                    .get(&m.id)
                    .and_then(|i| i.ursprungs_schema_version)
                    .is_none_or(|v| v.wert() < 51)
                || m.auspraegung != Merkmalsdefinitionauspraegung::Binaer
            {
                validation::problem(probleme,"WUNDSCHWELLE_UNGUELTIG",
                    &format!("/kataloge/merkmal/{}/wirkungen",m.id.as_str()), &m.quelle,
                    "Eine Änderung der Wundschwelle erfordert ab Schema 51 ein binäres Merkmal und genau einen Zuschlag oder Abzug.");
            }
        }
        if let Some(ziele) = m.doppelte_lernkosten() {
            let mut eindeutig = std::collections::BTreeSet::new();
            let gueltig = !ziele.is_empty()
                && ziele.iter().all(|r| {
                    matches!(r, RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Sonderfertigkeit, id
                } if eindeutig.insert(id)
                    && p.kataloge.sonderfertigkeit.get(id)
                        .is_some_and(|s| s.kategorie == Sonderfertigkeitskategorie::Magisch))
                });
            if !gueltig
                || p.manifest.schema_version.wert() < 50
                || p.referenzindex
                    .merkmal
                    .get(&m.id)
                    .and_then(|i| i.ursprungs_schema_version)
                    .is_none_or(|v| v.wert() < 50)
                || m.art != Merkmalsart::Nachteil
                || m.auspraegung != Merkmalsdefinitionauspraegung::Binaer
                || !m.marker.magisch
                || m.marker.magiestatus.is_empty()
                || m.marker.gabe
                || m.marker.schlechte_eigenschaft
                || m.punktebereich.is_some()
                || m.wirkungen
                    .iter()
                    .filter(|w| !matches!(w, Merkmalswirkung::Kurzregel { .. }))
                    .count()
                    != 1
            {
                validation::problem(probleme, "DOPPELTE_LERNKOSTEN_UNGUELTIG",
                    &format!("/kataloge/merkmal/{}/wirkungen", m.id.as_str()), &m.quelle,
                    "Doppelte Lernkosten erfordern ab Schema 50 einen binären magischen Nachteil mit Magiestatus und eindeutigen Verweisen auf magische Sonderfertigkeiten.");
            }
        }
        if let Some(minimum) = m.vereinbarte_gp() {
            let eigene_formel = matches!(&m.gp_berechnung, Wertausdruck::Merkmalswert {
                merkmal: RegeldatenKatalogreferenz::Aufgeloest { katalogart: Katalogart::Merkmal, id }
            } if id == &m.id);
            let mut wirkungen = m
                .wirkungen
                .iter()
                .filter(|w| !matches!(w, Merkmalswirkung::Kurzregel { .. }));
            if minimum == 0
                || !eigene_formel
                || wirkungen.nth(1).is_some()
                || p.manifest.schema_version.wert() < 48
                || p.referenzindex
                    .merkmal
                    .get(&m.id)
                    .and_then(|i| i.ursprungs_schema_version)
                    .is_none_or(|v| v.wert() < 48)
                || m.art != Merkmalsart::Nachteil
                || m.auspraegung != Merkmalsdefinitionauspraegung::Spezialisiert
                || m.marker.schlechte_eigenschaft
                || m.marker.magisch
                || m.marker.gabe
                || m.punktebereich.is_some()
            {
                validation::problem(probleme, "VEREINBARTE_GP_UNGUELTIG",
                    &format!("/kataloge/merkmal/{}/wirkungen", m.id.as_str()), &m.quelle,
                    "Vereinbarte GP benötigen ab Schema 48 einen spezialisierten Nachteil mit positivem Mindestwert und eigener GP-Formel.");
            }
        }
        let mut grenzen = m
            .wirkungen
            .iter()
            .filter(|w| matches!(w, Merkmalswirkung::Erschaffungsgrenzen { .. }));
        if let Some(Merkmalswirkung::Erschaffungsgrenzen {
            eigenschaften,
            eigenschaftsmaximum,
            talentgruppen,
            anzahl_talente,
            zuwachs_je_talent,
        }) = grenzen.next()
        {
            if grenzen.next().is_some()
                || p.manifest.schema_version.wert() < 45
                || p.referenzindex
                    .merkmal
                    .get(&m.id)
                    .and_then(|i| i.ursprungs_schema_version)
                    .is_none_or(|v| v.wert() < 45)
                || m.art != Merkmalsart::Nachteil
                || m.auspraegung != Merkmalsdefinitionauspraegung::Binaer
                || m.marker.schlechte_eigenschaft
                || m.marker.magisch
                || m.marker.gabe
                || m.punktebereich.is_some()
                || !matches!(m.gp_berechnung, Wertausdruck::Ganzzahl {wert} if wert > 0)
                || eigenschaften.is_empty()
                || talentgruppen.is_empty()
                || eigenschaften.iter().collect::<BTreeSet<_>>().len() != eigenschaften.len()
                || talentgruppen.iter().collect::<BTreeSet<_>>().len() != talentgruppen.len()
                || *eigenschaftsmaximum == 0
                || *anzahl_talente == 0
                || *zuwachs_je_talent == 0
                || m.wirkungen
                    .iter()
                    .any(|w| matches!(w, Merkmalswirkung::Ausstehend { .. }))
            {
                validation::problem(probleme, "ERSCHAFFUNGSGRENZEN_UNGUELTIG",
                    &format!("/kataloge/merkmal/{}/wirkungen", m.id.as_str()), &m.quelle,
                    "Erschaffungsgrenzen benötigen ab Schema 45 einen binären Nachteil, positive Grenzen und eindeutige Eigenschaften und Talentgruppen.");
            }
        }
        let spruchmerkmale = m
            .wirkungen
            .iter()
            .filter(|w| matches!(w, Merkmalswirkung::Spruchmerkmal { .. }))
            .count();
        if spruchmerkmale > 0
            && (spruchmerkmale != 1
                || p.manifest.schema_version.wert() < 43
                || p.referenzindex
                    .merkmal
                    .get(&m.id)
                    .and_then(|i| i.ursprungs_schema_version)
                    .is_none_or(|v| v.wert() < 43)
                || m.auspraegung != Merkmalsdefinitionauspraegung::Binaer
                || !m.marker.magisch
                || m.marker.schlechte_eigenschaft
                || m.marker.gabe)
        {
            validation::problem(probleme,"SPRUCHMERKMAL_UNGUELTIG",&format!("/kataloge/merkmal/{}/wirkungen",m.id.as_str()),&m.quelle,
                "Eine Begabung oder Unfähigkeit für Zauber erfordert ab Ursprungsschema 43 ein binäres magisches Merkmal mit genau einer Kategorie.");
        }
        let gruppen = m
            .wirkungen
            .iter()
            .filter(|w| matches!(w, Merkmalswirkung::Talentgruppenunfaehigkeit { .. }))
            .count();
        if gruppen > 0
            && (gruppen != 1
                || p.manifest.schema_version.wert() < 42
                || p.referenzindex
                    .merkmal
                    .get(&m.id)
                    .and_then(|i| i.ursprungs_schema_version)
                    .is_none_or(|v| v.wert() < 42)
                || m.art != Merkmalsart::Nachteil
                || m.auspraegung != Merkmalsdefinitionauspraegung::Binaer
                || m.marker.schlechte_eigenschaft
                || m.marker.gabe
                || m.marker.magisch)
        {
            validation::problem(probleme,"TALENTGRUPPENUNFAEHIGKEIT_UNGUELTIG",
                &format!("/kataloge/merkmal/{}/wirkungen",m.id.as_str()), &m.quelle,
                "Eine Unfähigkeit verlangt ab Ursprungsschema 42 einen binären Nachteil mit genau einer Talentgruppe.");
        }
        if m.wirkungen
            .iter()
            .any(|w| matches!(w, Merkmalswirkung::Talentbegabung { .. }))
            && talentbegabung_ziel(m, p).is_none()
        {
            validation::problem(probleme, "TALENTBEGABUNG_UNGUELTIG",
                &format!("/kataloge/merkmal/{}/wirkungen", m.id.as_str()), &m.quelle,
                "Eine Talentbegabung benötigt ab Ursprungsschema 30 einen binären Vorteil mit genau einem nichtsprachlichen Talent mit Eigenschaftsprobe und Eigenschaftsmaximum.");
        }
    }
}
